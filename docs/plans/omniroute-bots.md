# Plan: OmniRoute as a bot's route

Fecha: 2026-12-01 · Rama: `feat/omniroute-bots` (desde `feat/services-panel`)

OmniRoute (`diegosouzapw/OmniRoute`, MIT, Node >= 22) es una pasarela local compatible con OpenAI,
Anthropic y Gemini en `http://127.0.0.1:20128`, con dashboard, claves propias y combos con fallback.
Codync ya lo conoce como **motor** del catálogo (`toolbox`), no como agente: no habla ACP y no puede
sustituir a Claude Code, Codex u OpenCode. Por eso la opción no crea un agente nuevo: apunta un ACP
existente a la pasarela.

La persona elige una de tres posiciones, explícitas, al crear o editar el bot:

- **No usarlo** (`off`).
- **Usarlo ahora** (`now`): desde el primer turno, el agente del bot manda sus peticiones a OmniRoute.
- **Usarlo cuando se agote la cuota** (`onQuota`): el bot usa su agente y cuenta normales y, cuando el
  límite se agota, el mismo agente continúa a través de OmniRoute. Es un paso implícito al final de la
  cadena de fallback, no un segundo interruptor.

## Lo que ya existe (y lo que no)

| Pieza | Dónde | Qué reutilizamos |
|---|---|---|
| Entrada del catálogo | `host/src/toolbox/catalog.toml:104-112` | `id = "omniroute"`, `port = 20128`, `run = ["serve"]`, `health = "/"`. |
| Arranque de motores | `host/src/toolbox/engines.rs:51-112`, `:140-146` | Proceso con puerto, datos en `~/.codync/tools/omniroute/`, log propio y espera de 45 s. |
| Parada al salir | `host/src/hub.rs:252-254` (`Engines::stop_all`) | El motor que arrancó el host no sobrevive al host. |
| API de motores | `host/src/api/host.rs:472-479` (`toolboxStart`/`toolboxStop`), `host/src/api/devices.rs:67-69` | Solo el ordenador puede arrancar/parar motores; el móvil solo lee. |
| Bóveda | `host/src/market/vault.rs:19-96` | Clave maestra en Keychain/Secret Service/Credential Manager; la base solo guarda cifrado. |
| Claves de agente | `host/src/agent/auth.rs:91-116`, `:296-310` | Patrón de ranura `agent-env:<backend>[:<bot>]` y escritura cifrada. |
| Lanzamiento ACP | `host/src/agent/bot/session.rs:197-236` | `launch_env` + entorno de cuenta + `CODEX_CONFIG`, justo antes de `start_agent`. |
| Fallback | `host/src/agent/fallback/{mod,reason,rest}.rs`, `host/src/agent/bot/fallback.rs`, `park.rs` | Razones (`usageLimit`, `outOfCredits`, `rateLimited`), descansos por cuenta y cambio de sesión con carry. |
| Bot y API | `host/src/store/model.rs:131-304`, `host/src/hub.rs:313-413`, `host/src/api/bots.rs:157-177` | `updateBot` ya fusiona un parche JSON; un campo nuevo con `serde(default)` no exige método nuevo. |
| Editores | `apps/desktop/.../bots/BotEditorView.tsx`, `apps/ios/.../Bots/BotEditorView.swift`, `apps/android/.../BotSettingsForm.kt`, `host/src/tui/app/{ui,forms}.rs` | Todos editan el mismo `BotDraft`/`BotConfig`. |

No existe hoy:

- ningún campo de bot para una pasarela ni una clave de OmniRoute;
- ningún arranque automático de motores al empezar un turno (solo la herramienta `start_tool` o
  `toolboxStart`, y `start_tool` pide tarjeta de aprobación);
- ninguna inyección de URL/clave de proveedor en los ACP (el único precedente es
  `CODYNC_OPENAI_BASE_URL` para voz, `host/src/voice/endpoint.rs:5-47`);
- cuentas encadenadas: `Fallback` no tiene `account` (`host/src/store/model.rs:296-304`), así que un bot
  usa **una** cuenta de su agente. La «cuarta cuenta/ventana» no es un índice del modelo: cualquier
  ventana de uso que el agente reporte como agotada llega como `Reason::UsageLimit` y dispara el mismo
  paso. Si algún día se quieren cuatro cuentas antes de OmniRoute, hay que añadir `account` a
  `Fallback` y a `fallback::effective`; este plan no lo inventa.

## Decisión de arquitectura

`OmniRoute` es una **ruta del bot**, no un backend ACP. El host sigue lanzando el mismo agente y el
mismo modelo de agente; solo cambia el entorno con el que lo lanza (o el archivo de configuración que
ese CLI lee). La pasarela hace el enrutado, los combos y su propio fallback por cuota: Codync no
reimplementa nada de eso.

Consecuencias:

- «Ahora» aplica a los pasos cuyo CLI sabe apuntarse a una pasarela: Claude Code, Codex y OpenCode.
  Los fallbacks de otros agentes siguen con su cuenta; el paso de OmniRoute siempre es el agente del
  bot, que `validate` exige soportado.
- «Cuando se agote la cuota» añade un paso sintético al final de la cadena, con el mismo agente y la
  misma sesión parkada por separado. No ocupa uno de los 3 `fallbacks` del bot.
- Cambiar de modo no exige guardar una clave en el móvil: la clave es del ordenador y se guarda una vez.

## Modelo de datos

En `host/src/store/model.rs`:

```rust
pub enum OmniRouteMode { Off, Now, OnQuota }        // camelCase en el cable

pub struct OmniRouteSettings {
    pub mode: OmniRouteMode,                       // default Off
    pub model: Option<String>,                     // combo o modelo; None = "auto"
    pub autostart: bool,                           // default true
}
```

`BotConfig` gana:

```rust
#[serde(default, deserialize_with = "omniroute_settings")]
pub omniroute: OmniRouteSettings,

#[serde(skip)]
pub routed: bool,   // solo lo pone fallback::effective; no se guarda ni se envía
```

La clave **no** está en `BotConfig`: `bot_json` serializa todo el config
(`host/src/hub/sync.rs:10-53`), así que un campo de clave se filtraría a cada evento `bot`. Va a la
bóveda en la ranura `omniroute.key`, compartida por todos los bots del ordenador.

El paso sintético:

- `fallback::omniroute_step(cfg)` = `1 + fallbacks.len()` cuando `mode == OnQuota`.
- `fallback::steps` suma 1 en ese caso (máximo 4 pasos: agente + 3 fallbacks + OmniRoute).
- `fallback::routed(cfg, step)` es verdadero en `Now` para pasos soportados, o en el paso sintético.
- `fallback::effective` copia agente/modelo del paso y pone `routed`.
- La identidad de un paso pasa de `backend` a `step_id` (`claude` o `omniroute:claude`), porque el
  paso sintético comparte agente con el paso 0. Afecta a `step_of`, `park::parked_key`,
  `park::left_key`, `fallback.on.<bot>` y a los descansos (`rest::omniroute_account`).

`AgentStep` gana `via: "omniroute"` para que la UI no muestre dos veces «Claude Code».

## API del host

Métodos nuevos en `host/src/api/host.rs`:

| Método | Devuelve | Notas |
|---|---|---|
| `omnirouteStatus` | `{installed, answering, running, external, port, url, keySaved, keyWorks, error}` | Nunca devuelve la clave. `external` = ya había un OmniRoute en el puerto y el host no lo arrancó; `answering` = algo responde aunque no se haya confirmado como OmniRoute (un dashboard con contraseña). |
| `omnirouteModels` | `{models: [ids], error?}` | Pide `/v1/models` con la clave de la bóveda y devuelve los ids ordenados; sin clave o sin respuesta viene `error` y la tarjeta conserva el campo de texto. Solo el ordenador (LOCAL_ONLY). |
| `setOmniRouteKey` | el mismo estado | Valida longitud/espacios, guarda cifrado y prueba `GET /v1/models`. |
| `clearOmniRouteKey` | el mismo estado | Borra la ranura. |

`setOmniRouteKey` y `clearOmniRouteKey` entran en `LOCAL_ONLY` (`host/src/api/devices.rs`): la clave se
teclea en el ordenador, como las claves de voz. `omnirouteStatus` sí lo puede leer un móvil.

No hace falta un método de arranque nuevo: se reutiliza `toolboxStart`/`toolboxStop` con
`{"tool":"omniroute"}`. El arranque automático de un turno no pide tarjeta: la persona ya lo pidió al
elegir «Ahora» o «Al agotar la cuota», y el motor es una entrada fija del catálogo, no un comando libre.

`updateBot` no cambia: el parche ya fusiona campos y `validate` (`host/src/hub/validate.rs`) rechaza
OmniRoute en grupos, en agentes no soportados y modelos con espacios.

## Arranque y clave

1. `omniroute::apply` se llama en `session.rs` después del entorno de cuenta y de `CODEX_CONFIG`.
2. Si el paso está enrutado, desbloquea la bóveda y lee `omniroute.key`; sin clave, error claro.
3. Si `autostart`, `ensure_engine`:
   - si `127.0.0.1:20128` ya responde, lo reutiliza y lo marca `external` (no lo para al salir);
   - si no, `Engines::start(catalog::find("omniroute"))`, con datos y log en `~/.codync/tools/`.
4. Escribe el entorno/archivo del agente y lanza ACP como siempre.

La clave se escribe desde el dashboard de OmniRoute (Endpoints) y se pega en la tarjeta del bot. El host
la valida con `/v1/models`; si el motor aún no está levantado, `keyWorks` queda `null` hasta el
siguiente estado.

## Inyección por agente

| Agente | Qué recibe | Por qué |
|---|---|---|
| Claude Code | `ANTHROPIC_BASE_URL=http://127.0.0.1:20128` (sin `/v1`), `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_MODEL=<modelo o auto>`, `CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY=1` | Es el contrato documentado por OmniRoute (`docs/guides/CLAUDE-CODE-CONFIGURATION.md`); Claude añade `/v1/messages`. |
| Codex | `OMNIROUTE_API_KEY` + `CODEX_CONFIG` con `model_provider = "omniroute"`, `model_providers.omniroute.base_url = ".../v1"`, `env_key`, `requires_openai_auth = false`, `wire_api = "responses"` | Codex moderno solo lee TOML/proveedor; OmniRoute traduce a Responses. `CODEX_CONFIG` ya se usa para `compact_prompt` (`session.rs:213-217`), así que se fusiona. |
| OpenCode | `OMNIROUTE_API_KEY` + `OPENCODE_CONFIG` a un JSON por bot en `~/.codync/omniroute/opencode-<bot>.json` con provider `omniroute` (baseURL `.../v1`, `apiKey: "{env:OMNIROUTE_API_KEY}"`) y `model: omniroute/<modelo>` | No toca la configuración global ni guarda la clave en disco. |
| Gemini, Cursor, Copilot, etc. | No se enrutan todavía | No hay contrato verificado por agente; la tarjeta lo dice y `validate` lo rechaza para el agente propio. |

Cuando el paso está enrutado, `select_model` no manda `session/set_config_option`: el modelo es el de
OmniRoute (`auto` por defecto), no un id del proveedor directo. En `Now` los trabajos de nombre,
dreaming, rutinas y resúmenes (`chat::oneshot`) también pasan por `apply`, porque si no seguirían
gastando la cuenta de la que el bot se apartó; en `OnQuota` no se enrutan: no hay una conversación que
seguir ni un límite implícito al que reaccionar.

## Fallback

- **Ahora**: `effective` marca `routed` en el paso 0 (y en los fallbacks soportados). El primer turno
  ya inyecta el entorno. Si OmniRoute falla, la cadena normal sigue con el siguiente agente.
- **Al agotar la cuota**: el paso 0 usa la cuenta normal. Solo cuando el agente responde
  `usageLimit` u `outOfCredits` (`fallback/reason.rs`) y ese descanso es el de la cuenta del propio bot,
  `fall_back` lo registra y `next_step` permite el paso sintético. `switch_to` parka la sesión directa
  bajo `omniroute:claude`, arranca el mismo agente con el entorno de la pasarela y lleva el carry de la
  conversación. `next_step` no entra en OmniRoute por `rateLimited`, `signedOut`, `notStarting`,
  `modelMissing` ni `overloaded`, ni por el descanso de otro paso: un rate limit es transitorio y el
  agente lo reintenta solo.
- Vuelta: cuando el descanso de la cuenta termina (o el usuario pulsa «Switch back»), el paso 0 vuelve
  a ser el primero disponible y `park` reanuda su sesión.
- El descanso del paso de OmniRoute se guarda como `omniroute#<agente>`, así que un fallo de la
  pasarela no marca la cuenta real como agotada.
- Las ventanas de uso (`usage/windows`) solo aportan el `resetsAt` del descanso, como hoy
  (`docs/features/provider-usage.md`). No se dispara por porcentaje: se dispara por el error que el
  agente devuelve, así que la cuarta ventana o la cuarta cuenta que reporte límite entra igual.

## UI

Una sola tarjeta, «OmniRoute», dentro de la tarjeta **Agent** del editor y del alta de bot:

- **Interruptor de tres posiciones** (no dos switches): `No usarlo` · `Usarlo ahora` ·
  `Usarlo cuando se agote la cuota`.
- **Modelo o combo** (texto, opcional): placeholder `auto`; se explica que es el modelo de OmniRoute,
  no el del agente. Cuando está enrutado, el selector de modelo del agente queda explicado como
  «el modelo que se usará al apagar OmniRoute».
- **Clave**: `Guardada en este ordenador` con `Cambiar`/`Borrar`; campo tipo password solo al
  escribir. `Dashboard` abre la ventana de servicio de OmniRoute (no el navegador), donde está
  Endpoints.
- **Motor**: `Corriendo en 127.0.0.1:20128` / `Detenido` + `Iniciar`/`Parar` (solo escritorio; el
  móvil dice «Se administra en el ordenador»). Interruptor `Arrancarlo cuando haga falta`.
- **Texto de cuota**: «Cuando tu cuenta llegue a su límite de uso, sin créditos o con límite de
  peticiones, el bot sigue en OmniRoute con la misma conversación. Vuelve a tu cuenta cuando se
  restablezca.»
- **Aviso**: «OmniRoute enruta a proveedores de terceros con sus propios términos. Codync no crea
  cuentas ni evita sus límites.»

Por cliente:

- **Escritorio** (`BotEditorView.tsx:275-310`): tarjeta nueva entre cuenta/modelo y claves del bot;
  el alta (`NewBotView.tsx:60`, `NewBotParts.tsx`) reutiliza el mismo componente. Muestra el estado real
  del motor (`parado`, `arrancando`, `en marcha`, con puerto y si lo arrancó Codync o ya estaba), deja
  guardar/borrar la clave y arrancar/parar un motor que arrancó el host.
- **iOS** (`BotEditorView.swift:190-211`): filas nuevas después de `AgentModelPicker` y antes de
  `FallbackList`; `BotDraft`/`Bot` en `CodyncKit` ganan `omniroute`. El modo, el combo y el arranque
  automático se editan; la clave y el motor se muestran y se administran en el ordenador (la API los
  marca `LOCAL_ONLY`, como las claves de voz).
- **Android** (`BotSettingsForm.kt:154-179`): después de `botAccountRow` y antes de `BotAgentKeys`, y en
  el alta (`NewBotParts.kt`); `BotDraft`/`Bot` en `core` ganan `omniroute`. Mismo reparto que iOS.
- **TUI** (`host/src/tui/app/ui.rs:214-240`, `forms.rs:278-396`): campos `OmniRoute` (Off → Now → On
  quota) y `OmniRoute model`; la línea de estado muestra el puerto y si el agente es soportado. La clave
  se escribe en el escritorio (el TUI no pide secretos en línea) y el alta rápida del TUI sigue siendo
  mínima, como hoy con fallbacks y cuentas: el editor sí tiene la opción. La lista de fallbacks del
  Details muestra «OmniRoute · auto (on quota)» cuando aplica.

Los tres modos son los mismos valores de cable (`off`, `now`, `onQuota`) en los cuatro clientes; cambiar
de agente a uno no soportado apaga la ruta en vez de guardar un bot que el host rechazaría.

## Seguridad y ToS

- La clave solo vive cifrada; nunca en `BotConfig`, eventos, logs, errores ni archivos de OpenCode
  (allí va `{env:...}`). `omnirouteStatus` devuelve solo booleanos.
- Solo loopback: fase 1 no acepta una URL remota. Si más adelante se acepta, se valida como
  `voice/endpoint.rs` (HTTPS salvo loopback, sin credenciales/query/fragment).
- El motor se arranca solo por id de catálogo, sin descarga silenciosa; si no está instalado, el error
  dice cómo instalarlo. No se ejecuta un comando que la persona no haya pedido.
- Un OmniRoute que ya corría no se para al salir (`external`), y el que arrancó el host sí
  (`stop_all`).
- OmniRoute agrega tiers gratuitos de terceros: cada proveedor aplica sus términos. La UI lo dice y no
  se presenta el modo cuota como forma de saltarse límites; enruta a **otros** proveedores, no reusa la
  misma cuenta agotada.

## Fases

| Fase | Qué | Aceptación |
|---|---|---|
| 1 | Modelo, `omniroute` module, clave en bóveda, estado y arranque del motor | `omnirouteStatus` informa instalado/en marcha/clave; con una clave válida `keyWorks` es true |
| 2 | Inyección en Claude, Codex y OpenCode; `select_model` no pisa el modelo de la pasarela | Un bot `Now` responde desde OmniRoute con el mismo agente ACP |
| 3 | Paso sintético y disparo por cuota | Un bot `OnQuota` sigue en OmniRoute tras `usageLimit` y vuelve al reiniciarse la ventana |
| 4 | Editores escritorio/iOS/Android/TUI y textos | Las tres posiciones se guardan y se ven igual en los cuatro clientes |
| 5 | Pruebas y límites | Motor ausente, puerto ocupado, clave mala, agente no soportado, modo apagado a mitad de turno |

## Pruebas

Host (unitarias, sin red):

- `mode=off` no toca el entorno.
- `mode=now` inyecta las variables correctas por agente y no inyecta en un fallback no soportado.
- `CODEX_CONFIG` conserva `compact_prompt` y añade el proveedor.
- `steps`/`step_of`/`account` distinguen `claude` de `omniroute:claude`.
- `next_step` no entra en OmniRoute tras `signedOut`/`notStarting`, sí tras `usageLimit`.
- `rest::account` del paso de pasarela no pisa el descanso de la cuenta real.
- `validate` rechaza grupo, agente no soportado y modelo con espacios.

E2E (cuando se pueda compilar): un Claude Code con OmniRoute en `Now`; un bot con la cuota agotada
simulada que cambia a OmniRoute y vuelve tras el reset; editar la tarjeta en escritorio, iOS y Android;
arrancar/parar el motor y cerrar el host con el motor arrancado por el host.

## Riesgos

- **Compatibilidad de cada CLI**: `ANTHROPIC_MODEL=auto`, `CODEX_CONFIG` y `OPENCODE_CONFIG` deben
  probarse contra las versiones reales. Si un CLI ignora la variable, el bot sigue funcionando pero sin
  pasar por OmniRoute; el estado y los logs deben decirlo, no fingir que enrutó.
- **Sesiones**: una sesión ACP creada contra el proveedor directo no se puede reanudar contra la
  pasarela. Por eso el paso parkea con `omniroute:<agente>` y empieza sesión nueva con carry.
- **Cuentas**: hoy no se encadenan varias cuentas. El plan cubre «cualquier ventana que reporte
  límite»; encadenar 4 cuentas es un cambio aparte en `Fallback`.
- **Clave compartida**: una sola clave para todos los bots simplifica, pero un bot con mucho uso agota
  el presupuesto de la clave. Fase posterior: clave por bot (`omniroute.key:<bot>`) y el panel de
  claves de OmniRoute.
- **Motor no instalado**: se falla con un mensaje accionable; no se descarga nada solo.
- **Dashboard con contraseña**: la detección exige que el puerto se identifique como OmniRoute. Si
  protege el dashboard con contraseña y no manda ninguna firma, se trata como un programa ajeno y no
  recibe la clave; el mensaje lo dice y remite a Ajustes → Servicios → Abrir. Aceptar un puerto sin
  firma debilitaría la garantía de que la clave solo va a OmniRoute.
- **ToS**: los proveedores gratuitos pueden cambiar o prohibir el uso de terceros; la UI no promete
  disponibilidad.

## Primeros cambios pequeños (sin compilar)

1. `host/src/store/model.rs`: `OmniRouteMode`, `OmniRouteSettings`, campo en `BotConfig` y `routed`.
2. `host/src/agent/omniroute.rs`: soporte por agente, lectura/escritura de la clave, `status` y
   `ensure_engine`; registrar el módulo.
3. `host/src/agent/fallback/mod.rs` + `rest.rs`: paso sintético, `step_id`, `step_name` y descanso
   separado.
4. `host/src/agent/bot/session.rs` + `launch.rs`: llamar a `apply` antes de lanzar y no pisar el modelo
   enrutado.
5. `host/src/api/host.rs` + `devices.rs`: `omnirouteStatus`, `setOmniRouteKey`, `clearOmniRouteKey` y
   `LOCAL_ONLY`.

Después: editores y pruebas.
