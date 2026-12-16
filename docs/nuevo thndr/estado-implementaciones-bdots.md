# Estado de las 50 mejoras de bdots en Codync

Auditoría del código real de Codync (no de los nombres de archivos propuestos) sobre la lista de
[50 mejoras e implementaciones](50-mejoras-implementaciones-bdots.md).

## Resultado

- **42 de 50 ya estaban implementadas** antes de esta rama.
- **6 estaban a medias** y se completan aquí.
- **0 ausentes por completo.**

Las ideas 1–15 (runtime de mini-apps, `_live`, `_data`, `_error`, `_tell`, AppLink, open items,
shell jobs, secretos, etc.), 16–30 (animaciones y componentes de Desktop/Android) y 35–50
(proxy de secretos, poda, watchers, ACTION_CLASSES, save_app, diagnóstico MCP) ya vivían en el host
y los clientes. La documentación de investigación anterior describía el estado previo a esa
integración, no el actual.

## Vacíos cerrados en esta rama

| Idea | Vacíos | Implementación |
|---|---|---|
| 32, 33 | `shape_tool_results` era código muerto; la poda de páginas/imágenes nunca se aplicaba. | `host/src/agent/context_pruner.rs`: un `ContextPruner` por sesión MCP conserva 3 páginas completas y 2 imágenes, recorta el resto a 1.000 caracteres y lo conecta en `mcp.rs`, por donde vuelven al modelo todas las respuestas de herramientas. |
| 9 | `mark_reported`/`was_reported` existían como herramientas, pero las rutinas no las usaban al notificar. | `host/src/routines/dedup.rs`: clave SHA256 de `routineId` + resultado normalizado; `publish()` omite el aviso si el mismo resultado se envió en las últimas 24 h. Los fallos nunca se deduplican. |
| 44 | `appsInBackground` se guardaba pero ninguna puerta de aprobación lo consultaba. | `host/src/agent/approval_gate.rs`: un check-in o rutina con la opción desactivada rechaza las herramientas de apps conectadas que pedirían aprobación, en vez de dejar el turno colgado esperando un toque. |
| 40 | `finish_teaching` aceptaba `navHistory`, pero nada llamaba a CDP. | `host/src/screen/browser_panel.rs` llama a `Page.getNavigationHistory` (solo Windows, donde existe el panel) y lo normaliza; `finish_teaching` lo usa cuando el grabador no lo envía. Sin panel, los eventos DOM siguen funcionando. |
| 17 | Las pestañas de Android desvanecían el relleno de una a otra en vez de deslizar una pastilla. | `TabChoice` en `Controls.kt` mide cada etiqueta y mueve una sola pastilla con el resorte de `Motion.layout()`. |
| — | Los modelos wire de bdots solo existían en host, Desktop y Android. | `BdotsModels.swift` en CodyncKit: `ActionClass`, `RulePolicy`, `RobotLook`, `ProactiveSettings`, `AppLink`, `BotApp`, `OpenItem`, `ConnectorFailure` y `MessageBookmark`, con valores por defecto para hosts antiguos. |

Cada cambio lleva tests unitarios: `ContextPruner`, deduplicación de rutinas, puerta de aprobación,
normalización del historial CDP, geometría de la pastilla y decodificación de los modelos iOS.

## Matices cerrados

- Idea 31: `LoopGuard` ya compara argumentos como JSON canónico con claves ordenadas en todos los
  niveles (`stable_json`). Codync conserva sus 3 strikes en vez de los 5 de bdots: es una decisión
  de producto para frenar antes al agente atascado, no una laguna.
- Idea 28: el compositor de chat ya disuelve el texto con una micro-escala hacia abajo al enviar o
  ejecutar un comando que limpia el borrador. El borrador solo se vacía si no se escribió nada
  durante la animación. El `.t-clear` del buscador del marketplace se mantiene.
- Grabador DOM (ideas 38–39): `start_teaching` inyecta `RECORDER` en el panel del navegador con
  `Page.addScriptToEvaluateOnNewDocument` y `Runtime.evaluate` (solo Windows, donde existe el
  panel). Devuelve `recorderInstalled` para que el agente sepa si los eventos DOM estarán disponibles.

## Catálogo ampliado de bdots

Además de las 50, `ideas-30-por-repo-como-integrarlas-2026-10-28.md` lista 22 ideas de bdots.
La mayoría ya están cubiertas (recordatorio de aprobaciones a 4 h y cierre a 24 h, `backgroundModel`,
secretos atados a origen, grabador CDP, `ACTION_CLASSES`). La idea 20 —`ask_user` con tarjeta de
opciones— quedó cerrada en `chat/ask_user.rs`: la tarjeta usa la misma forma que `AskUserQuestion`
de los agentes externos, y `respondPermission` convierte la opción elegida en el siguiente mensaje
del bot. No hace falta UI nueva. La idea 23 —«en segundo plano solo
herramientas de apps de solo lectura»— también quedó cerrada: `approval_gate.rs` rechaza cualquier
llamada a apps conectadas que llegue a la puerta de permisos cuando `appsInBackground` está apagado.
Las cuatro que seguían abiertas también quedaron cerradas:
- **Nodo de aprobación humana:** `request_approval` en `chat/ask_user.rs` reutiliza la tarjeta y la
  ruta de respuesta de `ask_user`; la decisión vuelve al chat como el siguiente mensaje del bot.
- **Pasos agrupados:** `groupWorkSteps` / `group_work_steps` pliega corridas de 3 o más pasos de
  herramienta en una línea «Worked on N steps» en Desktop, Android, iOS y el TUI, con tests.
- **Skills de diseño:** `.agents/skills/interface-review/SKILL.md` con el checklist de jerarquía,
  componentes compartidos, accesibilidad y paridad.
- **Correo entrante:** `host/src/email.rs` valida un token por bot, descarta autorrespuestas y guarda
  cada mensaje bajo `<cwd>/inbox/email/`; los métodos `emailSetup` y `emailDeliver` exponen esa
  mitad local. La dirección `usuario.bot@dominio` y el relay de correo siguen siendo externos.

Además, el panel de mini-apps de iPhone (`MiniAppsSection.swift`) usa el puente `HostClient+Bdots`
y la guía de usuario `web/content/docs/mini-apps.mdx` explica apps, enlaces y tarjetas de elección.

## Eventos de analítica

Según la regla de `AGENTS.md`, las funciones nuevas reportan uso sin contenido:
`app_link_changed` (crear/revocar/borrar, con `mode` público), `mini_app_requested` (`method`, nunca
ruta ni token) y `user_question_asked` (número de opciones, nunca la pregunta). Definidos en
`analytics/event.rs`, mapeados en `analytics/observe.rs` y documentados en
`docs/reference/analytics-events.md`.

## Lo más nuevo del repo fuente

El checkout actual de bdots está en `Documents/ref-repos/bdots` y va por delante del commit
`ce94160` con el que se escribió el doc de las 50. De sus commits recientes se portó el enlace
**submit** de `agents/app-access.ts`: un formulario público puede añadir items a colecciones
elegidas y leer solo las suyas por un recibo de 128 bits. Vive en `host/src/apps_access.rs`, se
guarda junto al app (o al crear el enlace), y `apps_runtime.rs` aplica la autorización. El tipo
`AppLinkMode` incluye `submit` en Rust, Desktop e iOS. Del mismo `guards.ts` se portó también
`TurnBudget` (`agent/bot/turn_budget.rs`): aviso al minuto, cierre de exploración a los 3 y parada
a los 5, en la línea de tiempo del bot; cada aviso se da una vez y un mensaje visible compra otro
minuto. También se actualizó la poda de contexto con los nombres de herramientas de página que
el `guards.ts` actual usa (`browser_execute`, `browser_markdown`, `browser_extract`,
`browser_scrape`, `browser_links`) y el correo con `claim_slug` de `email-directory.ts`, que
propone `nombre@codync.local` con sufijos `-2`, `-3` si el nombre está tomado.

## Lote de helpers puros (37 funciones)

Del checkout actual de bdots se portaron 37 helpers puros, agrupados en seis módulos de Rust
con tests propios y sin dependencias de cliente, base de datos ni modelo:

- `bdots_text.rs` (9): `summarize`, `format_span`, `is_noop`, `human_key`, `bare_name`,
  `choice_key`, `keep_hyphens`, `stat_tone`, `stat_size`.
- `bdots_pure.rs` (4): `append_fact`, `choice_options`, `same_endpoint`, `missing_tokens`.
- `bdots_links.rs` (7): `bot_link`, `bot_mention`, `bot_id_from_link`, `link_mentions`,
  `plain_mentions`, `mention_query`, `option_labels` (con el prefijo `codync://bot/`).
- `bdots_cron.rs` (4): `parse_cron`, `runs_between`, `next_run`, `describe_cron`.
- `bdots_desk.rs` (10): `title_of`, `without_title`, `without_trailing_links`, `links_in`,
  `discount_percent`, `compact_count`, `user_id_for_email`, `resource_kind`, `is_model_id`, `provider_of`.
- `bdots_spend.rs` (3): `tally`, `new_logs`, `advance`.

Son una biblioteca de apoyo: todas llevan `#[allow(dead_code)]` hasta que una pantalla las conecte.

## Segundo lote de helpers (25 funciones)

`bdots_more.rs` añade 25 helpers puros del bdots actual: descripción de llamadas y grupos
(`describe_call`, `step_kind`, `describe_group`), razones legibles de error (`plain_reason`),
validación de secretos y orígenes (`valid_secret_name`, `https_origin`, `redact`, `approval_key`),
slug de app, precios y monedas (`discount_percent`, `format_context`, `format_price`), imágenes y
tiendas (`sized_image`, `store_host`, `checkout_open`), y parsers de skills y modelos
(`parse_skill_ref`, `skill_source`, `parse_skill_md`, `pick_skills`, `pick_model`, `gateway_id`).
Cada uno con tests; `describe_call` está conectado a la pantalla de Insights de los cuatro clientes
como «Recent work», así que no son código muerto.

## Tercer lote de helpers (24 funciones)

`bdots_extra.rs` aporta otros 24 helpers puros: `plain_text` (HTML/MD → texto), etiquetas de
aprobación, `values_at`/`check_scopes` para límites de herramientas de apps, `tool_result_error`,
`lane_for`/`why_of`/`describe_activity` para tarjetas de actividad, `take_submit_slot` (límite de
formularios públicos), `hide_receipts`, `parse_access`, formato de dinero y previsualización de
ediciones. `plain_text` alimenta el campo «About» de la pantalla de Insights en los cuatro clientes.

## Gestor de tareas de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_task_manager.rs` añade 18 helpers, 3 constantes y 9 tipos adaptados de `features/task-manager/logic.ts` y
`lib/task-manager.ts` de **agentes-chat** (Apache 2.0): el gestor de tareas del teléfono, igual en todas las apps. El
estado de una tarea en su fila (trabajando, espera tu ok, espera una respuesta, en cola, deteniéndose, o retenida por su
computador, un plan o el presupuesto) y qué la retiene; dónde queda para quien lee (te espera a ti, trabajando o más
tarde), con las secciones ordenadas por lo que lleva más tiempo esperando o trabajando. Las tareas de un agente: las de
personas primero y luego las de sus rutinas, las más viejas antes, con cuántas trabajan, cuántas esperan a una persona,
cuántas te esperan a ti, cuáles se pueden parar y cuáles se pidieron en la conversación desde la que se abrió. También
dónde abre cada fila (el traspaso de otro agente, o su conversación; nunca una rutina ni una conversación solo de
agentes), la insignia de su cabecera (cuántas, la marca, cuántas esperan cuando algunas también trabajan y el espacio que
toma), los computadores ocupados, y el «Pedido»: quién lo pidió (tú, una persona, un agente) y dónde. Reutiliza
`bdots_app_links` para los enlaces. Los tiempos llegan en milisegundos; la palabra del servidor sobre el estado (`work`)
manda sobre el status. El endpoint `botInsights` añade el campo `taskmanager`; la sección «Task manager» se muestra en los
cuatro clientes.

## Importar agentes de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_import_phone.rs` añade 14 helpers, 5 constantes y 7 tipos adaptados de `features/agents/import.ts`,
`lib/import/shared.ts` y `lib/import/flow.ts` de **agentes-chat** (Apache 2.0): qué archivos elegidos se leen (formatos de
texto bajo su tope, nunca una clave ni un login; solo archivos comprimidos significa que el teléfono no abre ninguno),
con topes mayores para un manifiesto y lo pegado; y si un nombre es un almacén de credenciales (`.env`, `.ssh`, claves
`pem`/`p8`, `.npmrc`, `kubeconfig`, perfiles de navegador y sus cookies). El plan: los agentes uno a uno, los nuevos
primero y los omitidos al final, con su @ (otra cuando la del paquete está tomada, ninguna para un id), si se puede marcar
y cuánto pide; el resto por tipo, con un interruptor por tipo encendido mientras algo esté marcado; los que llegaron tras
aplicar; dónde aterriza la persona (la página de un agente o la pestaña de agentes, nada si se fue a medio aplicar); y los
conteos (hecho, pedido, parcial y recortados). También qué hace Pegar con el portapapeles y dónde abre cada pendiente
(Conectores, Drive o computadores). Reutiliza `bdots_markdown` para reconocer ids. El endpoint `botInsights` añade el campo
`importphone`; la sección «Agent import» se muestra en los cuatro clientes.

## Píxeles de recorrido y mes de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_pixel_strips.rs` añade 11 helpers, 5 constantes y 6 tipos adaptados de `features/browser/trail-pixels.ts` y
`features/agents/month-pixels.ts` de **agentes-chat** (Apache 2.0): la tira de píxeles tras un run del agente y su mes en
el perfil, como listas de celdas que un lienzo repite (la misma rejilla, tonos y orden Bayer que la web). Los degradados de
los ocho colores de agente y sus cinco tonos (profundos para los ojos blancos), el cuerpo del sprite (azul marino en el
cielo); una rejilla que agrupa celdas por color en el orden en que aparecen; una columna tramada; la tira con pasos
(abrir, leer, actuar, captura y fallo, cada uno con su altura) y la marca de un paso. Y el mes: cuántos días y cuál es hoy
(en UTC), el ancho mínimo de tres celdas por día, y una columna por día con su capa de fallo, con un punto en los días sin
runs y en los que están por venir. Reutiliza `bdots_connector_gallery` para mezclar colores y `bdots_reminders` para la
fecha. El endpoint `botInsights` añade el campo `pixelstrips`; la sección «Pixel strips» se muestra en los cuatro clientes.

## Misión en marcha de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_mission_track.rs` añade 15 helpers, 2 constantes y 7 tipos adaptados de `features/missions/logic.ts` de
**agentes-chat** (Apache 2.0): el plan de una misión como tira de celdas (las descartadas fuera; esperar por personas cuenta
como avanzar), «5 de 12» sin contar las descartadas, si la misión sigue abierta, y cuánto espera por ti (decisiones,
revisiones, comandos, entregas y provisionales, solo si puedes actuar). Las tarjetas de «esperando por ti»; las decisiones
tomadas, de la más nueva a la más vieja; las sesiones en el computador ahora, con sus minutos y las horas desde que empezó;
las filas del plan; la opción recomendada si está entre las suyas; y dónde trabaja (encendido, la nube sin responder,
apagado). Reutiliza la aritmética de tiempos ya portada. Los tiempos llegan en milisegundos. El endpoint `botInsights` añade
el campo `missiontrack`; la sección «Mission track» se muestra en los cuatro clientes.

## Selectores de agentes-chat (20 adiciones + UI en 4 clientes)

`bdots_picker_sections.rs` añade 13 helpers, 5 constantes y 2 tipos adaptados de `features/shared/picker-sections.ts`,
`features/dashboards/option-pick.ts`, `features/connectors/nav.ts` y `features/connectors/pick-level.ts` de
**agentes-chat** (Apache 2.0): el selector de la app, de una opción o de varias. Las opciones en tramos bajo el encabezado
de su sección (una sin sección abre un tramo propio, y las siguientes sin sección lo continúan); lo que lee una búsqueda
(palabras, línea, grupo y palabras clave); cuándo aparece el campo (desde nueve opciones o si se pide); filtrar y lo
visible; marcar y desmarcar varias. Los niveles de un agente en un servicio o buzón (ninguno, leer, escribir) con su marca
(ojo tachado, ojo, pluma); y los enlaces de Conectores con sus parámetros codificados (los ausentes fuera). Reutiliza
`bdots_search_extra` para la búsqueda y `bdots_app_links` para codificar. El endpoint `botInsights` añade el campo
`pickersections`; la sección «Picker lists» se muestra en los cuatro clientes.

## Entrar y llegar de agentes-chat (20 adiciones + UI en 4 clientes)

`bdots_sign_in_steps.rs` añade 12 helpers, 3 constantes y 5 tipos adaptados de `features/auth/sign-in-flow.ts`,
`auth/arrive.ts`, `agents/setup/steps.ts` y `chats/thread-work.ts` de **agentes-chat** (Apache 2.0): entrar y crear cuenta
como pantallas empujadas. El correo primero y luego cada paso que pide la respuesta del servidor (contraseña, proveedor,
sin contraseña, nombre, cerrado, caducado, olvidé): su ruta, el enlace con su flujo, cuántas pantallas hay encima (leído
del enlace, uno si no dice nada) y de dónde vino el reinicio; un id de flujo nuevo con el reloj en base 36 y un contador; y
el flujo que guarda el correo (pantalla, token de acceso temprano, correo y opciones). Después de una invitación o una
petición aprobada, se abre el **#general** del espacio. En un espacio personal y solo, «quién le habla» sale de la lista
mientras la audiencia sea la de por defecto; con gente elegida se queda. Y al cerrar o archivar hilos: cuáles tienen
trabajo, si hay que preguntar y qué palabras usa el aviso. El endpoint `botInsights` añade el campo `signinsteps`; la
sección «Sign-in steps» se muestra en los cuatro clientes.

## Agentes en líneas de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_team_lines.rs` añade 9 helpers, 3 constantes y 10 tipos adaptados de `features/agents/logic.ts` de
**agentes-chat** (Apache 2.0): quién trabaja ahora y las líneas de Agentes. Las tres secciones: **Esperando por ti**
(cada agente una vez, su primera petición y cuántas hay, y su primer trabajo), **Trabajando ahora** (el primer trabajo de
cada agente en el orden de la lista, más los que están en sitios que no lees) y **Libres** (la última conversación, una
línea de su cuerpo, primero los que duermen esperando su computador, luego lo más reciente y por nombre). También: agentes y
conversaciones ocupadas; cuánto hace en la unidad entera mayor y su forma corta; lo que gasta el mes (dinero solo si la API
lo da y hay presupuesto, si no el porcentaje, con la fracción acotada); y qué puede usar un agente (apps y áreas
integradas, concedidas o heredadas, o todo). Reutiliza `bdots_markdown` para la vista previa. El endpoint `botInsights`
añade el campo `teamlines`; la sección «Team lines» se muestra en los cuatro clientes.

## Conversas a tu manera de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_chats_arrange.rs` añade 14 helpers, 2 constantes y 5 tipos adaptados de `features/chats/home-layout.ts` y
`chats/split.ts` de **agentes-chat** (Apache 2.0): Conversas como la persona la arregló y la conversación que un split
muestra al lado de su lista. Las partes que cambian de sitio, la que puede ocultarse pero siempre va al final, el orden
recordado (una parte que no se nombra toma su sitio por defecto; un nombre que ya no se conoce se descarta; nada repetido),
mostrar/ocultar (Recientes siempre se ve) y mover; lo que se guarda (nada si es el predeterminado) y si es el
predeterminado. La conversación de una fila (hilos y misiones llevan su hilo; un agente sin ninguna no tiene), la primera
de una lista, la empujada sobre las pestañas, la de un enlace (nunca la de una petición de ayuda), y qué hace el cambio de
tamaño de ventana: al cerrar, la elegida se empuja; al abrir, la empujada vuelve al split. Reutiliza `bdots_app_links`
para los ids seguros. El endpoint `botInsights` añade el campo `chatsarrange`; la sección «Chats layout» se muestra en los
cuatro clientes.

## Invitaciones de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_auth_invites.rs` añade 15 helpers, 2 constantes y 10 tipos adaptados de `features/auth/links.ts`,
`invite-steps.ts` y `where.ts` de **agentes-chat** (Apache 2.0): una invitación abierta antes de entrar. Su token (base64
url-safe, 16 a 200), cómo se recuerda (enlace con `link:`, correo con su prueba tras un punto), qué hace entrar con ella
(un correo se acepta; la página de un enlace vuelve a abrirse para pedir unirse) y la línea que dice a dónde lleva el
inicio de sesión (pedir unirse o unirse), salvo si ya está cerrada. La petición que hizo este teléfono: sus tres pasos
(correo, código, tú), su progreso, cuándo hay comprobación anti-bots, cómo se guarda y se lee, y qué contesta una
comprobación (dentro, pendiente, rechazada o terminada); vuelve a la espera solo desde un arranque sin sesión. También las
partes en negrita de una frase traducida (`<b>…</b>`) y a dónde va «servidor propio» (o cerrar si ya está en la nube). El
endpoint `botInsights` añade el campo `authinvites`; la sección «Invite links» se muestra en los cuatro clientes.

## Esperas y novedades de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_waiting_now.rs` añade 14 helpers, 3 constantes y 11 tipos adaptados de `features/chats/waiting.ts` y `chats/now.ts`
de **agentes-chat** (Apache 2.0): lo que espera por ti y lo que acaba de terminar. La lista en un orden (peticiones, la
que antes caduca, misiones y preguntas), con el peso de una misión (lo que espera dentro) y su enlace; el total; lo que
espera en una misión o en uno de sus hilos; la forma de la tira (la primera, cuántas más, las caras siguientes) y las
palabras de cada tipo. Y lo terminado: runs que dejaron de estar en curso y en los que el agente habló el último después
de empezar (sin contar el computador ausente, una persona, una respuesta anterior o un DM ya leído), misiones y rutinas
no leídas del inbox, la más nueva aún fresca y no descartada, lo guardado por clave (más nuevo primero, con tope) y la
línea del saludo. Los tiempos llegan ya en milisegundos. Reutiliza `bdots_app_links` para el enlace de la conversación.
El endpoint `botInsights` añade el campo `waitingnow`; la sección «Waiting now» se muestra en los cuatro clientes.

## Espiar bajo el chat de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_chat_peek.rs` añade 14 helpers, 9 constantes y 5 tipos adaptados de `features/chat/peek.ts`,
`features/chats/team-peek.ts` y `ui/toolbar-glass.ts` de **agentes-chat** (Apache 2.0): el agente que asoma bajo el final
de una conversación y el equipo que asoma bajo Conversas. Cuánto se ha tirado de la lista más allá de su final, si el
teclado está quieto, qué sigue la cara al soltar (menos que al arrastrar), cuándo el teléfono toca una vez (armado en la
marca y desarmado por debajo del rearme), y dónde queda la cara: sube recta con el tirón y llega a la marca; con
movimiento reducido solo aparece. Quién asoma (el agente de un DM, si no el último que habló) y el equipo: la mano derecha
primero, luego los agentes de los DMs recientes, cada uno una vez, nunca uno oculto; la fila con la primera cara en el
medio y las demás hacia fuera con su rango; dónde se apoya (la barra de pestañas o el cristal de la barra inferior del
iPhone, con el campo de búsqueda y sus extremos redondos) y cuántas caras caben. El endpoint `botInsights` añade el campo
`chatpeek`; la sección «Chat peek» se muestra en los cuatro clientes.

## Revisión de herramientas de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_tool_review.rs` añade 16 helpers, 5 constantes y 5 tipos adaptados de `features/connectors/review.ts` de
**agentes-chat** (Apache 2.0): la revisión al conectar un servicio. Dónde abre la hoja (un servicio nuevo por lo que hace;
una conexión por quién la usa; un administrador puede pedir otro paso), qué muestra la revisión (las herramientas del
servidor, el catálogo, cargando o nada todavía), las herramientas que esperan decisión, y el estado de la persona: el nivel
elegido de cada herramienta (el suyo o el del servidor), las que siguen esperando, los niveles que admite (las sensibles
solo pedir o apagarse), OK, «aceptar las sugerencias» y «revisar de nuevo». La lista por tema con lo que encuentra la
búsqueda y las que esperan; y el enlace de vuelta del inicio de sesión (`/connectors?connected=`). Reutiliza
`bdots_tool_labels` para nombrar, agrupar y buscar herramientas. El endpoint `botInsights` añade el campo `toolreview`; la
sección «Tool review» se muestra en los cuatro clientes.

## Rutas de archivos en vivo de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_live_routes.rs` añade 16 helpers, 6 constantes y 2 tipos adaptados de `features/live-files/routes.ts` y
`slides/routes.ts` de **agentes-chat** (Apache 2.0): dónde abren los archivos en vivo y sus marcas. La pantalla de cada
tipo (hoja, diapositivas, lienzo, documento), los tipos que crea «Nuevo», su icono de línea y su SF Symbol, y la marca de
la conversación de un archivo (imagen, vídeo, PDF o su tipo). La ruta propia de un archivo (con el mensaje desde el que se
abrió, si lo hay), la de «quién está aquí», y las pantallas empujadas de una presentación: una diapositiva grande,
presentar (desde una diapositiva o siguiendo a quien presenta, con su id de cliente), las palabras de un cuadro de texto o
de una forma del lienzo, y los diseños para una diapositiva nueva o su nuevo aspecto. También los símbolos de las
herramientas del editor. El endpoint `botInsights` añade el campo `liveroutes`; la sección «Live routes» se muestra en los
cuatro clientes.

## Archivos en vivo de agentes-chat (20 adiciones + UI en 4 clientes)

`bdots_live_room.rs` añade 10 helpers, 5 constantes y 5 tipos adaptados de `features/live-files/logic.ts` y
`canvas/dots.ts` de **agentes-chat** (Apache 2.0): un archivo en vivo en el teléfono. Lo que dice la barra sobre la
conexión (abriendo, guardado, guardando, sin conexión, sin conexión con cambios en el teléfono, solo lectura) y por qué no
abre (falta, sesión cerrada, roto). Dónde está alguien: su actividad (sin el prefijo `live.activity.`), el rango que
seleccionó (con el nombre de la hoja si hay más de una: `Ventas!B4:C10`), su diapositiva, las formas que edita, editando o
mirando. Las caras que caben en la barra (sin esta persona) y los grupos de «quién está aquí» (quien edita, luego quien
mira, esta persona primero). Qué es un archivo de Office por su nombre o por cómo se muestra, y el color de un plano de
puntos como RGBA recto. Reutiliza `bdots_color_pick` para el hex. El endpoint `botInsights` añade el campo `liveroom`; la
sección «Live room» se muestra en los cuatro clientes.

## Documento en vivo de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_doc_edit.rs` añade 17 helpers, 3 constantes y 5 tipos adaptados de `features/live-files/document/text.ts` y
`logic.ts` de **agentes-chat** (Apache 2.0): editar las palabras de un documento en vivo carácter a carácter. El cambio
**más pequeño** entre dos textos (lo que comparten en los extremos se queda) y dónde cae el cursor tras el tecleo de otro;
un trozo de runs conservando sus marcas; las marcas que llevan las palabras (una marca que puede solaparse se guarda como
`nombre--<hash>`, y se lee por su nombre) y poner o quitar una. El estilo de un bloque (párrafo, títulos, cita, código),
su lista alternada (la misma otra vez vuelve a párrafo) y la cita; los números de una lista numerada contados por niveles
consecutivos; y lo que «Preguntar a Atlas» cita de un bloque, con su etiqueta corta y el texto recortado. Una cita de
varias partes se edita en un computador. Reutiliza `bdots_doc_blocks` solo como vecino (aquí se editan bloques vivos, no
markdown). El endpoint `botInsights` añade el campo `docedit`; la sección «Document editor» se muestra en los cuatro
clientes.

## Presencia de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_presence_board.rs` añade 15 helpers, 3 constantes y 6 tipos adaptados de `apps/mobile/src/features/status/logic.ts`
y `packages/client/src/lib/presence.ts` de **agentes-chat** (Apache 2.0): lo que una persona elige. La disponibilidad
(auto, ausente, ocupado, fuera, oculto) y cómo se aparece con cada una; lo que se lee de cómo apareces; el borrador con su
emoji, su línea y hasta cuándo dura; si el borrador es una de las sugerencias tal como se eligió. Cuándo se borra una
línea: media hora, una, dos o cuatro horas, al final del día local (23:59) o hasta el domingo por la noche. Las caras de
un agente: retenido, fuera de la oficina, sin IA, esperando por ti, trabajando, inactivo o libre; un run que esta app oye
lo mantiene trabajando salvo que los operadores lo retengan, y estar trabajando implica IA. También: por qué está apagado
(`out`, `offline`, `noAi`), qué línea lleva en una lista (su trabajo, su línea o el porqué), una línea caducada que ya no
se lee, y la palabra de cada cara. Reutiliza el inicio del día local de `bdots_reminders`. El endpoint `botInsights` añade
el campo `presence`; la sección «Presence» se muestra en los cuatro clientes.

## Dispositivos de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_device_notices.rs` añade 12 helpers, 4 constantes y 5 tipos adaptados de `apps/mobile/src/features/devices/logic.ts`
de **agentes-chat** (Apache 2.0): los avisos de dispositivo. Una notificación de dispositivo trae sus ids, el aparato
(por su etiqueta, o el título del último mensaje), para quién trabaja el agente y qué está haciendo; el tool que hay que
encender o la CLI que instalar solo donde toca, y la carpeta que espera un agente. Un run en espera de un dispositivo se
lee de su meta (`deviceWait`, o `brainUnavailable` con `kind: "device"`) y deja de esperar cuando su estado sale de
`waiting`. También: dónde está la página de un aparato (teléfono, computador o la lista, solo con un id seguro), qué
computadores pueden tomar un teléfono de esta persona, cuál es el teléfono en la mano (el modelo de esta plataforma, o
el único real), qué estados pueden tomar trabajo, los pasos de Android y de iPhone (con sus razones) y el `?kind=` de
«Conectar un dispositivo». El endpoint `botInsights` añade el campo `devicenotices`; la sección «Device notices» se
muestra en los cuatro clientes.

## Hoja de cálculo de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_sheet_edit.rs` añade 15 helpers, 3 constantes y 3 tipos adaptados de
`apps/mobile/src/features/live-files/spreadsheet/edit.ts`, `grid-view.ts` y `a1.ts` (paquete live) de **agentes-chat**
(Apache 2.0): escribir en una hoja en el teléfono. El problema de una fórmula en palabras (argumentos con su función y
mínimo/máximo, texto inesperado, paréntesis o comilla sin cerrar, demasiado larga o lejana), y lo que la hoja rechaza
(texto o fórmula demasiado largos, límite, celda combinada). Mientras se escribe una fórmula, una referencia solo entra
tras `=`, `(`, un operador o el separador de argumentos; la que se acaba de poner se cambia por la siguiente al tocar
otra celda. Las direcciones: columna a letra y vuelta (hasta 16.384), celda (`B4`), bloque (`B2:E9`, filas enteras
`3:3`, columnas `B:B`) y el nombre de una hoja entrecomillado cuando hace falta (`'It''s'`). Un bloque que toca una
combinación crece para cubrirla entera; la selección de un arrastre va en orden; y las líneas de la rejilla se dibujan
como segmentos, con las filas y columnas congeladas quietas. Reutiliza la cámara y los ejes de `bdots_sheet_camera`. El
endpoint `botInsights` añade el campo `sheetedit`; la sección «Sheet editor» se muestra en los cuatro clientes.

## Equipo de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_team_board.rs` añade 13 helpers, 2 constantes y 9 tipos adaptados de `apps/mobile/src/features/team/logic.ts` y
las vistas del equipo del cliente (`agent-groups.ts`, `team-views.ts`) de **agentes-chat** (Apache 2.0): la Equipe del
teléfono. La **lista por sector** (cada sector en el orden del espacio, con sus agentes en el del sector, y los que no
tienen sector al final, como llegaron); el **organigrama** por la persona o el rol al que responde cada agente (un rol
que responde por agentes es una columna propia, `role:<id>`, y los que no tienen a nadie van al final), dibujando a
cada agente una sola vez aunque las líneas guardadas hagan un ciclo, con una fila por línea y un informe un paso más
adentro; y el **mapa** por canal (cada agente en todos sus canales, y los que no están en ninguno al final). La mano
derecha nunca aparece. El endpoint `botInsights` añade el campo `teamboard`; la sección «Team board» se muestra en los
cuatro clientes.

## Tipos de widget de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_dashboard_kinds.rs` añade 13 helpers, 3 constantes y 8 tipos adaptados de
`apps/mobile/src/features/dashboards/kinds.ts` de **agentes-chat** (Apache 2.0): los tipos nuevos de widget sin React.
El **mosaico** del tablero (las tarjetas que casi coinciden acaban en la misma línea, con el hueco contado; una de dos
columnas cierra la fila), las **barras** de un ranking como parte de la mayor, el **embudo** (pasos sobre una pista del
ancho del primero, lo conservado y lo perdido como partes de ese primero, y qué porcentaje siguió), las **partes de un
todo** (porcentajes enteros que suman 100, redondeando al alza los mayores restos) y el **calendario de días** (una
columna por semana, lunes arriba, los últimos días con su nivel contra el más ocupado, el último marcado y dónde empieza
cada mes con sitio para su palabra). También: cuántas semanas caben, el tick de un chequeo (bien, lento, caído), el
tamaño de los números según cuántos van en fila y su número de columnas en media o ancha. El endpoint `botInsights` añade
el campo `dashboardkinds`; la sección «Dashboard kinds» se muestra en los cuatro clientes.

## Editor y creación de agentes de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_agent_edit.rs` añade 14 helpers, 7 constantes y 7 tipos adaptados de `apps/mobile/src/features/agents/edit.ts`
y `new-agent.ts` de **agentes-chat** (Apache 2.0): el aspecto de un agente y quién puede cambiar qué, lo que manda una
guardada, y los pasos de «Criar agente» en el teléfono. Un aspecto siempre tiene todas sus partes («none» cuando no
lleva nada) y un `#rrggbb` propio también es color; «Sortear» da uno distinto del actual (seis intentos y, si no, otro
color). Quien administra cambia todo; quien edita, el rol y las instrucciones; su propia persona además el aspecto y si
otros pueden consultarlo. La guardada manda solo lo que cambió y puede cambiarse (el nombre vacío nunca sale; quien
renombra mueve el @). Y el flujo: dónde queda cada paso, qué lo frena (rol, nombre y @ libre, con la regla del servidor
reutilizada de `bdots_me`), el siguiente, el enlace de «cambiar» desde Revisar, «2 de 4» contado desde el paso de
entrada, y cuántas pantallas del flujo hay encima para salir de todas a la vez. El endpoint `botInsights` añade el campo
`agentedit`; la sección «Agent editor» se muestra en los cuatro clientes.

## Selector de color de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_color_pick.rs` añade 11 helpers, 9 constantes y 4 tipos adaptados de
`apps/mobile/src/features/agents/color-pick.ts` de **agentes-chat** (Apache 2.0): la matemática de la hoja de color
personalizado y la ficha de dos tonos que hace. Los mismos pasos que el motor de los agentes (HSV ↔ RGB, HSL, la
luminancia WCAG y la mezcla), redondeando donde redondea, para que la ficha que se dibuja mientras se arrastra sea la
que queda al elegir. El **fondo** de la ficha mantiene su luminosidad donde los ojos blancos todavía se leen encima; el
**tono de arriba** empieza más claro, con tope, y se oscurece hasta que ni él ni la mitad de la ficha deslumbran. Se
reutilizan `bdots_avatar` para la luminancia relativa y `bdots_connector_gallery` para mezclar dos colores hex. El
endpoint `botInsights` añade el campo `colorpick`; la sección «Color picker» se muestra en los cuatro clientes.

## Tu cuenta de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_me.rs` añade 15 helpers, 3 constantes y 11 tipos adaptados de `apps/mobile/src/features/me/logic.ts` de
**agentes-chat** (Apache 2.0): «Você». El formulario de la cuenta: el @ se guarda en minúsculas, sin espacios y sin la
arroba inicial, y vale de 2 a 32 caracteres (el primero letra o dígito en minúscula, el resto además `-` y `_`); el
formulario dice si falta el nombre o el @ no vale, y OK solo manda lo que cambió (el nombre a la cuenta, el @ y la zona
al espacio, y la zona puede volver a la del espacio). Los códigos del servidor para el @ se traducen a nuestras palabras.
La foto que se sube decide su tipo por los **bytes** primero (JPEG, PNG o WebP), luego por el tipo declarado y el
nombre; la base64 tiene su tope. «N contigo» cuenta los issues abiertos (ni hechos ni cancelados) de los que soy
asignado. También: la última conversación de cada espacio guardada en el teléfono, el enlace que abre una conversación,
las conversaciones en las que estoy (mis canales y mis DMs), **qué abre la app al arrancar** (el canal elegido si estoy
en él, o donde estaba en cualquier dispositivo, o Conversas), cuántos espacios hay más y en cuántos servidores, y si el
servidor ofrece afiliados. El endpoint `botInsights` añade el campo `accountform`; la sección «Your account» se muestra
en los cuatro clientes.

## Constelación de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_constellation.rs` añade 16 helpers, 3 constantes y 11 tipos adaptados de
`apps/mobile/src/features/constellation/logic.ts` de **agentes-chat** (Apache 2.0): un cielo de lo que sabe el equipo.
En el mapa de **memorias** entran las más usadas que siguen existiendo (tope de 60), cada una atada a su agente y con
la luz encendida si se usó en el último día; el de la **wiki** une las páginas entre sí y a cada agente con lo que leyó
esta semana; el mapa **web** pesa cada página por cuántos enlaces la tocan. La estrella más enlazada es donde abre el
mapa; las páginas enlazadas desde una, sin repetir ni contarse a sí misma; el cielo pequeño conserva las estrellas más
fuertes y sus enlaces; un cielo quieto se estira a la forma de su ventana sin encoger nombres, y los nombres que se
tapaban ceden (primero la elegida, luego los agentes, sus vecinas y las más usadas). Se dibuja con cuadraditos de dos
puntos: la línea entre dos estrellas, el anillo de doce alrededor de la elegida y los sprites (estrella de cuatro puntas
para una página, diamante para una memoria o un agente). El encuadre nunca se acerca más de 1:1. El endpoint
`botInsights` añade el campo `constellation`; la sección «Constellation» se muestra en los cuatro clientes.

## Wiki de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_wiki.rs` añade 16 helpers, 3 constantes y 5 tipos adaptados de `apps/mobile/src/features/wiki/logic.ts` de
**agentes-chat** (Apache 2.0): la wiki en el teléfono. El hogar con sus fijadas (por título), las editadas
recientemente (solo cuando hay más páginas que las que muestra), las carpetas con **cuántas páginas tienen a cualquier
profundidad** y las páginas de la raíz; la pantalla de una carpeta; la búsqueda, que exige todas las palabras (con
acentos plegados) en título, carpeta, etiquetas o extracto y pone delante los títulos que coinciden; y las sugerencias
del editor, primero las que empiezan y luego las que contienen. El texto de una página se parte en tramos con sus
`[[enlaces]]` (destino y etiqueta; el enlace sin etiqueta muestra la página sin su encabezado) y los incrustados
(`![[foto.png]]`) quedan como su nombre en cursiva. Además: el slug de la ruta (solo letras, números, puntos, guiones
y barras, decodificado), las carpetas en uso, los recientes recordados por espacio (primero, una vez, con tope), «Seguir
leyendo» en el orden recordado y sin las páginas que ya no existen, y el texto sin el primer encabezado cuando repite el
título (la línea queda en blanco para no mover las tareas). El endpoint `botInsights` añade el campo `wiki`; la sección
«Wiki» se muestra en los cuatro clientes.

## Recordatorios de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_reminders.rs` añade 14 helpers, 4 constantes y 3 tipos adaptados de `apps/mobile/src/features/reminders/logic.ts`
de **agentes-chat** (Apache 2.0): «Lembrar», con la hora local del dispositivo como milisegundos desde la época más el
desfase en minutos al este de UTC (nada aquí lee un reloj). Los tiempos rápidos («en una hora», «esta noche»,
«mañana por la mañana»): esta noche es a las 19:00 y solo se ofrece mientras falte al menos un cuarto de hora; mañana
por la mañana, a las 9:00. El paso de minutos va de 15 en 15 dando la vuelta al reloj (23:45 + 15 = 0:00); los días a
elegir son hoy y los siguientes a medianoche local; el selector empieza dos horas después en punto, o mañana a las
9:00 si eso ya es muy de noche. Las mismas comprobaciones del servidor antes de preguntar (en el futuro y como mucho un
año por delante), la hora ISO con el desfase (`2026-10-17T22:30:00-03:00`) y el texto amable de cada código de error.
El endpoint `botInsights` añade el campo `reminders`; la sección «Reminders» se muestra en los cuatro clientes.

## Barra inferior (dock) de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_dock_places.rs` añade 10 helpers, 12 constantes y 3 tipos adaptados de `apps/mobile/src/features/dock/logic.ts`
de **agentes-chat** (Apache 2.0): los lugares que alcanza la barra inferior del sistema. Las raíces con barra y lo que
abre su menú, cada uno en una hoja sobre Chats (con Miembros y Conectores en su grupo); la hoja de una sección (la de
la app o la de una build de medición, con su consulta); el símbolo de «los lugares»; los dos grupos de pantallas
(`(main)` y `(sheet)`) y la ruta de una sección. Un enlace se lee como ruta con su consulta o como objeto con sus
parámetros: su camino, y cambiarlo conservando consulta y parámetros. Una **conversación** es su canal y su hilo (el
hilo igual al canal es el canal); se lee de una ruta o de un enlace (`/chat/<id>` o `/chat/[channelId]`). Y **a dónde
va un enlace**: si ya nombra su grupo, tal cual; acoplada la barra, la raíz de una sección abre su hoja; con una hoja
abierta, una conversación abre bajo las hojas y cierra la hoja (la misma que está delante la cierra encima, y otra
sale de la hoja y se empuja desde abajo), y una raíz de pestaña sale de la hoja. El endpoint `botInsights` añade el
campo `dockplaces`; la sección «Dock places» se muestra en los cuatro clientes.

## Miembros e invitaciones de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_member_invites.rs` añade 22 helpers, 1 constante y 3 structs adaptados de
`apps/mobile/src/features/members/logic.ts` de **agentes-chat** (Apache 2.0): los miembros y sus invitaciones en el
teléfono. Las personas por nombre; las peticiones con la enfocada primero; lo que se puede hacer con una persona
(cargos, quitar, o salir); quién puede invitar (los dueños y quien tenga un cargo que lo conceda). Las invitaciones
**caducadas ya no abren** aunque la lista diga otra cosa; las pendientes van de la más nueva a la más vieja, igual que
las enviadas; sus cargos se nombran (un dueño es su propio cargo) y sus acciones cambian si el servidor no manda
correo. Las direcciones se leen de un texto pegado (separadores, `mailto:` fuera) y se añaden una sola vez; cada una va,
necesita arreglo, ya es miembro o ya está invitada, y al enviar **solo quedan las que hay que arreglar**. El enlace
propio del espacio es el que renueva, si sigue vigente; un agente coincide por nombre y cargo con todas las palabras
de la búsqueda, con acentos plegados. También: qué se guarda al escribir (una dirección cerrada se añade, una abierta
se queda), los canales que se ofrecen (#general y los públicos o míos) y lo que dice un rechazo de sugerencia por su
código. El endpoint `botInsights` añade el campo `memberinvites`; la sección «Member invites» se muestra en los cuatro
clientes.

## Cámara de la pantalla remota de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_screen_viewport.rs` añade 13 helpers, 11 constantes y 5 structs adaptados de
`apps/mobile/src/features/computer/screen-view.ts` de **agentes-chat** (Apache 2.0): la cámara sobre la pantalla del
agente y el cursor. En píxeles del escritorio, con `s` la escala a puntos del teléfono: el escritorio entero cabe en la
caja, y en control la vista arranca más cerca (2,2× en vertical) para que sus blancos tengan sitio. La esquina de la
cámara se queda en el escritorio, **centrada** en el lado en que la caja es mayor. Un zoom mantiene bajo el dedo el
punto del escritorio; el desplazamiento lento apunta y el rápido viaja (0,8 → 2,8), y más cerca cubre menos. Al rodar la
vista lo que la cámara no puede tomar queda para la página; el cursor que se acerca al borde mueve la vista solo lo
justo; al cambiar la caja el zoom se queda. Y el **arrastre**: una pulsación mantiene el botón izquierdo, y también un
toque poco después de un toque que se mueve (ventana de 300 ms); al levantar se suelta, y un toque con el botón pulsado
no es un clic. El endpoint `botInsights` añade el campo `screenviewport`; la sección «Screen viewport» se muestra en los
cuatro clientes.

## Sesiones de código de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_code_sessions.rs` añade 17 helpers, 4 constantes y 4 tipos adaptados de
`apps/mobile/src/features/coding/logic.ts` de **agentes-chat** (Apache 2.0): las sesiones de código del teléfono. La
lista, una sesión nueva y dónde trabaja; el chat de una sesión (su hilo en su canal), sus gentes, su terminal, su
carpeta y su archivo, y el **diff** de la rama entera, de un cambio sin confirmar o de un commit (con la ruta
codificada, reutilizando `encode_component`). La rama pierde el `agentes/<handle>/` de su agente; un proyecto solo en
el ordenador del agente es un nombre sin dueño (con `/` o `:` es remoto). Las sesiones se agrupan por proyecto, el más
nuevo primero y cada una la más nueva primero; su estado dice el PR o el trabajo, y espera cuando espera a alguien. Los
stats son «+52 −10», nada hasta leer el cambio o si nada cambió; cada cambio tiene la letra de `git status` (M, A, D, R,
U). Una ruta se parte en nombre y carpeta, y una carpeta lista sus subcarpetas (con cuántos archivos tienen) y luego
sus archivos, por nombre. El endpoint `botInsights` añade el campo `codesessions`; la sección «Code sessions» se
muestra en los cuatro clientes.

## Gestos de voz de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_voice_gesture.rs` añade 16 helpers, 11 constantes y 3 structs adaptados de
`apps/mobile/src/features/voice/logic.ts` de **agentes-chat** (Apache 2.0): los mensajes de voz del teléfono, la parte
sin dispositivo. Una pulsación graba tras 220 ms; deslizar a la izquierda borra y arriba fija; Android no prepara el
grabador dos veces. Los niveles de los decibelios (−50 es silencio) se vuelven barras (la más fuerte de cada tramo) y
la onda se dibuja en celdas cuadradas de 4 con paso 6, dejando el hueco de su asa de 8 para que nunca cubra una
columna; un deslizamiento da la posición con el centro del asa, hasta 0,999. También: el reloj que cuenta atrás en los
últimos 15 s, las velocidades que giran (1,5×, 2×, 1×) y la que guardó un dispositivo, las esperas de subida
(2/5/15/30 s), el veredicto de una respuesta (hecho, reintentar con 408/429/5xx, rechazada) y los campos del formulario
de subida (duración, picos, cliente y los extras). El endpoint `botInsights` añade el campo `voicegesture`; la sección
«Voice gesture» se muestra en los cuatro clientes.

## Tareas (issues) de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_issue_board.rs` añade 22 helpers, 3 constantes y 4 structs adaptados de `apps/mobile/src/features/issues/logic.ts`
de **agentes-chat** (Apache 2.0): las tareas del teléfono. Nadie marca «comprometida»: está en curso cuando un agente
empieza, en revisión cuando enlaza un PR, y en curso sin ejecución viva es **estancada**; la fila de la lista solo dice
lo que pasa dentro de su etapa (trabajando, esperando a alguien, estancada, un PR en revisión). Los filtros (abiertas,
mías, con agentes, hechas) y las secciones por etapa con sus **columnas del tablero** en orden (rango y luego la más
nueva), mostrando nombres solo donde el tablero está personalizado; las tareas como lista única («mías», cada etapa, lo
hecho hoy), cada una **una sola vez** y con lo urgente primero. También: el título sin marcas (reutiliza
`bdots_markdown`), el selector de columna, el progreso de criterios, el último PR, el paso actual, minutos desde el
inicio, si va tarde, el número de ruta, y las fechas de «hoy / mañana / viernes / próxima semana» (reutiliza
`bdots_calendar_pager`; el viernes es el de esta semana, o el siguiente desde el viernes). El endpoint `botInsights`
añade el campo `issueboard`; la sección «Issue board» se muestra en los cuatro clientes.

## Reproductor de vídeo de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_video_controls.rs` añade 18 helpers, 7 constantes y 2 tipos adaptados de
`apps/mobile/src/features/files/video-controls.ts` de **agentes-chat** (Apache 2.0): las reglas del reproductor de
vídeo del teléfono. Un toque no puede pasar por encima, así que en un vídeo que se reproduce con los controles
escondidos el primero los trae y el siguiente pausa; uno terminado vuelve a empezar. Los controles solo descansan
mientras reproduce, sin dedo en la línea de tiempo y sin lector de pantalla, y la fase que dice el reproductor conserva
un final y un vídeo que nunca empezó. El reloj se rellena al ancho de la duración (espacios de figura) para que nada a
su lado se mueva al contar, y la barra deja fuera primero la duración, luego el sonido y luego el reloj. La perilla
recorre media perilla desde cada extremo; una fracción y un momento se convierten con la duración (nada sin ella); un
deslizamiento manda el segundo al reloj como mucho cada 120 ms; un paso de lector de pantalla son 5 s dentro del
vídeo; un momento junto al final empieza de cero. El endpoint `botInsights` añade el campo `videocontrols`; la sección
«Video controls» se muestra en los cuatro clientes.

## Tablero de dashboards de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_dashboard_board.rs` añade 24 helpers, 4 constantes, 1 struct y 1 enum adaptados de
`apps/mobile/src/features/dashboards/logic.ts` de **agentes-chat** (Apache 2.0): los dashboards y widgets del teléfono.
El dither de un widget se calcula celda a celda con la tabla Bayer ya portada (`bdots_aurora_field`), y sus celdas se
pintan como píxeles RGBA (una textura en vez de miles de rectángulos). Los caminos SVG de barras (esquinas de arriba) y
de rectángulos redondeados se generan con dos decimales sin ceros de sobra. El tablero de 2 columnas deja a un widget
ancho una fila propia y empareja los demás; su miniatura reparte fichas en dos columnas y corta lo que no cabe. Los
números de un gráfico llevan más decimales cuanto más pequeños y agrupan millares; una unidad va delante si es moneda
y detrás si no. También: qué barras conservan su texto (y si caben los valores), el relleno de una meta, **Organizar**
(cambia un widget con el de al lado y las fichas fijas se quedan; si algo cambió), lo que ofrece el menú de un tablero
según permisos y audiencia, el tablero real de Inicio, y el **test de un widget nuevo**: su clave (pregunta, agente y
formato), la fase (sin probar, probando, bien, falló, obsoleta), la acción (Crear solo tras un test bueno), el título
al confirmar y los agentes que coinciden con una búsqueda. El endpoint `botInsights` añade el campo `dashboardboard`;
la sección «Dashboard board» se muestra en los cuatro clientes.

## Deslizar a You de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_you_sky.rs` añade 16 helpers, 12 constantes y 2 structs adaptados de `apps/mobile/src/features/you-sky/logic.ts`
de **agentes-chat** (Apache 2.0): el gesto de deslizar a la derecha en Chats para abrir You a través del cielo del
espacio. El cielo sigue al dedo uno a uno hasta `REACH` y resiste después (reutiliza `rubberband` de `bdots_chat_pull`);
pasado `COMMIT` la marca está entera y abre los ojos, y bajo `UNARM` se deshace otra vez. Un soltar abre si está armado
o si el impulso habría cruzado la línea. La marca se forma **celda a celda** en el orden del motor (desde abajo a la
izquierda, con un ruido estable por celda); tu foto empieza después del logo y solo se completa armada. También: la
densidad del cielo, el progreso del tirón, el estado del cielo al tirar y al abrir (con el deshielo de la marca en el
barrido), el modo reducido (cielo entero que aparece con un fundido), la altura de la marca entre la barra y la barra de
pestañas, cuánto cede Chats, la geometría de la marca (motor, logo del espacio o tu foto sola, con sus esquinas y la
foto en la esquina) y el campo del cielo con su borde disuelto y el claro alrededor de la marca. El endpoint
`botInsights` añade el campo `yousky`; la sección «You sky» se muestra en los cuatro clientes.

## Filas de conversación de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_chat_rows.rs` añade 20 helpers, 7 constantes, 2 structs y 1 enum adaptados de `apps/mobile/src/features/chat/logic.ts`
de **agentes-chat** (Apache 2.0): las reglas puras de una conversación. La fila de un mensaje tiene su sangría a cada
lado (60/16, burbujas 48/60, compacta 38/12) y, sin cara, empieza en su propio relleno; una línea callada empieza donde
las palabras o donde el cuerpo. El nombre va un punto bajo las palabras; la hora, dos (nunca bajo 11); el código, dos;
una celda de tabla crece con el texto. El mismo autor otra vez **dentro de cinco minutos** agrupa bajo el mensaje
anterior. Una clave de mensaje usa su copia local mientras va en camino, y una tarjeta (plan, aprobación, consulta)
**se sostiene sola**. También: las píldoras de reacción (`+1`/`-1` se guardan por nombre y se dibujan como pulgares),
los pines (uno por mensaje, el último arriba) y a dónde lleva su toque, los comandos `/`, el título de un hilo desde
sus primeras palabras, los anchos de las columnas de una tabla (lo medido manda sobre la estimación; tope que crece con
el texto), lo que una tabla oculta a los lados y qué marca leído una conversación (su hilo, o el canal). El endpoint
`botInsights` añade el campo `chatrows`; la sección «Chat rows» se muestra en los cuatro clientes.

## Ajustes del workspace de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_settings_board.rs` añade 21 helpers, 7 constantes, 1 struct y 1 enum adaptados de
`apps/mobile/src/features/settings/logic.ts` y `packages/client/src/lib/personal-view.ts` de **agentes-chat**
(Apache 2.0): la lista de ajustes del teléfono. Una lista de permisos decide qué secciones abre (`read` deja leer
miembros, IA, conectores, skills, Vault, apps y equipos), agrupadas como el web y sin grupos vacíos. En un espacio
personal la lista corta tiene About you, IA y uso, Conectores, Vault y Equipos, con Personas solo cuando hay más
miembros; Facturación vive en la página de IA y no se repite, y todo lo demás va a Avanzado. Cada fila trae su icono,
su pantalla y su nombre corto cuando el grupo ya dice el resto. También: los valores de la portada del espacio (5,
2, 40 %, «2 / 3»; sin API nunca un 0 %), las ideas que al contexto le faltan y cómo se empieza una en su párrafo, qué
hacer al dejar el campo del nombre (guardar, reponer o nada) y las claves de nombre y línea de una sección, con su
variante personal. El endpoint `botInsights` añade el campo `settingsboard`; la sección «Settings board» se muestra en
los cuatro clientes.

## Tablero de rutinas de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_routine_board.rs` añade 22 helpers, 4 constantes y 4 tipos adaptados de
`apps/mobile/src/features/routines/logic.ts` de **agentes-chat** (Apache 2.0): el tablero de rutinas del teléfono. Una
rutina que se disparó una vez está hecha (o viva mientras su ejecución trabaja); pausada es inactiva y no de una vez;
una de correo o conector cuyo buzón necesita reconexión lo dice. Bajo el «cuándo», la línea prefiere una ejecución en
marcha, luego la hora en que se disparó una de una vez, luego pausada, luego la semana de un evento (sus ejecuciones de
los últimos siete días) y, si es del reloj, cuán pronto viene (ya, minutos, horas y minutos, o el instante). También: el
título de la fila (el nombre, o su primera línea recortada con «…»), los minutos de un cron `*/N` (o `* * * * *`), los
conteos de la lista (las de una vez hechas aparte), el agrupado por agente de la A a la Z, los iconos de destino y de
disparo, el pie de las ejecuciones (en marcha, nunca, silenciosas de N, detenida por una persona, o la última), las
**calles del horizonte** (activas y de reloj), su rango de calendario desde esta hora, las ejecuciones futuras (o su
próxima sola), la posición 0–1 y sus marcas cada tres horas sin las de los bordes ni las cercanas a «ahora». El
endpoint `botInsights` añade el campo `routineboard`; la sección «Routine board» se muestra en los cuatro clientes.

## Estantería del Vault de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_vault_shelf.rs` añade 23 helpers, 4 constantes y 3 structs adaptados de
`apps/mobile/src/features/vault/logic.ts` de **agentes-chat** (Apache 2.0): el Vault del teléfono. Cada pestaña cuenta
sus ítems (equipo, personales, conexiones) y la persona empieza en la del equipo cuando tiene ítems o puede añadir uno.
La fila de un inicio de sesión es su sitio y usuario; la de una clave o un contacto, su descripción. La búsqueda
encuentra por título, host, usuario, nombre de clave, descripción y origen —**nunca por un valor**, que la app no
tiene— con acentos plegados. El acceso decide quién usa un ítem (todos, roles, personas, agentes; un ítem personal no
tiene audiencia), con sus topes y su comparación. El **nombre de una clave se escribe como variable** («stripe key» →
`STRIPE_KEY`, sin dígitos iniciales, 64 caracteres) y se rechazan los nombres reservados que deciden dónde inicia
sesión una herramienta. Un sitio se guarda como `https://host[:port]` (http y userinfo fuera), y el formulario sabe
qué impide guardar (sitio, valor, nombre de clave, contacto vacío, título), también al editar un ítem de un gestor de
contraseñas. Además: el título que toma un formulario en blanco y las cajas de un código de 4 a 12 dígitos. El endpoint
`botInsights` añade el campo `vaultshelf`; la sección «Vault shelf» se muestra en los cuatro clientes.

## Galería de conectores de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_connector_gallery.rs` añade 23 helpers, 3 constantes, 3 structs y 1 enum adaptados de
`apps/mobile/src/features/connectors/logic.ts` de **agentes-chat** (Apache 2.0): la galería de conectores del teléfono.
Las **sugerencias** son las herramientas del día a día, la primera lista aquí y aún no conectada destacada; el catálogo
se dibuja en **estanterías**, una por categoría en el orden del web. Una conexión viva se busca por el id del
conector, y lo que un admin puede hacer con ella depende de si es un servidor propio o GitHub por la app. Un servidor
de un proveedor **inicia sesión**; nuestros conectores piden inicio de sesión, una clave, o cualquiera de las dos. La
galería pone delante lo que abre, «Pronto» al final, y oculta lo que solo llega por Composio cuando el servidor no lo
tiene, salvo que ya esté conectado. También: búsqueda por nombre, id, descripción y el texto mostrado; la URL de una
autorización con su `state`, la respuesta del navegador (`code` o `error`, con la instalación de la app de GitHub) y
la instalación válida; las direcciones de las **marcas** (de un color, del fabricante o del propio servidor) y si el
servicio tiene marca; el color de marca fiable, la mezcla de colores y la tira de tonos; el **monograma** («Google
Drive» → «GD»), una dirección https; y lo que la página de un servicio dice antes de conectarlo (herramientas, cuántas
piden aprobación, cómo entra, su host). El endpoint `botInsights` añade el campo `connectorgallery`; la sección
«Connector gallery» se muestra en los cuatro clientes.

## Paginación del calendario de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_calendar_pager.rs` añade 19 helpers, 6 constantes y 1 struct adaptados de
`apps/mobile/src/features/calendar/logic.ts` de **agentes-chat** (Apache 2.0): el calendario del teléfono. Una semana
empieza en **domingo**; la tira guarda medio año atrás y un año adelante, y el paginador un año atrás y dos adelante. La
rejilla del mes tiene de cuatro a seis semanas y deja en blanco (None) las celdas fuera del mes, como el calendario del
sistema; la pantalla lee como un solo rango el mes mostrado, la semana del día elegido y un mes tras él. Una fecha
escrita `YYYY-MM-DD` vuelve a su día y **rueda al mes siguiente** si el día se pasa (31 de febrero → 3 de marzo), como
`Date`; lo que no es una fecha no. También: la aritmética de días y meses que cruza años (reutiliza `days_from_civil` y
`civil_from_days` de `bdots_calendar`, sin duplicarla), índice de día de la semana, día/mes normalizados, qué está
**terminado** (un recordatorio es un instante) y qué está **en curso** (un recordatorio nunca), filas de día completo,
si un evento **se repite** (frecuencia distinta de `once`) y quiénes son los demás de una lista. El endpoint
`botInsights` añade el campo `calendarpager`; la sección «Calendar pager» se muestra en los cuatro clientes.

## Presentaciones de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_slide_deck.rs` añade 18 helpers, 6 constantes y 6 structs adaptados de
`apps/mobile/src/features/live-files/slides/logic.ts` de **agentes-chat** (Apache 2.0): una diapositiva en el teléfono.
Se dibuja en las unidades del deck (1920×1080) escaladas a la pantalla: puntos por unidad, alto, y el mayor encuadre
que cabe centrado (presentar). El marco de un elemento sale de sus dos extremos si es una línea, y un dedo responde a
una caja de al menos 44 pt por lado para que una línea fina o un rótulo corto sigan siendo fáciles de tocar. Las
listas numeradas **reinician** al bajar de nivel y tras la lista; cada párrafo dibujado lleva su marcador («•», «▪»,
«3.»), su sangría colgante y su alineación; una corrida de texto, su peso, cursiva, subrayado/tachado y color. El
campo del teléfono guarda **un párrafo por línea** y un salto escrito viaja como separador de línea y vuelve. También:
qué cajas editan palabras, qué dice una caja vacía («title»/«text») y qué parte es, la clave de un layout
(`title-body` → `titleBody`), mover una diapositiva una plaza sin salirse, y **dónde empieza a presentarse**: la pedida,
o la siguiente visible si estaba oculta. El endpoint `botInsights` añade el campo `slidedeck`; la sección «Slide deck»
se muestra en los cuatro clientes.

## Tarjetas de archivo de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_file_view.rs` añade 23 helpers, 4 constantes y 3 structs adaptados de `apps/mobile/src/features/files/logic.ts`
de **agentes-chat** (Apache 2.0): los archivos de un mensaje. De un artefacto sale su tarjeta —nombre con extensión,
cómo se muestra (imagen, vídeo, audio, Markdown, texto, PDF, HTML, archivo vivo, hoja, deck, Word), la palabra bajo el
nombre y la etiqueta de la celda («MD», «PDF», «JPEG» a 4 letras)—: el tipo manda y un archivo guardado como bytes
planos va por su nombre; un documento vivo pesa lo que su Markdown. Un vídeo toma una caja 16:9 antes de cargar y una
imagen suelta sus proporciones (nunca más de 400 pt de alto); la celda pide una copia de 480 o 960; un nombre para
compartir pierde carpetas, caracteres que los sistemas rechazan y se corta conservando la extensión. También: el reloj
del vídeo («0:07», «1:02:09»), la portada a un quinto (máximo 2 s), la lista del visor (`a@2~i`) y de vuelta con basura
descartada, imagen o vídeo por detalles o nombre, un texto largo en trozos (líneas y caracteres, sin cortar un
carácter), una URL de descarga con o sin sesión según el origen (reutiliza `bdots_human_check::origin_of`), la primera
página de un PDF hasta 15 MB, el PDF local y su ruta decodificada (reutiliza `percent_decode`), y el paso de página.
El endpoint `botInsights` añade el campo `fileview`; la sección «File cards» se muestra en los cuatro clientes.

## Reintentos de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_retries.rs` añade 16 helpers, 6 constantes y 3 tipos adaptados de `lib/backoff.ts`, `lib/busy-retry.ts` y `lib/pace.ts`
de **agentes-chat** (Apache 2.0): cuánto esperar antes de reintentar. Las esperas de reconexión que comparten todos los
sockets largos al servidor: pasos exponenciales con jitter completo, para que los clientes que una caída dejó juntos se
repartan por todo el paso en vez de volver en ola; cuánto debe durar arriba una conexión para que su siguiente caída empiece
de cero; la espera tras pedirla un servidor como mínimo (nunca antes, y repartida por otro tanto); un motivo de cierre que
pide una espera, leído de vuelta y limitado; la negativa de un servidor sobrecargado (503 `server_busy`) y la respuesta
propia de un reinicio (un error de red, o un 502, 503 o 504 de un proxy sin código nuestro), y cuántos intentos permite cada
uno; la espera antes de que vuelva una lectura (el `Retry-After` del servidor, o si no el doble hasta medio minuto); y un
pacer por clave: correr ya, luego como mucho una vez por hueco, y las llamadas dentro del hueco son una corrida más al
terminar. El endpoint `botInsights` añade el campo `retries`; la sección «Reintentos» se muestra en los cuatro clientes.

## Referencias entre mensajes de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_message_refs.rs` añade 16 helpers, 1 constante y 7 tipos adaptados de `lib/reply.ts` y `lib/message-links.ts` con
`tokens/message-links.ts` de **agentes-chat** (Apache 2.0): cómo un mensaje apunta a otro. El enlace permanente de un mensaje
(`/org/<org>/c/<canal>?m=<id>`, o `/org/<org>/threads/<hilo>?m=<id>` para una respuesta) y el de un archivo
(`/org/<org>/drive?artifact=<id>`); ambos leídos de vuelta desde una ruta o desde una dirección completa en uno de los
orígenes de este servidor, la de otro servidor queda como texto; la etiqueta que dice la píldora de la tarjeta de un
mensaje; el extracto de una cita (una línea de palabras llanas, cortada hacia doscientos); `meta.replyTo` cuando está bien
formado (su autor, su medio para un GIF o sticker citado, su marca de borrado); el tipo de medio de un mensaje citado; el
`meta` optimista de un mensaje que se envía (su cita, un mensaje de voz citado por sus palabras escritas o nombrado cuando no
las tiene, sus artefactos); y las palabras que muestra una cita. Reutiliza `bdots_markdown::{is_uuid, plain_line}` y
`bdots_voice_notes::{listed_text, voice_of}`. El endpoint `botInsights` añade el campo `msrefs`; la sección «Refs. de
mensaje» se muestra en los cuatro clientes.

## Tablas de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_table_cells.rs` añade 17 helpers, 2 constantes y 2 tipos adaptados de `lib/table.ts` de **agentes-chat** (Apache 2.0):
cómo se dispone una tabla Markdown en una conversación. Cada columna según lo que llevan sus celdas, para que la tabla quepa
en el ancho que tiene antes de desplazarse: una columna que solo cuenta las filas queda estrecha; los números, las palabras
cortas y los enlaces quedan en una línea; solo una columna de texto más largo envuelve. Una celda como la lee su columna (sus
palabras sin marcas, y si es solo un enlace); un número como lo escribe la gente, con una unidad corta; una cuenta; el nombre
que muestra un enlace (su sitio, sin `https://`, `www.` ni la ruta); cuántas filas muestra una tabla antes de «Ver todo»; y
la tabla como la toma una hoja de cálculo del portapapeles (celdas por tabuladores, filas por saltos de línea). Reutiliza
`bdots_markdown::plain_inline` y `bdots_auth_return::authority_of`, `host_of`, `is_https` e `is_http`. El endpoint
`botInsights` añade el campo `tablecells`; la sección «Tabla» se muestra en los cuatro clientes.

## Guardas de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_guards.rs` añade 18 helpers, 5 constantes y 4 tipos adaptados de `lib/guards.ts` de **agentes-chat** (Apache 2.0):
entradas seguras, invitaciones y inicio de sesión. Solo redirecciones relativas al mismo sitio (sin redirección abierta a otro
host); solo direcciones http(s), los únicos enlaces que las apps abren de lo que escribieron agentes o personas; la forma de
la prueba del correo de una invitación y de un token de acceso anticipado (43 caracteres base64url); las cabeceras por las
que viaja un token de acceso anticipado, y el valor que un inicio de sesión con proveedor guarda en su estado; la página de
inicio de sesión que vuelve a un sitio, con la dirección que la página anterior ya conocía; a dónde lleva un inicio de
sesión (una invitación, conectar una IA, crear un agente, autorizar una app); un espacio creado y aún sin configurar; la
invitación que abre quien no tiene ningún espacio configurado en vez de crear uno; a dónde manda `/` a alguien con sesión; y
la pertenencia para una ruta de organización. Reutiliza `bdots_auth_return::percent_decode`, `is_https`, `is_http` y
`query_param`. El endpoint `botInsights` añade el campo `guards`; la sección «Guardas» se muestra en los cuatro clientes.

## Permisos de agente de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_scopes.rs` añade 19 helpers, 2 constantes y 9 tipos adaptados de `lib/scopes.ts` de **agentes-chat** (Apache 2.0):
los permisos de un agente en dos capas (ADR 0016), los scopes integrados más los de cada conector que el espacio conectó.
La clave de un permiso (su conexión y su scope); un id como se escribe su clave i18n (todo lo que no sea letra o dígito es un
guion bajo); las claves de las palabras de un scope, de una herramienta integrada y del nombre y la descripción de un
conector; la marca de un conector, sin lo que distingue a una variante; un scope como fila (su permiso, sus palabras y si es
sensible); los grupos que muestran las pantallas (integrados primero, luego uno por conexión activa, luego los servidores MCP
personalizados que un admin revisó); los dos scopes de un servidor personalizado y su nota; y el resumen de un perfil: lo
concedido por grupo y qué scopes concedidos piden aprobación. El endpoint `botInsights` añade el campo `scopegroups`; la
sección «Scopes» se muestra en los cuatro clientes.

## Longitud de mensajes de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_message_length.rs` añade 19 helpers, 4 constantes y 4 tipos adaptados de `lib/message-length.ts` de **agentes-chat**
(Apache 2.0): cuánto puede medir un mensaje y cómo se muestra uno largo. El mensaje más largo que toma el servidor
(caracteres, contados ya recortados) y si un texto lo pasa; la parte de su límite que ocupa un campo (empieza a mostrar
cuánto lleva cerca del final) y su proporción; un texto que vuelve a un campo que puede tener otro, los dos se quedan; un
mensaje pasado del límite como lo dicen sus palabras (la cuenta y el límite, con los separadores del idioma) y lo mismo
para un campo; un rechazo de un mensaje pasado del límite, con sus tamaños y la corrección; cuánto ocupa un mensaje largo
antes de recortarse (unas dos pantallas, su primera parte difuminada) y cuándo vuelve a verse entero; los mensajes que se
ven enteros en esta sesión por largos que sean; y los mensajes que una conversación enseña enteros, nunca tras «Ver más»: el
más nuevo y todos los que vienen después del último mío. Reutiliza `bdots_localfmt::format_int`. El endpoint `botInsights`
añade el campo `msglength`; la sección «Longitud de mensajes» se muestra en los cuatro clientes.

## Recientes de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_recents.rs` añade 19 helpers, 2 constantes y 7 tipos adaptados de `lib/recents.ts` y `lib/recent.ts` de
**agentes-chat** (Apache 2.0): dónde estuve hace poco. Dónde abre un sitio donde estuve (un hilo, una tarea, un archivo,
una sesión de código, un DM con un agente o una persona, o un canal), su nombre (su título, `#canal` o con quién es el DM),
qué tipo de sitio es y dónde vive, si escribí o leí allí, y quién muestra su cara; una visita a un sitio y cuándo fue;
«estabas en…», dicho una vez (el sitio más nuevo en cualquier dispositivo, salvo que la app se abriera en él o este
dispositivo ya contara esa visita), las visitas que un dispositivo contó y la lista guardada cuando una se contó; las
conversaciones que cargar al abrir la app (primero las no leídas, luego la actividad más reciente); dónde ordena un DM y
cuánto dura uno vacío; los DM de la barra lateral (actividad más reciente primero, sin las filas que mis listas dejan
fuera); y la lista de personas y agentes con la mano derecha arriba. El endpoint `botInsights` añade el campo `recents`; la
sección «Recientes» se muestra en los cuatro clientes.

## Tarjetas de opciones de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_choices.rs` añade 15 helpers, 2 constantes y 7 tipos adaptados de `lib/choices.ts` de **agentes-chat** (Apache 2.0):
las tarjetas de opciones (ADR 0124), iguales en la web y en el teléfono. Opciones con letras A, B, C…, luego «otra
respuesta» (una escrita, elegida como el índice después de la última opción), una pregunta a la vez con Atrás y Siguiente,
y la respuesta enviada cuando cada pregunta tiene su elección. La opción de una tecla de letra; el borrador de una tarjeta
(el paso, la elección de cada pregunta y lo escrito); una elección en la pregunta actual (pasa a la siguiente abierta, y
`send` lleva todas las elecciones cuando no queda ninguna); Atrás y Siguiente, el segundo solo tras una pregunta
respondida; lo elegido, o escrito en su lugar, pregunta a pregunta; la respuesta de la persona sin el @handle del agente; y
las preguntas y respuestas de la respuesta aparte mientras sus palabras aún las dicen. El endpoint `botInsights` añade el
campo `choicecards`; la sección «Tarjeta de opciones» se muestra en los cuatro clientes.

## Gráficas de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_charts.rs` añade 17 helpers, 5 constantes y 5 tipos adaptados de `lib/chart.ts` de **agentes-chat** (Apache 2.0):
las gráficas en los mensajes, el bloque `chart` de un agente. El pequeño JSON del bloque leído y comprobado (solo datos,
nunca código: si algo no cuadra, el bloque se ve como código); su tipo (`kpi` leído como número), su título, etiquetas y
series, con un valor por etiqueta; las reglas propias de una tarta o de un número; la orientación y el apilado de barras (una
parte negativa no cabe en una pila); los segmentos de una gráfica de barras por etiqueta, lado a lado o apilados sobre una
escala; lo que una gráfica de barras o líneas dice de una etiqueta; un número como lo escribe una gráfica (15 → «15%», 1200
→ «R$ 1.200», 6,7 → «6,7%», 120 con «ms» → «120 ms»); las partes de una tarta; y los mismos datos como tabla (las etiquetas,
una columna por serie y la parte para una tarta). Reutiliza `bdots_localfmt::format_int` y `bdots_localfmt::decimal_sign`. El
endpoint `botInsights` añade el campo `chartspec`; la sección «Gráfica» se muestra en los cuatro clientes.

## Consultas entre agentes de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_consultations.rs` añade 16 helpers, 2 constantes y 3 tipos adaptados de `lib/consultations.ts` y `ui/src/agent-talk.ts`
de **agentes-chat** (Apache 2.0): las preguntas que dos agentes se hacen antes de responder. La línea entre corchetes con la
que el servidor abre una mención retransmitida, y el mensaje de un agente como lo leen las personas (sin esa línea); el
asunto de una pregunta como una línea de fila (su primera frase de prosa, sin la línea ni Markdown, cortada al máximo, con
unos puntos suspensivos en el último sitio); qué es una consulta (el agente, su id, si se respondió, caducó o falló, la
pregunta y la respuesta); una respuesta que volvió vacía contada como «no pudo responder»; las consultas de la respuesta de
un agente, sin las entradas malas; la conversación de los dos agentes como la lee la gente, sin la línea de retransmisión; una
línea de una respuesta para la tarjeta plegada; y el tiempo de una fila de pareja, el reloj mientras está fuera y «tardó»
después. Reutiliza `bdots_markdown::plain_lines` y `bdots_markdown::plain_line`. El endpoint `botInsights` añade el campo
`consultations`; la sección «Consultas» se muestra en los cuatro clientes.

## Marcas de mensajes de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_message_marks.rs` añade 18 helpers, 2 constantes y 8 tipos adaptados de `lib/unread.ts`, `lib/seen.ts`,
`lib/pins.ts` y `lib/reactions.ts` de **agentes-chat** (Apache 2.0): las marcas sobre los canales, los DM y los mensajes.
Un canal que se ve sin leer (la pastilla, su nombre en tinta llena): algo nuevo que no he silenciado. El número del título
de la pestaña y del icono del teléfono: mensajes sin leer de DM (personas y agentes, pero no los agentes que mis listas
dejan fuera) más menciones mías en canales (también silenciados); un número como lo muestra una insignia («99+»), y un
título con el total delante que solo quita el prefijo que puso la vez anterior. Las marcas de la entrada Hilos: hilos que
sigo con algo sin leer y hilos que me esperan. «Visto» en un DM entre personas: mi último mensaje, cuando la otra persona
lo ha leído y nada suyo vino después; un evento de lectura plegado en las lecturas del DM, la más reciente gana. Los fijados
que muestra la barra de una conversación: en un hilo, su raíz y sus respuestas; en la línea principal, todos los del canal.
Y las reacciones de un mensaje con la mía puesta o quitada, como responderá el servidor, y lo que suman. El endpoint
`botInsights` añade el campo `msgmarks`; la sección «Marcas» se muestra en los cuatro clientes.

## Píldoras de enlace de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_link_pills.rs` añade 22 helpers, 2 constantes y 5 tipos adaptados de `lib/link-pills.ts` de **agentes-chat** (Apache
2.0): cómo se muestra una dirección suelta de un servicio conocido en un mensaje, su logo y unas palabras leídas de la
dirección. La dirección partida en autoridad y ruta, y las rutas que un navegador reescribe (quedan como enlace normal); el
host en minúsculas y sin `www.`; un segmento decodificado, un título guardado en una dirección como palabras, un commit
corto; qué servicio es un host y si una ruta encaja en sus formas (pull, issue, commit, release, blob y repositorio de
GitHub; merge requests, issues y commits de GitLab bajo cualquier grupo; el issue de Linear; el browse de Jira; los archivos
de Figma; las páginas de Notion; documentos, hojas, presentaciones, archivos y carpetas de Google; clientes, pagos,
facturas y suscripciones de Stripe; despliegues de Vercel); la píldora de una dirección, o ninguna cuando sigue siendo un
enlace normal; y lo que dice una píldora, cómo lo lee un lector de pantalla y dónde se dibuja su marca. El endpoint
`botInsights` añade el campo `linkpills`; la sección «Píldoras de enlace» se muestra en los cuatro clientes.

## Referencias a canales de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_channel_refs.rs` añade 15 helpers, 2 constantes y 5 tipos adaptados de `lib/channel-refs.ts` y
`tokens/channel-refs.ts` de **agentes-chat** (Apache 2.0): las referencias `#canal` en el chat. Un texto partido en torno a
sus referencias («veja #Eng.» queda «veja », «#Eng» (eng), «.»); las reglas de un nombre (una letra dentro, para que
`PR #123` y `#42` sigan siendo números; nunca tras una letra, `#`, `&` o `/`; hasta ochenta caracteres); si un nombre puede
enlazar; un nombre en minúsculas; lo que guarda `meta.channelRefs` (el canal de cada nombre cuando se escribió el mensaje);
qué canal significa un nombre (el guardado, o el que se llama así ahora sin distinguir mayúsculas; solo su id cuando la
lista del lector no lo tiene); el «#que» justo antes del cursor; el texto con «#nombre » en su lugar y dónde queda el
cursor; qué canales muestra el selector «#» (los que lo contienen, primero los que empiezan por él, luego los que son míos,
luego por nombre) y cómo puntúa cada uno; la referencia bajo un byte; y la línea de datos de la tarjeta de un canal. El
endpoint `botInsights` añade el campo `channelrefs`; la sección «Refs. de canal» se muestra en los cuatro clientes.

## Citas de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_quotes.rs` añade 16 helpers, 3 constantes y 6 tipos adaptados de `lib/quotes.ts` de **agentes-chat** (Apache 2.0):
«citar», un pasaje elegido en un mensaje o documento entra al borrador como líneas de cita Markdown en el cursor. El pasaje
como se cita (saltos normalizados, una línea en blanco como mucho entre las suyas, cortado al máximo); sus líneas Markdown
(«&gt; », una vacía como «&gt;»); el borrador con el pasaje en el cursor y el cursor en la línea de debajo (una línea en blanco
antes tras otras palabras); la línea en blanco que pone ese margen; dónde queda cada cita recordada en un borrador, y las
citas que las palabras aún guardan, en orden y hasta el máximo; la memoria de un borrador sobre de dónde vino cada pasaje,
solo sus últimas cien; olvidarla al enviar o descartar; y `meta.quotes` tal como lo toma el servidor (el pasaje y el id de
su fuente, sin un mensaje aún en camino). Reutiliza `bdots_markdown::is_uuid`. El endpoint `botInsights` añade el campo
`quotepassages`; la sección «Citas» se muestra en los cuatro clientes.

## Mensajes de voz de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_voice_notes.rs` añade 19 helpers, 5 constantes y 5 tipos adaptados de `lib/voice.ts` de **agentes-chat** (Apache 2.0):
los mensajes de voz que comparten la web y la app del teléfono (ADR 0100). La grabación de un mensaje (su clip, su
duración, su onda, cuándo caduca, si guarda sus palabras y el texto escrito al lado); sus dos mitades (lo escrito y lo
dicho, para la transcripción del reproductor); el texto que muestran una lista o una cita (de un mensaje de voz solo lo
escrito, nunca sus palabras); si su fecha pasó; su reloj («0:12»); las palabras que lo representan («mensaje de voz», con
su tiempo); su duración en el `meta` de un mensaje o de una vista previa, y si ese `meta` es de voz; la ruta y la URL desde
donde suena, con cada parte escapada; su onda (el volumen de tramos iguales, el más fuerte en 1); si el compositor muestra
el micrófono, y qué pregunta la primera pulsación cuando la voz aún no se vuelve texto; un desliz del dedo, la cuenta atrás
y una toma pasada de largo; y la siguiente velocidad del reproductor. Reutiliza `bdots_timeline::created_ms` y
`bdots_voice_gesture::voice_speed_of`. El endpoint `botInsights` añade el campo `voicenotes`; la sección «Notas de voz» se
muestra en los cuatro clientes.

## Hilos desde un rango de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_threads.rs` añade 19 helpers, 2 constantes y 8 tipos adaptados de `lib/threads.ts` de **agentes-chat** (Apache 2.0):
un hilo hecho desde un rango y lo que el canal muestra de sus hilos (ADR 0029). El rango del que nació un hilo (cuando
`meta.threadStart` lo dice); qué puede contener un rango (mensajes de primer nivel ya guardados); el rango que sugiere
«crear un hilo desde aquí» (hacia adelante, sin pausa mayor de quince minutos, hasta cincuenta); el lapso de un rango
(«10:02–10:31», con cada fecha si cruza días); el nombre de un hilo (su título, o su raíz en palabras llanas); la selección
de «ajustar el trecho» (inicio, fin y lo que queda fuera) con sus datos (índices, filas, cuántos, desde y hasta); un toque
en una fila (antes mueve el inicio, después el fin, dentro alterna la fila); un borde arrastrado (nunca cruza el otro); una
flecha sobre un borde; los tramos en que se colapsan las filas excluidas; la selección de la que parte el contexto de un
hilo; lo que el canal oculta por los hilos; un hilo cerrado solo; la pastilla que muestra; cuántos mensajes tiene; dónde se
abre; el mensaje en que se abre su conversación; y si aún queda trabajo en él. Reutiliza `bdots_timeline::created_ms`,
`bdots_timeline::date_of` y `bdots_markdown::plain_line`. El endpoint `botInsights` añade el campo `threadranges`; la
sección «Hilos» se muestra en los cuatro clientes.

## Línea de tiempo de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_timeline.rs` añade 20 helpers, 2 constantes y 7 tipos adaptados de `lib/timeline.ts` de **agentes-chat** (Apache 2.0):
la línea de tiempo de un canal. Cuándo publicó el servidor un mensaje (su id es un UUIDv7 del reloj) y cuánto antes de su
publicación puede quedar un `createdAt`; el mensaje publicado al último y si alguno llegó después de la última visita; una
lista con un mensaje añadido o reemplazado, y una lectura del servidor que conserva mis copias aún en camino; la línea de
tiempo del canal (mensajes de primer nivel más las respuestas de hilo cargadas, sin duplicados); la clave de una fila; si el
mismo autor escribiendo otra vez en cinco minutos se agrupa bajo la fila anterior; el día de un sello y la clave de su
separador; si un mensaje ya cita a otro; los mensajes que no se muestran (la llamada de una rutina, un informe contestado,
un aviso solo para su agente, una línea ya asentada); cuáles muestran siempre su cabecera; una respuesta mostrada lejos de
su raíz (con la raíz citada); lo que una raíz citada muestra cuando no tiene palabras; y las filas del canal (separadores
de día, mensajes agrupados, tarjetas de aprobación donde se pidieron y ejecuciones en vivo al final). Reutiliza
`bdots_calendar::days_from_civil`. El endpoint `botInsights` añade el campo `timeline`; la sección «Línea de tiempo» se
muestra en los cuatro clientes.

## Público de un agente de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_audience.rs` añade 21 helpers y 5 tipos adaptados de `lib/audience.ts` de **agentes-chat** (Apache 2.0): a quién
responde un agente. Su público (ausente = todos, en servidores antiguos) y su modo; si deja hablarle a una persona (su
dueño, o quien lleva el rol dueño, todos, una de sus personas o un rol suyo; una lista de personas que el directorio no
envió dice que sí, y los roles elegidos cuando los suyos no se conocen también); su público con una persona o un rol
dentro; si un rol le habla; si yo puedo hablarle y si su plan responde solo a su dueño; si un botón puede llevarme a su
DM (me responde o lo gestiono) y si puedo escribir allí (mis roles tienen `dm_agents`, es mi mano derecha, soy dueño o
administrador); dónde llamarlo en su lugar (el primer canal que compartimos); si una fila puede llevar a su DM, y si mis
listas lo muestran a él o a todos los agentes; qué DMs vacíos dejan fuera las listas; si un público deja entrar a más
gente; y si aplica «otros agentes pueden consultarlo». Reutiliza `bdots_agents_owner::owns_agent_as`,
`bdots_right_hand::is_right_hand` y `bdots_roles::Role`. El endpoint `botInsights` añade el campo `audience`; la sección
«Audiencia» se muestra en los cuatro clientes.

## Roles del espacio de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_roles.rs` añade 19 helpers, 4 constantes y 6 tipos adaptados de `lib/roles.ts` de **agentes-chat** (Apache 2.0): los
roles de un espacio en pantalla (ADR 0085). Cada clave con `administrator` repartido y lo que da cada clave de computadoras;
las computadoras de los agentes como una elección por rol (su nivel, lo que ya da «Todos», y la escalera); las claves del rol
con ese nivel puesto; las filas de un área (las cuatro claves de computadoras como una); el nivel de una fila (0 o 1, o el
paso de computadoras) y cómo fijarlo; una fila en un rol (su nivel, el de «Todos», el mayor y si viene de «Todos»); los roles
una vez guardado un cambio de «quién puede»; a quién se la quita o se la da (los dueños siempre pueden); las filas que un rol
añade; lo que un rol añade (permisos, canales, agentes o todo como Administrador); la elección de un diálogo de «quién
puede» y con quién empieza marcado; quién ve un canal (todos, algunos roles o solo quien está añadido) y si un rol lo ve;
a quién saca de canales borrar un rol; y el orden y los nombres de los cargos como los muestra la lista. El endpoint
`botInsights` añade el campo `rolesmatrix`; la sección «Roles» se muestra en los cuatro clientes.

## Onboarding del espacio de agentes-chat (23 adiciones + UI en 4 clientes)

`bdots_onboarding.rs` añade 13 helpers, 3 constantes y 7 tipos adaptados de `lib/onboarding.ts` de **agentes-chat** (Apache
2.0): el onboarding de un espacio nuevo. Los agentes prefabricados que se ofrecen, sus looks, roles y las palabras con las
que empiezan; los pasos guardados del onboarding y el paso que nombran; los pasos del onboarding web (el trabajo, su primer
agente, el plan donde el servidor tiene facturación, la IA y la foto), el paso que alcanzan sus datos y el que se muestra
(uno al que la persona volvió mientras siga respondido); «paso N de M»; el onboarding propio del teléfono (nombre, negocio,
equipo, plan); qué hace primero un agente; y dónde abre el espacio al terminar. El plan que un espacio espera reutiliza el
standing y el hold de `bdots_billing_plans`. El endpoint `botInsights` añade el campo `onboarding`; la sección «Onboarding»
se muestra en los cuatro clientes.

## La mano derecha del espacio de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_right_hand.rs` añade 18 helpers, 1 constante y 11 tipos adaptados de `lib/right-hand.ts` de **agentes-chat** (Apache
2.0): la mano derecha del espacio (ADR 0137). Si un agente lo es; su memoria como la agrupa su pestaña Memory («Solo tú»
primero, luego un grupo por canal donde aprendió); que los selectores de miembros de un canal nunca lo ofrecen, aunque una
mención lo alcanza en cualquier canal (nunca en un DM); con qué piensa el DM de la persona mientras no tiene IA propia (la
clave del espacio, su plan donde le sirve, o que no); «tu IA» como un estado (su plan propio o uno compartido, la clave del
espacio, el plan del espacio o nada); si es su primera visita a su DM; los agentes que muestra una escena (la mano derecha
segunda en la fila); si la historia de su nombre sigue en pie; si su tarjeta de primer arranque lidera con el plan; si su
saludo ofrece reconstruir el equipo; y las tarjetas bajo su saludo (conectar IA, cómo le hablan los agentes). También si un
equipo respondió a la persona, por qué no tiene computadora, qué dice su fila de computadora, qué audiencias nombra un
selector y qué solo hace ella. Las palabras reutilizan `bdots_routine_view::Words`. El endpoint `botInsights` añade el campo
`righthand`; la sección «Right hand» se muestra en los cuatro clientes.

## Trabajo largo de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_long_work.rs` añade 17 helpers y 11 tipos adaptados de `lib/long-work.ts` de **agentes-chat** (Apache 2.0): el
trabajo largo (ADR 0121) tal como lo dibuja cada app. Los minutos como los dice la gente (una clave con la cuenta); la línea
bajo el ancla de un trabajo (su tono, la clave y los valores de sus palabras, si aún se actualiza, la pregunta que espera
como texto plano, su tarea, pararlo, su mensaje final y dónde están sus actualizaciones); cuándo dice más; la línea de un
trabajo entregado bajo la respuesta que lo entregó (su estado y hechos); las líneas de entrega de una respuesta (dos o más
que fallaron por una misma razón son una sola); los finales publicados en casa de entregas fallidas que su línea ya dice;
si espera a una persona o terminó; si un final se puede continuar; cuánto lleva su plan; la línea de estado del agente
sobre trabajo de fondo; la espera del `talker_status` heredado; la actualización propia del servidor para un trabajo
silencioso; la insignia de bloqueo de una tarjeta; y la clave del final publicado para un trabajo fallido o parado. Las
palabras reutilizan `bdots_routine_view::Words`; una pregunta se lee como texto plano con `bdots_markdown::plain_lines`.
Las duraciones viajan como minutos para que el cliente las diga. Los tiempos son epoch en milisegundos. El endpoint
`botInsights` añade el campo `longwork`; la sección «Long work» se muestra en los cuatro clientes.

## Quién piensa y hechos del agente de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_agent_brain.rs` añade 15 helpers, 1 constante y 11 tipos adaptados de `lib/agent-setup.ts` y `lib/agent-facts.ts`
de **agentes-chat** (Apache 2.0): el «quién piensa» y la autonomía de un agente, y un agente privado de un compañero visto
por sus hechos. El setup que dicen su «quién piensa» guardado y su autonomía para un cerebro de computadora; si un cambio
toma la IA o solo su autonomía; quién lo toma todo primero, luego solo la autonomía, luego quien ya lo tiene, luego quien
no puede; los agentes que elige «Todos»; cómo fue un «usar» (pensó con ello, solo autonomía, sin cambio); la clave de una
autonomía y las palabras de su cambio; la línea bajo un agente (con qué piensa ahora, qué conserva, que ya piensa así, o
por qué no puede, y luego la autonomía); y el setup con el que empieza un agente nuevo (el modelo de la API mientras es
usable, con su clave donde la persona la ve, o un plan en la computadora propia con sitio para un agente más). Sus hechos:
si el agente privado de un compañero muestra solo sus hechos; el uso del mes como hechos (con qué piensa, corridas,
tokens, presupuesto como porcentaje, última actividad); la clave del título de la tarjeta de uso; quién lo hizo y cuándo;
y las palabras del bloqueo. Las palabras reutilizan `bdots_routine_view::Words`; «automático» reutiliza
`bdots_providers::is_auto` y los números `bdots_localfmt`. Los tiempos son epoch en milisegundos. El endpoint `botInsights`
añade el campo `agentbrain`; la sección «Agent brain» se muestra en los cuatro clientes.

## Cola de la computadora compartida de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_computer_queue.rs` añade 20 helpers y 9 tipos adaptados de `lib/computer-queue.ts` de **agentes-chat** (Apache
2.0): la línea de una computadora compartida. Minutos enteros hasta una estimación (nunca «0 min»); un número en la forma
ordinal del idioma; la cola tal como la dibuja su diálogo (filas trabajando y esperando, las del lector marcadas, si la línea
está llena y cuándo debería empezar el último); qué llena la computadora; las claves del botón y del estado; cuándo debería
haber empezado toda la línea; para qué es un turno (el lector, una persona, un agente, una rutina, trabajo largo) y dónde
responde (un canal, un hilo, un DM, una charla entre agentes, una conversación privada); qué dice una fila trabajando (le
queda, atrasada), una esperando (empieza en, tras alguien) y la línea del turno (en cola, tras el de delante); el sitio de
un agente para un mensaje; las esperas que muestra una conversación desde sus recibos; cuánto lleva una computadora fuera; y
la tira de fan-out: el estado y sitio de cada agente llamado, si un mensaje la muestra y su chip (un ordinal). Las palabras
reutilizan `bdots_routine_view::Words` y `bdots_localfmt::ordinal_form`. Los tiempos son epoch en milisegundos. El endpoint
`botInsights` añade el campo `computerqueue`; la sección «Computer queue» se muestra en los cuatro clientes.

## Borrado de espacios y cuentas de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_deletion.rs` añade 20 helpers, 3 constantes y 4 tipos adaptados de `lib/deletion.ts` de **agentes-chat** (Apache
2.0): borrar un espacio o una cuenta. Los días que un espacio borrado sigue en solo lectura y restaurable, y cuándo se va
del todo; si esta persona puede restaurarlo; la línea sobre un espacio que se está borrando y quién lo borró; las secciones
de ajustes que siguen abiertas mientras se borra (y cuáles se congelan); un espacio que abre (ni suspendido ni aún
configurándose) y si la pantalla de suspensión debe ofrecer borrar la cuenta; los otros espacios a los que ir y los que
podría borrar en vez de su cuenta; lo que una lista dice junto al nombre de un espacio (cerrado, borrándose con su fecha,
suspendido, o cuál de dos con el mismo nombre es); el nombre con esa nota; la línea de la pantalla de espera; qué prueba que
es la persona (código, contraseña, una añadida antes o un inicio de sesión fresco en este Mac) y qué manda; dónde se
desconecta una clave, una conexión, un buzón o una base de datos; las salidas de un espacio que conserva la cuenta; el
estado de un espacio; y qué se cierra con la cuenta en palabras. Las palabras son claves de traducción y las fechas son
epoch en milisegundos para que el cliente las formatee; un nombre tecleado se lee como lo lee la app (caso, espacios y
ancho aparte; sin la normalización Unicode del navegador). El endpoint `botInsights` añade el campo `deletion`; la sección
«Deletion» se muestra en los cuatro clientes.

## Vista de rutinas de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_routine_view.rs` añade 20 helpers, 2 constantes y 8 tipos adaptados de `lib/routine-view.ts` de **agentes-chat**
(Apache 2.0): cómo se dibuja una rutina. Una corrida que sigue en marcha y una que vale la pena parar; las palabras de
Parar, y si se ofrece «continuar ahora» (nunca en el límite del plan); el píxel de una corrida (contó, nada nuevo, falló o
no corrió) y las corridas terminadas como píxeles; el resultado de una corrida en palabras (una que espera dice qué espera;
una en fila, tras qué rutina; una parada, por quién; el fallo de un proveedor o cualquier código, por sus propias palabras;
lo demás por su estado); qué dice una rutina trabajando en su línea; por qué llegó su notificación; la conversación a la que
reporta; el arreglo de un toque para una pausa; cuándo releer la lista por una pausa de uso; por qué «continuar ahora» está
gris; la salud de la semana; su uso; cuántas veces corre una regla al día; el aviso de una rutina muy frecuente en una
computadora ajena; el servicio cuyo webhook trae un evento; y un cron simple como la regla que guardaría el servidor. Las
palabras son claves con sus valores y una clave de reserva. Reutiliza `bdots_machine_outages::ComputerBrain` para los
cerebros. Los tiempos son epoch en milisegundos. El endpoint `botInsights` añade el campo `routineview`; la sección
«Routine view» se muestra en los cuatro clientes.

## Computadoras desconectadas de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_machine_outages.rs` añade 18 helpers, 2 constantes y 10 tipos adaptados de `lib/machine-outages.ts` y `lib/outages.ts`
de **agentes-chat** (Apache 2.0): esperar a una computadora que se desconectó. Los cerebros que corre una computadora por
nombre de producto; la nota de un mensaje cuando el cerebro de un agente no puede responder (su cerebro, código,
computadora, agente y reinicio) y si es por la computadora caída y no por una pausa o una herramienta apagada; cuántas
tareas esperan un agente (y las de toda una computadora); qué cuenta la línea de espera de un agente (rutinas,
conversaciones o tareas); los nombres como partes de una lista; el aviso de una caída; la computadora de cada agente; las
caídas que merecen aviso (las más nuevas primero); los cerebros que necesitan los agentes elegidos; a dónde podrían ir (los
destinos usables primero, uno deshabilitado guardando su razón y el cerebro que le falta); el destino elegido al principio y
el que se conserva mientras sirve; qué dice «mover» (movidos, saltados, reanudados, aún esperando, su tono); si la nota
espera a que su computadora vuelva (no a que haya sitio ni a que se reinicie un plan); dónde está la tarjeta de espera
(esperando, movida o de vuelta); y qué avisos de cerebro reemplaza un mensaje más nuevo o la propia respuesta del agente.
Los textos que necesitan idioma quedan como claves o hechos; los nombres de cerebros son los de los productos. Los tiempos
son epoch en milisegundos. El endpoint `botInsights` añade el campo `machineoutages`; la sección «Machine outages» se
muestra en los cuatro clientes.

## Revisión de aprobaciones de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_approval_review.rs` añade 18 helpers, 2 constantes y 10 tipos adaptados de `lib/approval-kind.ts` y
`lib/approval-review.ts` de **agentes-chat** (Apache 2.0): qué haría una aprobación, y una petición tal como la lee su
revisión. Su verbo (el botón principal: fusionar, desplegar, revertir, publicar, borrar, enviar, borrador u otro) desde la
herramienta y el alcance que pidió el agente (los alcances de un buzón dicen exactamente qué hace una herramienta de
correo); cuánto riesgo tiene (desplegar, revertir, borrar o enviar piden una pausa); por qué se guarda una regla «aprobar
siempre lecturas»; si se ofrece «aprobar siempre»; dónde está una acción preparada por adelantado (preguntando, agendada,
ejecutada, vencida, sin aprobar, cancelada) y cuándo terminó una petición; qué toca (producción desde la acción o un valor
que nombra el entorno, nunca desde palabras en un texto que escribe); la clave y los valores del título de una aprobación de
correo; el texto que publicará (el más largo de sus valores de texto); dónde aterriza y dónde actúa (un repositorio y su
número, un canal, una ruta); los pasos de la corrida partidos en la petición; lo que una tarjeta dice bajo su título (el
lugar de un conector, una vez, nunca los valores con los que corre); el texto que escribirá, por tipo; y su único aviso.
Reutiliza `bdots_approval_words` (solo lecturas y la carta de un conector) y `bdots_tool_labels::tool_key`. Los textos se
unen con « · »; los tiempos son epoch en milisegundos. El endpoint `botInsights` añade el campo `approvalreview`; la
sección «Approval review» se muestra en los cuatro clientes.

## Dueños y cambios masivos de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_agents_owner.rs` añade 20 helpers, 1 constante y 9 tipos adaptados de `lib/agent-owner.ts` y `lib/agents-bulk.ts` de
**agentes-chat** (Apache 2.0): quién responde por un agente, y muchos agentes cambiados a la vez. Quién responde: una
persona, un rol (quien lo tenga en ese momento) o nadie (los admins), desde sus dos ids con el rol primero y un id vacío
como ninguno; si tiene a alguien a cargo; si una persona responde por él como dueño o por tener su rol; si esta persona
responde (primero la palabra del servidor); el valor del selector (el id de una persona, `role:<id>`, o el «nadie» del
selector); lo que manda un guardado (un rol limpia la persona, una persona o nadie el rol); el rol que nombra un valor; los
roles del espacio a los que un agente puede responder (custom, sin `administrator`, pues sin dueño los admins ya deciden); y
el nombre del dueño. Muchos a la vez: los elegidos partidos por quién puede cambiarlos; qué devuelve a cada uno a quien
respondía, a su sector en su sitio (los sitios más bajos primero) o a su IA; los que vuelven a la misma IA en una llamada
cada uno; el parche de dueño que toma el PATCH de un agente; cómo fue el Deshacer de las IAs (su IA entera de vuelta, si no
`partial` donde algo más volvió, si no `failed`); qué hizo un dueño nuevo, con la clave de su frase, sus ids y el dueño; los
toasts de un Deshacer (todos, algunos, los que no volvieron y los que volvieron salvo su IA); y el Deshacer tras un dueño
nuevo (cada agente a su dueño, luego a la IA que el cambio movió). Reutiliza los grupos y `group_of` de `bdots_team_board`.
El endpoint `botInsights` añade el campo `agentowners`; la sección «Agent owners» se muestra en los cuatro clientes.

## Trabajo del agente de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_agent_work.rs` añade 17 helpers, 3 constantes y 9 tipos adaptados de `lib/agent-work.ts` de **agentes-chat** (Apache
2.0): el trabajo de un agente en las listas, la tarjeta de perfil y el chip de un hilo, igual en cada app. Un solo modelo de
estado (azul trabajando, ámbar cuando espera por ti, callado en lo demás), unas palabras y un reloj. Da el tono de un
estado; el trabajo tal como lo conoce la app ahora (el de la lista o, antes de su próxima lectura, una corrida que esta app
oye trabajando); qué espera de ti un hand-off; cuánto lleva un estado (nada en su primer minuto) con el signo decimal del
idioma; la línea de una lista (clave de estado, forma corta, dónde trabaja, el tiempo y el tono) y esa línea como un solo
texto; la segunda parte de la tarjeta de perfil; el género gramatical de un nombre; el estado, las palabras y el tono del
chip de un hilo; y un retorno: cuándo llega (`at`, `today`, `tomorrow`), su reloj corto, los retornos que guarda la barra de
una conversación, las caras con las que abre y la clave de su frase. Las palabras son claves de traducción, con el nombre,
canal y día al lado. Reutiliza `bdots_localfmt` para el signo decimal, los días de calendario y los sellos ISO; `formatLineTime`
viene de `lib/format.ts` y `isFeminineName` de `@agenteschat/i18n`. Los tiempos son epoch en milisegundos. El endpoint
`botInsights` añade el campo `agentwork`; la sección «Agent work» se muestra en los cuatro clientes.

## Apps que se conectan de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_app_clients.rs` añade 25 helpers y 4 constantes adaptados de `lib/app-clients.ts` de **agentes-chat** (Apache
2.0): todo lo que hace falta para conectar una app de IA a este servidor. El nombre con el que la app lista el servidor y
el marcador del token que lleva una config; las tarjetas (las más usadas del mundo primero dentro de cada grupo, «otra
app» sola al final) y sus grupos; y los comandos, archivos y enlaces de cada proveedor tal como los escriben sus docs: el
comando de Claude Code a alcance de usuario, el enlace de instalación de Cursor (su config como JSON en base64), el de VS
Code (el servidor como JSON codificado en URL), los comandos y el TOML de Codex, el comando y la config `httpUrl` de
Gemini CLI, y las configs JSON de Devin, JetBrains, los IDEs de Copilot (con token), Visual Studio, Zed, Warp (con token),
OpenCode y Continue (con token); el enlace y el YAML de Goose; los comandos de Cline y Copilot CLI; qué decirle a Grok Bot
en su chat, el YAML de Hermes y los comandos de OpenClaw con la Gateway parada. Los JSON salen con las claves en su orden
(el host compila `serde_json` con `preserve_order`). El endpoint `botInsights` añade el campo `appclients`; la sección «App
clients» se muestra en los cuatro clientes.

## Niveles de acceso de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_access_levels.rs` añade 15 helpers, 4 constantes y 10 tipos adaptados de `lib/access-levels.ts` de
**agentes-chat** (Apache 2.0): un solo modelo de acceso para todo lo que un agente puede usar. Por conector (y por área
integrada como Drive o Incidencias), un nivel: sin acceso, leer o leer y escribir. Los niveles se leen y escriben sobre las
concesiones existentes (ningún nivel se guarda aparte): el leer de un conector son sus alcances de lectura (así vienen las
herramientas de lectura añadidas después) y su escribir la conexión entera; el leer de un área son sus alcances `:read`
(incluido `sandbox:files`, «solo archivos») y su escribir todos los del área. Las herramientas sensibles (fusionar,
desplegar) siguen pidiendo a una persona en cualquier nivel. Las concesiones que no cuadran con un nivel salen como
`custom`. Da también los recursos del árbol (conectores primero, luego las áreas en el orden de la UI, con `memory:*` en
contexto y `artifacts:*` en Drive), qué da cada nivel y qué sigue preguntando, el nivel de un recurso desde el estado de sus
herramientas, el que tienen todos, el siguiente de una celda, y las concesiones del agente como cuerpo de PUT (leído del
árbol, con las filas que el árbol no muestra) y con algunos recursos fijados a un nivel sin tocar el resto. El endpoint
`botInsights` añade el campo `accesslevels`; la sección «Access levels» se muestra en los cuatro clientes.

## Vitales del cliente de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_client_vitals.rs` añade 19 helpers, 7 constantes y 4 tipos adaptados de `lib/vitals.ts` de **agentes-chat** (Apache
2.0): lo rápido que corre una app donde la usa la gente. El arranque que reporta: el arranque en frío a su primera pantalla
y a sus primeras filas; el retraso del hilo de JavaScript, guardado entre dos reportes y recortado a los más nuevos, con un
turno lo bastante tarde como para ser el equipo dormido y no contar; la memoria (heap); las lecturas que cuenta un regreso a
la app; y las reconexiones del socket. Un arranque fase por fase (el paquete, el primer fotograma del splash, la sesión lista,
el splash fuera, las primeras filas, la copia guardada del inicio, las peticiones de los primeros cinco segundos, y si nadie
esperó por él), enviado una vez con el primer reporte. Las marcas de presencia (`front`, `between`, `away`) y las ventanas
de espera gobiernan cuándo salen los reportes. Los tiempos son milisegundos de un reloj estable. El endpoint `botInsights`
añade el campo `clientvitals`; la sección «Client vitals» se muestra en los cuatro clientes.

## El equipo del agente de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_computer_entry.rs` añade 13 helpers, 2 constantes y 6 tipos adaptados de `lib/agent-computer.ts` de
**agentes-chat** (Apache 2.0): el equipo de un agente como una entrada y un diálogo. Su línea de estado, gana la primera
coincidencia: una retención; el equipo propio del espacio en camino (el agente aún no tiene uno); el problema propio del
equipo (apartado por lo que le hacemos —una mudanza, un reinicio—, o sin responder: dormido en espera no es problema); un
equipo en pausa; una petición de navegador que espera a esta persona o a otra, o una pantalla que esta persona u otra
conduce; el agente trabajando; y por qué no puede mostrarse nada (un programa demasiado viejo, pantallas apagadas o por
instalar, el navegador apagado, el equipo del Cloud uniéndose, o nada lo dice). El botón único de la entrada («Ayuda» en una
petición para esta persona, un selector para un agente sin equipo); su retrato (el equipo del espacio dibujado como
servidor, uno conectado por su sistema; atenuado mientras se prepara, oscuro cuando no responde, en pausa mientras está
retenido o pausado); y la etapa del diálogo (la pausa sola, el progreso, la página del navegador del agente, su pantalla, o
la portada con por qué no se muestra nada). Reutiliza las fases de preparación. Los tiempos son epoch en milisegundos. El
endpoint `botInsights` añade el campo `computerentry`; la sección «Agent computer» se muestra en los cuatro clientes.

## Habilidades desde un enlace de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_skill_links.rs` añade 14 helpers, 2 constantes y 11 tipos adaptados de `lib/skills.ts` de **agentes-chat** (Apache
2.0): habilidades traídas desde un enlace. Qué habilidades elegidas siguen elegidas (dos de un mismo nombre no pueden
instalarse juntas: elegir una suelta la otra, y «Todas» toma la primera); cuántas puede instalar a la vez un enlace; y el
enlace de un repositorio en GitHub. Un enlace que ninguno de los GitHub del espacio lee: cuál de sus conexiones está a mano
(`none`, `refused` cuando GitHub ya no acepta su token, `ok` cuando funciona y no ve el repositorio), si la app de GitHub
está instalada, y si ofrecer conectar. Los repositorios que alcanza una consulta, por cuenta. Qué dice «Actualizar desde el
enlace»; por qué una actualización diaria rechazada por los derechos de quien la creó puede volver a encenderse; la
actualización que espera a una persona (no la ya descartada) y la palabra de la lista para ella; las formas de leer una
actualización en espera en la página de la habilidad (lo que cambiaron los agentes desde que su enlace la escribió, lo que
cambió su enlace desde entonces, y la habilidad ahora contra la versión de su enlace); los cambios de los agentes desde esa
escritura; y las habilidades que una persona puede encender para un agente (las del equipo y las suyas). Reutiliza
`bdots_error_facts` para el fallo de un repositorio oculto. El endpoint `botInsights` añade el campo `skilllinks`; la
sección «Skill links» se muestra en los cuatro clientes.

## Auditoría de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_audit_rows.rs` añade 13 helpers, 6 constantes y 6 tipos adaptados de `lib/audit.ts` de **agentes-chat** (Apache 2.0):
una fila de auditoría leída como la dibujan las apps. Las acciones que las apps conocen por nombre (una llamada a
herramienta; quien corre el servidor leyendo contenido, respondiendo a soporte y revelando una revisión), los atajos sobre
la lista («todo», «problemas», «esperando», «personas») y qué pide cada uno al servidor (el id de un agente pide lo que hizo
y lo que las personas aplicaron desde sus tarjetas). Un texto que solo se guarda cuando dice algo. Lo que dijo la
herramienta cuando una llamada no pasó. De qué trata la fila (su título, si no su nombre, etiqueta, asunto o correo); dónde
pasó («#geral», una conversación privada); la rutina detrás; y quién está detrás (una persona por nombre, una rutina, o
nadie mirando). Cómo terminó, como lo dibuja cada app (el resultado de una llamada, una llamada en espera diciendo qué fue
de su aprobación o del secreto que pidió; la decisión de una aprobación) con su marca y la clave de sus palabras. El
encabezado que recibe una razón en el panel. Los detalles de un cambio que merece mostrar (nunca un id, nunca los campos
propios de la llamada; nada de una revelación). Un valor guardado como texto, uno anidado como JSON. El endpoint
`botInsights` añade el campo `auditrows`; la sección «Audit rows» se muestra en los cuatro clientes.

## Listas y límites de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_lists_limits.rs` añade 15 helpers, 5 constantes y 2 tipos adaptados de `lib/context-limits.ts`, `lib/field-limits.ts`,
`lib/owner-split.ts` y `lib/busy-retry.ts` de **agentes-chat** (Apache 2.0): las pequeñas reglas que comparten listas y
campos. Cuánto contexto lee un agente: los tres límites («200K», «400K», «1M», como los escriben las apps), los límites que
merece ofrecer bajo la ventana de un modelo (uno igual o mayor lee lo mismo que ninguno), la ventana que lee un run (la del
modelo, o el límite del agente si es menor), «Automático» resumiendo a 200K en Claude Code y Codex, y el `[1m]` de un plan
en el id de un modelo diciendo una ventana de un millón. Cuánto acepta el servidor en sus campos largos, en caracteres. Una
lista partida como el Vault parte las suyas: las del equipo, las propias y las de otras personas; si una lista muestra
«Equipo | Personal»; y la pestaña con la que abre. Una lectura que el servidor rechazó por ocupado, reintentada hasta seis
veces; una que no respondió (reinicio, 502/503/504 del proxy) hasta ocho; cualquier otra como diga quien llama. La espera:
el `Retry-After` del servidor cuando lo dio, si no duplicando hasta 30 s. Reutiliza `bdots_error_facts` para distinguir la
respuesta del proxy. El endpoint `botInsights` añade el campo `listslimits`; la sección «Lists and limits» se muestra en los
cuatro clientes.

## Computadores conectados de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_machine_setup.rs` añade 15 helpers, 7 constantes y 7 tipos adaptados de `lib/machines.ts` de **agentes-chat** (Apache
2.0): los computadores conectados. El código de dispositivo que muestra un computador para emparejarse (su alfabeto no
tiene caracteres confundibles, y puede mostrarse en mitades para comparar); dónde está, en las palabras del servidor; los
comandos que copia el sitio (emparejar uno instalado desde la terminal, instalar uno en un servidor, permitir una carpeta a
mano). Lo que un computador permite (su navegador y uso del escritorio solo en macOS y Windows) y la herramienta que corre
cada cerebro de plan. El nombre propio de una carpeta; las carpetas que un agente puede usar; el disco de un computador tal
como lo muestra almacenamiento (su tamaño y lo libre, qué lo ocupa en el orden de la barra con los colores de datos,
«otros» el resto, lleno desde el 85 %); si está pausado ahora y hasta cuándo dura una opción de pausa. Los tiempos y los
gigabytes llegan ya leídos. El endpoint `botInsights` añade el campo `machinesetup`; la sección «Computer setup» se muestra
en los cuatro clientes.

## Fallos y qué hacer de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_error_facts.rs` añade 17 helpers, 8 constantes y 1 tipo adaptados de `lib/errors.ts` de **agentes-chat** (Apache
2.0): un fallo leído por lo que las apps pueden hacer con él. Un fallo tal como lo guardan las apps (su estado y código, sus
palabras y valores, o ninguno sin red). Las respuestas del proxy mientras el servidor reinicia, está caído o va lento
(502/503/504 de Caddy; 520 a 527 y 530 de Cloudflare), cuyos errores propios llevan código suyo. La categoría que nombra una
retención automática de revisión, cuando las apps la conocen. Las negativas de «Continuar» que dicen por qué. Dónde se
muestra la negativa de un cambio de correo. Qué guardar de un envío fallido, cuándo reenviar el mismo texto no puede
funcionar y cuándo el mensaje espera la conexión en vez de fallar. Una grabación que merece reenviarse sola. Ninguna
respuesta, una sesión terminada, algo que ya no está. Una respuesta cuyo agente lee imágenes como texto solo por su
conexión. Lo único que arregla un run fallido (otra clave, modelo o cuenta) para quien puede, y su pantalla. El texto
guardado de un run fallido, cuando puede valer como su razón y no es un código pelado. El endpoint `botInsights` añade el
campo `errorfacts`; la sección «Error facts» se muestra en los cuatro clientes.

## Detalles de una aprobación de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_approval_words.rs` añade 13 helpers, 4 constantes y 5 tipos adaptados de `lib/approval-words.ts` de
**agentes-chat** (Apache 2.0): los detalles propios de una aprobación. Si solo mira (un ámbito de lectura, o una palabra de
su nombre es verbo de lectura); la llamada de un conector que envía o responde a un mensaje, leída como el mensaje que es
(asunto, texto, destinatarios, respuesta) y a quién va; sus valores en palabras, etiqueta y valor, un nivel dentro de los
objetos, sin ids que una persona no puede leer y, en una tarjeta, sin el asunto, los destinatarios ni el texto de un
mensaje. Una acción propia de una rutina que deja a sus comandos usar una clave del Vault, y sus acciones propias partidas
en apps conectadas y claves. Quién responde por una solicitud; a quién espera, y a quién esperan las de una tarjeta
compartida; las claves que dejan decidir una (activar acceso para siempre necesita también las de la página del agente); si
quien la pidió también la decide; y cómo terminó una ya decidida, como clave de sus palabras («Aprobado por ti», «Rechazado
por Ana, cubriendo a Theo», «Expiró»). Reutiliza `bdots_tool_labels` y `bdots_markdown`. El endpoint `botInsights` añade el
campo `approvalwords`; la sección «Approval details» se muestra en los cuatro clientes.

## Límites y pausas de uso de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_usage_limits.rs` añade 14 helpers, 3 constantes y 5 tipos adaptados de `lib/usage-pause.ts` y `lib/limits.ts` de
**agentes-chat** (Apache 2.0): el trabajo largo pausado cerca del límite de un plan o del presupuesto, y los límites
propios del espacio. La tarjeta pausada leída de `meta.actionCard` (`usage_paused`), con su run, la persona detrás del
trabajo, el origen (un plan o el presupuesto), el porcentaje, la ventana, el plan y cuándo se renueva. Quién puede pulsar
Continuar ahora (la persona detrás del trabajo, el dueño del agente o un admin). La nota de un agente que espera a su plan o
presupuesto, con el run que retiene y los turnos detrás; la salida de una espera (un límite más alto para un presupuesto
gastado, un admin; otro modelo para el límite propio de un modelo, su dueño o un admin; el de un plan solo lo termina el
tiempo). Un «catch-up» omitido con su motivo, quién lo atendió, si aún puede responderse igual (una semana) y quién puede
(quien preguntó, el dueño, admins). Una nota esperando el límite de todo un plan, que el servidor relee cada pocos minutos.
Y límites sin plan, precio ni moneda: las personas y el límite cuando ya no cabe nadie más, y los archivos contra el
límite de almacenamiento («cerca» desde el 80 %, «lleno» en el límite, nada en su propio bucket). Una negativa por límite,
como clave de sus palabras. Los tiempos llegan en milisegundos. El endpoint `botInsights` añade el campo `usagelimits`; la
sección «Usage limits» se muestra en los cuatro clientes.

## Compositor de agentes-chat (23 adiciones + UI en 4 clientes)

`bdots_chat_composer.rs` añade 12 helpers, 5 constantes y 6 tipos adaptados de `lib/channel-refs.ts`,
`lib/composer-drafts.ts` y `lib/agent-talk.ts` de **agentes-chat** (Apache 2.0): lo que guarda el texto de un mensaje y lo
que el compositor conserva. Referencias `#canal`: dónde están en un texto (palabras o una referencia con el nombre en
minúsculas), qué canal significa cada una (el guardado con el mensaje, para que un canal renombrado siga enlazando; si no,
el que se llama así ahora, sin distinguir mayúsculas), las reglas del selector (nombres que contienen lo escrito, primero
los que empiezan por ello, luego los míos, luego por nombre; un nombre solo de dígitos nunca enlazaría), el `#lo` justo
antes del cursor, y el texto con `#nombre ` en su lugar. Borradores: un libro por persona y conversación (el de un hilo, si
no el de su canal); un texto en blanco quita su entrada, las viejas caducan y se guardan los cien más recientes. Un mensaje
largo de un agente a otro: si habla con otro agente (le responde u abre mencionando a uno) y su primer párrafo con cuántas
líneas más tiene el mensaje entero, plegándose antes en un teléfono. Reutiliza `bdots_markdown` para la primera línea en
palabras. El endpoint `botInsights` añade el campo `chatcomposer`; la sección «Composer» se muestra en los cuatro clientes.

## Línea de chat y alcance de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_chat_reach.rs` añade 17 helpers, 3 constantes y 4 tipos adaptados de `lib/chat.ts` y `lib/reach.ts` de
**agentes-chat** (Apache 2.0): las pequeñas decisiones de la línea de tiempo del chat y por qué un mensaje no despertó a un
agente al que nombró. Los números de una respuesta (su modelo y sus tokens, sin dinero); qué entra con animación (una fila
más nueva que la ventana y que no estaba en la primera carga); dónde queda una fila en una tirada de filas de un mismo
autor (su burbuja cuadra las esquinas que comparte, la hora de la tirada bajo la última) y una tirada cortada donde cuelga
algo bajo una burbuja; cuán cerca del fondo se sigue lo nuevo, cuándo aparece el botón redondo «a lo último» y qué teclas
suben. Qué se le pregunta primero a un agente por su rol, y sus tres primeros mensajes como claves. Y el alcance: qué
`meta.reach` dice (leído con cuidado), su motivo, si la línea abre el traspaso al lado, los traspasos que la fila de pareja
de la respuesta omite, la clave de la línea (traspasado, consultado, mensaje de una rutina, sin IA, mantenido privado, la
rutina solo mira, o quién no pudo llamarlo) y los handles que nombra el prompt de una rutina y su creador no puede llamar.
Reutiliza `bdots_markdown` para encontrar menciones. El endpoint `botInsights` añade el campo `chatreach`; la sección «Chat
reach» se muestra en los cuatro clientes.

## Almacenamiento y ámbitos de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_storage_scopes.rs` añade 12 helpers, 3 constantes y 9 tipos adaptados de `lib/storage.ts` y `lib/scopes.ts` de
**agentes-chat** (Apache 2.0): el almacenamiento propio del espacio de trabajo y los ámbitos que pueden darse a los
agentes. Almacenamiento: los servicios que conoce «Conectar almacenamiento» y los campos que pide cada uno, las regiones
de Amazon S3, y una dirección pegada leída como origen y bucket (la página del bucket de R2 lo muestra en la ruta). La
región de R2 es «auto», la de B2 sale de su endpoint, el endpoint de Amazon S3 de su región, y los demás servicios
conservan lo escrito. Los campos que siguen vacíos antes de un paso («las claves solo si no hay guardadas»), la
configuración guardada tal como rellena el formulario para editar, y la política IAM que lista un bucket y lee, escribe y
borra en él, nada más en la cuenta. Ámbitos: la clave de un permiso, un id preparado para las palabras de la app, la marca
de un conector sin lo que es una variante, los dos ámbitos de un servidor MCP propio, los grupos que lista un perfil
(integrados primero, luego uno por conexión y luego los servidores revisados), y lo concedido por grupo con qué ámbitos
concedidos piden aprobación. El endpoint `botInsights` añade el campo `storagescopes`; la sección «Storage and scopes» se
muestra en los cuatro clientes.

## Avisos del chat de agentes-chat (27 adiciones + UI en 4 clientes)

`bdots_chat_notices.rs` añade 19 helpers, 2 constantes y 6 tipos adaptados de `lib/notices.ts` de **agentes-chat** (Apache
2.0): los eventos que recibe la conversación de un agente. Sus tipos, y los que solo lee el agente (las personas nunca los
ven); la tarjeta que arma `meta.notice`, o ninguna para una respuesta rápida dada mientras su tarea seguía trabajando; esa
respuesta rápida y si esperaba; la rutina de la que vino un informe y el handle del otro agente; los handles que una
mención no pudo despertar; quién entró o salió de un canal y quién lo añadió; la línea que lee un evento de GitHub según
qué pasó y sobre qué; los avisos ya resueltos (una vuelta, o un despertar omitido cuyos agentes sí fueron avisados); los
informes de rutina que un mensaje del agente ya respondió y el informe mismo; y la línea de un run que una persona paró
(quién, cómo estaba y por qué) con a quién nombra: el agente que lo paró a palabra de una persona, quien lee, otra
persona, o nadie. Las palabras del aviso y el cuerpo del mensaje van escritas para el agente: nunca se muestran. El
endpoint `botInsights` añade el campo `chatnotices`; la sección «Chat notices» se muestra en los cuatro clientes.

## Iconos y pantallas de la app de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_app_shell.rs` añade 14 helpers, 8 constantes y 2 tipos adaptados de `lib/app-icons.ts` y `lib/app-pages.ts` de
**agentes-chat** (Apache 2.0): la app tal como la ve una persona. Los iconos que elige (los que trae la app y los que se
hacen en el teléfono: un cielo, uno de los colores de los agentes y una cara o un accesorio, de frente o asomándose), sus
ids como el build nombra los archivos, y el icono que un id representa (un icono asomado lleva solo cara). Y las pantallas
que abre el «Abrir» de una tarjeta: la dirección de cada página en la web y en el teléfono (o ninguna donde el teléfono no
tiene esa pantalla), quién puede usarla y su título; una dirección con su agente o canal rellenados, o ninguna cuando
necesita uno que la tarjeta no tiene. Reutiliza `bdots_agent_edit` para los colores, ojos y accesorios de los agentes. El
endpoint `botInsights` añade el campo `appshell`; la sección «App shell» se muestra en los cuatro clientes.

## Facturación y planes de agentes-chat (25 adiciones + UI en 4 clientes)

`bdots_billing_plans.rs` añade 14 helpers, 2 constantes y 9 tipos adaptados de `lib/billing.ts` de **agentes-chat** (Apache
2.0): el estado de un espacio de trabajo y su plan. La retención de facturación en la que está (solo los códigos dichos,
nunca como vienen); nada retenido ni suspendido significa que su plan está en vigor; dónde su pagador puede mover el plan
(sus otros espacios retenidos que él administra). El regreso de un Checkout (`paid=1`, la clave del plan y su periodo, solo
claves), la línea que lee el plan en vigor (por nombre y periodo, o solo que está activo) y el computador del espacio (en
marcha o preparándose, avisando a sus dueños). Lo que el plan da (puestos pagados y espacio para archivos, el bucket propio
del espacio no cuenta), el momento en que un plan se enciende desde una retención que este dispositivo vio, los espacios
vistos retenidos tras una mirada, el plan que ofrece el onboarding (el recomendado o por su clave, de la lista pública del
servicio de facturación) con su nombre, precio y personas, y el descuento de un plan (un porcentaje entero, sus meses y el
precio mientras tanto). El servidor central nunca nombra un plan ni un precio. Reutiliza `bdots_storage` para el tamaño en
bytes. El endpoint `botInsights` añade el campo `billingplans`; la sección «Billing plans» se muestra en los cuatro
clientes.

## Gráficos y código de agentes-chat (21 adiciones + UI en 4 clientes)

`bdots_fenced_blocks.rs` añade 13 helpers, 3 constantes y 5 tipos adaptados de `lib/chart.ts` y `lib/code.ts` de
**agentes-chat** (Apache 2.0): las dos cercas que un mensaje dibuja como datos, nunca como código. El JSON pequeño de un
bloque `chart`, comprobado con honestidad: uno de cuatro tipos, título, hasta 24 etiquetas, una serie por etiqueta y como
mucho tres series; un pastel necesita una serie no negativa que sume; una pila solo si toda parte es no negativa. Sus
barras por etiqueta como partes de una escala (lado a lado o apiladas, la más alta llenándola), el texto de una etiqueta
con el valor de cada serie, un valor con su unidad («15%», «R$ 1.200», «120 ms») y los mismos datos como tabla (las
etiquetas, una columna por serie, la parte en un pastel). Un bloque `number` es su valor grande y su línea. Y un bloque de
código: el nombre de su lenguaje y un resaltador pequeño (palabras clave, cadenas, números, comentarios, llamadas, líneas
de diff, claves de JSON), una pasada por línea con comentarios de bloque que siguen entre líneas; sin lenguaje queda llano,
uno desconocido recibe las palabras comunes. Un objeto JSON como lo lee la gente (un valor por línea, cada número tal cual)
y el lenguaje del resaltador para un archivo por su extensión. La configuración regional elige separadores: «pt», «es»,
«fr» y «de» agrupan con «.» y usan «,». El endpoint `botInsights` añade el campo `fencedblocks`; la sección «Fenced
blocks» se muestra en los cuatro clientes.

## Bloques vivos y reconexión de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_live_blocks.rs` añade 15 helpers, 5 constantes y 4 tipos adaptados de `lib/blocks.ts` y `lib/backoff.ts` de
**agentes-chat** (Apache 2.0): los bloques vivos se leen como datos porque una página no es de fiar. Un evento de marco
solo cuenta si dice `agentes: 1`: una altura entera y nunca más de 20 000, un sorteo solo tras tocar la página y con un
nombre que el servidor acepta, un borrador con sus palabras y su pista recortadas y su etiqueta obligatoria (listo solo con
texto), un error recortado; y el nombre de un valor es `[A-Za-z_][\w-]{0,63}`. El arranque como script que nunca cierra su
etiqueta. Una encuesta con sus opciones y quién marcó cada una, cuántos respondieron, si sigue abierta y las marcas del
lector tras un toque (única o múltiple). Lo que la página tiene y el estado compartido no, y el estado que se le dice
(nunca los valores bajo el dedo de la persona). Y las esperas de reconexión: pasos de 1 s duplicando hasta 60 s con jitter
completo, la espera que pide una pista del servidor (repartida en otra tanta) y esa pista en un motivo de cierre. Las
marcas del lector son el estado del servidor. Los tiempos llegan en milisegundos. El endpoint `botInsights` añade el campo
`liveblocks`; la sección «Live blocks» se muestra en los cuatro clientes.

## Artefactos de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_artifacts.rs` añade 16 helpers, 5 constantes y 5 tipos adaptados de `lib/artifacts.ts` de **agentes-chat** (Apache
2.0): lo que guarda el Drive y cómo se lee un artefacto. Sus tipos y sus iconos; lo que vive en su conversación como
tarjeta (bloque, encuesta, opciones); el texto entero que copia un visor; cuántos archivos muestra un mensaje antes de
«+ N archivos»; y los archivos de un mensaje una vez cada uno, en su versión más nueva. Un parche unificado como hunks y
líneas con números viejo/nuevo (cabeceras y la nota de fin de archivo fuera), sus cuentas, y las filas lado a lado que
emparejan líneas quitadas y añadidas. Tablas: a CSV (con comillas donde hacen falta), orden por columna entendiendo
números («1.234,5», «31», «2,6»), y las primeras filas de un CSV o TSV entendiendo comillas. Archivos: el nombre que toma
una descarga (título en slug y extensión según lo que guarda; un archivo subido conserva su nombre), el comienzo de un
documento cortado en una línea, y sus primeras líneas sin marcas de Markdown ni código. El contenido de un archivo vivo es
solo la vista previa de su tarjeta. Reutiliza `bdots_live_talk::talk_kind` para reconocer un archivo vivo sin versión. El
endpoint `botInsights` añade el campo `artifacts`; la sección «Artifact kinds» se muestra en los cuatro clientes.

## Tarjeta de aprobación de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_approval_card.rs` añade 18 helpers, 4 constantes y 8 tipos adaptados de `lib/approval-card.ts` de
**agentes-chat** (Apache 2.0): una tarjeta de aprobación con sus pedidos (el propio y los del agente que se unieron en la
misma conversación), del más viejo al más nuevo y sin repetir ids; lo que cubre «Aprobar todo» (los que esperan y puedes
decidir, y cuántos no puedes); por agente, sobre todas las tarjetas; un pedido pasado de plazo leído como expirado; el
plazo común de la tarjeta; una lista como sus tarjetas. Y la línea de una tarjeta: una acción aprobada aún por hacer
espera a los pedidos de su run que siguen esperando a una persona o a los que su run ya sabía, con su posición, a quién
espera, en qué lugar y desde cuándo está libre. También las palabras propias de cada pedido (su porqué y su origen) en una
tarjeta compartida; «Aprobar siempre» una vez por tipo; la clave estable de un run; los runs que se dibujan juntos; lo que
«Aprobar siempre» aprueba con él; el grupo de rutina de un resumen y sus filas (título, cuántos, sus detalles mientras son
pocos, los que se esconden tras «Ver los otros»); y dónde queda un pedido (esperando, en cola, corriendo, programado,
hecho, fallido, no ejecutado, rechazado, expirado, cancelado) con la palabra de estado de cada fase. Una acción aprobada
y libre de correr un rato sin hacerse deja de leerse como corriendo. Los tiempos llegan en milisegundos. El endpoint
`botInsights` añade el campo `approvalcard`; la sección «Approval card» se muestra en los cuatro clientes.

## Conversación de un archivo vivo de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_live_talk.rs` añade 19 helpers, 3 constantes, 5 structs y 1 enum adaptados de
`apps/mobile/src/features/live-files/talk/logic.ts` de **agentes-chat** (Apache 2.0): la conversación propia de un
archivo vivo. De una etiqueta «Hoja!Rango» salen sus partes; el tipo de conversación es el del archivo vivo o el de
una imagen, un vídeo o un PDF por su tipo MIME. La línea bajo el archivo prefiere al agente que trabaja, luego el
último mensaje en **una sola línea** (cercas, imágenes y marcas fuera; enlaces a sus palabras) y, si nadie escribió,
la invitación. «Preguntar a Atlas» llama al agente que hizo el archivo, si no al último que habló, si no al último
participante, si no a la mano derecha, si no al primero que la persona pueda preguntar; el compositor se abre con su
handle. Los **pines** de un lienzo numeran los mensajes con punto; los de una imagen, vídeo o PDF llevan su número,
su marca (punto o área), su momento o su página, y los resueltos dejan de dibujarse conservando su número; los de
una versión anterior se dibujan apagados. También: los mensajes propios aún en camino sin duplicar los ya llegados,
dónde cae un pin (esquina superior derecha de un área), el pin bajo un toque, el punto de un toque dentro de la
imagen, la cita de un comentario nuevo (número siguiente, tiempo al décimo, página desde 1) y el pin del borrador. El
endpoint `botInsights` añade el campo `livetalk`; la sección «Live talk» se muestra en los cuatro clientes.

## Tablero de lienzo de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_canvas_board.rs` añade 18 helpers, 8 constantes y 4 structs adaptados de
`apps/mobile/src/features/live-files/canvas/logic.ts` de **agentes-chat** (Apache 2.0): lo que un dedo alcanza en un
lienzo, lo que dice una imagen en camino, la pluma y las notas, y los trazos y recortes. Una forma menor que un dedo
responde a una caja de 32 pt alrededor de su centro; una línea, dentro del alcance de un dedo. Distancia a un
segmento (con la línea sin longitud como su punto), qué se puede estirar (no una flecha, no bloqueado), qué conserva
proporción, tamaños de nota y texto, el de una imagen (lado mayor 640), el ancho de pluma y resaltador, el color y
ancho que guarda un trazo, las palabras de un marcador (cola, haciendo, fallo con su clave), si «Tentar de nuevo»
puede, las imágenes elegidas con asset, el **trazo adelgazado** (el último punto siempre queda y el espaciado dobla
mientras pasa del límite, con tope de 24 rondas), el trazo como forma con su caja, la **tinta casi negra**, el
**recorte** acotado y nunca vacío, el recorte de una imagen conservando el sitio, y la **cabeza de flecha**. El
endpoint `botInsights` añade el campo `canvasboard`; la sección «Canvas board» se muestra en los cuatro clientes.

## Campos de píxeles (cielo, fusible, barra, plan) de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_sky_field.rs` añade 21 helpers, 3 constantes y 3 structs + 1 enum adaptados de `apps/mobile/src/sky/math.ts`
y `packages/ui/src/sky/math.ts` de **agentes-chat** (Apache 2.0): los dibujos de píxeles de la app como matemática.
Un campo da la posición de tono (0 = primero, 1 = último) de una celda en `(u, v)` y tiempo `t`. Portados: el
**cielo** de inicio (brillo bajo en el centro, estrellas que titilan), el **fusible** de una petición con su borde
brillante y punteado tras lo que queda, la **barra de gasto**, la **pista del plan** (hecho sólido, en curso
respirando, por hacer con contorno punteado), el **barrido** de la línea de trabajo, la **píldora** de la cabecera
y su versión trabajando, el **horizonte** del arranque, los **sprites de computadora** que suben meciéndose y
parpadean, la rejilla y la celda de un punto, y el **índice de tono**: el del shader, paso a paso en SkSL, y el del
web, que debe elegir lo mismo (el test lo comprueba en 64 celdas y 6 valores). El Bayer analítico del shader coincide
con la tabla ya portada en `bdots_aurora_field` (reutilizada, no duplicada); `rgba_units`, `palette_uniform` y
`states_uniform` preparan los uniformes del shader. El endpoint `botInsights` añade el campo `skyfield`; la sección
«Sky field» se muestra en los cuatro clientes.

## Lista de conversaciones de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_conversations.rs` añade 23 helpers, 3 constantes y 3 structs + 1 enum adaptados de
`apps/mobile/src/features/chats/logic.ts` de **agentes-chat** (Apache 2.0): una sola lista de conversaciones
—canales, mensajes directos, hilos y misiones— con la actividad más reciente primero. Un hilo se lista si es una
conversación propia (misión, título, contexto o dos personas); su título es el suyo o el inicio de lo que responde,
**sin la línea de relay** que el servidor escribe para el agente. El badge de una fila son sus menciones en un canal
(aunque esté silenciado), si no lo no leído; un #general callado se oculta en un espacio personal; los favoritos van
primero mientras su tira está oculta; la mano derecha conserva su campo propio. También: conteos de no leídos (canales
unidos y sin silenciar, MD, hilos), llaves de favorito, secciones colapsadas leídas de almacenamiento y alternadas en
su orden, secciones de Hilos (misiones y luego hilos, los cerrados/terminados al final), el estado de una misión
(trabajando, esperando, pausada, hecha, cancelada…), las líneas de una fila de Hilos con su progreso y badge, lo que
espera en la bandeja, y **por qué no cargó** la lista (sin red, el servidor respondió, está caído, o el problema que
diga su chequeo). El endpoint `botInsights` añade el campo `conversations`; la sección «Conversations» se muestra en
los cuatro clientes.

## Servidores del teléfono de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_server_places.rs` añade 23 helpers, 3 constantes y 4 tipos adaptados de `apps/mobile/src/lib/server-choice.ts`
y `packages/client/src/lib/server.ts` de **agentes-chat** (Apache 2.0): los servidores con sesión en el teléfono y
los **lugares** bajo los que se guardan. Un lugar es la sesión de una cuenta en un servidor: su dirección para la
primera cuenta, `dirección#id` para las demás; nombra lo que el teléfono guarda y nunca es una dirección que se
pida (`server_of` quita el id). Un servidor que responde en otro puerto **mueve todos los lugares guardados**, así
nadie cierra sesión; cada sesión conserva su prefijo y un prefijo tiene un solo dueño, de modo que dos servidores
hechos para compartirlo se separan (el primero conserva el suyo). También: normalización de direcciones con
loopback y red local para builds de desarrollo, `server_host` con el puerto no por defecto, el slug FNV-1a de 32
bits para los prefijos ya instalados, el `#id` validado, los lugares y cuentas leídos de almacenamiento (basura
descartada), una cookie solo hacia su propio origen, el plan de conexión, la cuenta gemela y las cuentas
compartidas del mismo servidor, y **dónde abre un push** (aquí, otro lugar, o ya no existe). El endpoint
`botInsights` añade el campo `serverplaces`; la sección «Servers» se muestra en los cuatro clientes.

## Cámara de hoja de cálculo de agentes-chat (29 adiciones + UI en 4 clientes)

`bdots_sheet_camera.rs` añade 18 helpers, 6 constantes y 5 tipos adaptados de
`apps/mobile/src/features/live-files/spreadsheet/grid-view.ts` de **agentes-chat** (Apache 2.0): la cámara de una
hoja de cálculo. Las letras de columna y los números de fila conservan su tamaño a cualquier zoom, y las filas y
columnas **congeladas se quedan** mientras el resto se mueve bajo ellas. Da dónde empieza cada fila o columna,
qué índice cae en una posición (búsqueda binaria, con -1 para un eje vacío), el ancho de la tira de números
(mínimo 36, más con cuatro cifras), el tamaño de lo congelado y el origen del panel, la cámara **acotada a la
hoja** (una hoja menor que la pantalla se queda al principio), el zoom que mantiene el punto bajo los dedos, los
bordes congelados frente a los que se mueven, la celda bajo un dedo (con -1 en las cabeceras), la caja recortada
bajo lo congelado, lo visible y **lo que se dibuja redondeado a bloques** (para redibujar solo al cruzar uno), y
la cámara mínima para revelar una celda. El endpoint `botInsights` añade el campo `sheetcamera`; la sección
«Sheet camera» se muestra en los cuatro clientes.

## Cámara de lienzo de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_canvas_camera.rs` añade 19 helpers, 4 constantes y 5 tipos adaptados de
`apps/mobile/src/features/live-files/canvas/camera.ts` de **agentes-chat** (Apache 2.0): la cámara sobre un lienzo
—dónde está la esquina superior izquierda del mundo y cuántos puntos ocupa cada unidad, de modo que un punto del
mundo cae en pantalla en `(p - (x, y)) * s`—. El plano es **infinito**: solo el zoom está acotado, entre 0,1 y 4.
Un zoom mantiene bajo los dedos el punto del mundo que había; un encuadre muestra una caja con 40 pt de aire;
seguir a alguien encuadra lo que su vista enseña, y un paso entre dos cámaras mueve el zoom **en su logaritmo**
para que se sienta parejo. El plano punteado dobla su separación antes de amontonarse (con guarda para un zoom
cero, que si no giraría para siempre) y se apaga al alejarse. El endpoint `botInsights` añade el campo
`canvascamera`; la sección «Canvas camera» se muestra en los cuatro clientes.

## Fondo de conversación de agentes-chat (26 adiciones + UI en 4 clientes)

`bdots_wallpaper.rs` añade 17 helpers, 7 constantes y 2 tipos adaptados de `packages/client/src/lib/wallpaper.ts`
de **agentes-chat** (Apache 2.0): el fondo de una conversación. Uno detrás de todas y uno propio que gana sobre
él; nada elegido es ningún fondo, la app como siempre. Un fondo que esta versión no conoce **se descarta en vez
de adivinarse**, y una foto solo vale si es una mía: la ruta del servidor, con sus **dieciséis caracteres hex** y
uno de tres formatos. Su oscurecimiento queda entre 0 y cuatro quintos y su punto de interés entre 0 y 1. Da
además las familias de elecciones (el cielo sin grafito), la comparación para la marca del selector y cómo
«auto» se vuelve el color de la conversación o el cielo del espacio. El endpoint `botInsights` añade el campo
`wallpaper`; la sección «Wallpaper» se muestra en los cuatro clientes.

## Aspecto de la conversación de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_chat_look.rs` añade 17 helpers, 12 constantes y 1 tipo adaptados de
`packages/client/src/lib/chat-look.ts` de **agentes-chat** (Apache 2.0): cómo se ve una conversación. Solo se
guarda lo que la persona eligió; una clave que nunca tocó sigue los valores por defecto, de modo que estos
pueden cambiar para todos los demás. Un canal abre como un solo hilo en la web y **en burbujas en el teléfono**,
y en burbujas en un espacio personal; un MD es burbujas. `comfortable` y `bubbles` dejan mis filas a la derecha,
así que un MD que lo hace dice quién habló por el lado y **no muestra cara**. Da también el tamaño de las
palabras con su línea, el ritmo vertical de cada estilo, dónde abre la primera vez y los estilos de la lista. El
endpoint `botInsights` añade el campo `chatlook`; la sección «Chat look» se muestra en los cuatro clientes.

## Acuses de mensaje de agentes-chat (22 adiciones + UI en 4 clientes)

`bdots_message_receipts.rs` añade 14 helpers, 5 constantes y 3 tipos adaptados de
`packages/client/src/realtime/receipts.ts` de **agentes-chat** (Apache 2.0): el acuse de los agentes bajo un
mensaje —quién lo vio, quién responde, quién pasó y por qué— y la marca que muestra. Una fase **solo avanza**:
un «visto» tardío no deshace un «respondió», salvo que empiece una ejecución nueva; hay un rango por fase para
ello. Un mensaje enrutado a nadie con solo una mención espera a esa mención; el mensaje de un agente no espera a
nadie; y si todos los agentes actuaron, la fila puede encogerse a caras. La marca es **el reloj** mientras nadie
lo cogió, **un tick** cuando un agente está en ello y **dos** cuando todos actuaron. El endpoint `botInsights`
añade el campo `messagereceipts`; la sección «Message receipts» se muestra en los cuatro clientes.

## Comprobación humana de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_human_check.rs` añade 15 helpers, 12 constantes y 3 tipos adaptados de
`apps/mobile/src/features/auth/human-check.ts` y `packages/client/src/lib/human-check.ts` de **agentes-chat**
(Apache 2.0): el chequeo de bots antes de los formularios públicos. Solo la página del servidor y el marco de
Cloudflare pueden cargarse, y **solo sus documentos y orígenes exactos**: un host parecido
(`app.agentes.chat.evil.example`) o uno escondido en la parte de usuario de la dirección
(`app.agentes.chat@evil.example`) no pasan. Un mensaje solo se lee desde el origen del servidor y solo si es
uno de los eventos del chequeo; un error **sin código** significa que el script de Turnstile no cargó, así que
la siguiente llamada vuelve a cargar la página. Da además la URL de la página con su acción, tema e idioma, la
caja del widget (65 pt de alto, 300 de ancho mínimo, estrechándose en ventanas de 320) y el estado de la página
(pidiendo un clic, rota, lista). El endpoint `botInsights` añade el campo `humancheck`; la sección «Bot check» se
muestra en los cuatro clientes. **Reutiliza `bdots_app_links::encode_component`** para la URL.

## Visor de imágenes de agentes-chat (30 adiciones + UI en 4 clientes)

`bdots_picture_zoom.rs` añade 20 helpers, 7 constantes y 3 tipos adaptados de
`apps/mobile/src/features/files/zoom.ts` de **agentes-chat** (Apache 2.0): las cuentas del visor de imágenes. Una
foto se muestra entera a 1× y puede ampliarse hasta **el doble de sus propios píxeles, nunca más de 10×**; un
doble toque llena la pantalla, como mínimo 2×. Pasado un borde, el arrastre cede cada vez menos (la goma de un
scroll) y un pellizco pasado su máximo da como mucho un cuarto más, resistiendo. Un tirón **solo cierra el visor
si iría a parar lo bastante lejos** —de modo que un flick cierra desde corto y un soltar lento no—, y uno lanzado
hacia el centro se queda. Da también el encaje de la foto, el rectángulo del doble toque, el cuarto de paneo,
dónde cae un toque y la colocación mientras se arrastra. El endpoint `botInsights` añade el campo `picturezoom`;
la sección «Picture zoom» se muestra en los cuatro clientes.

## Escala tipográfica de agentes-chat (28 adiciones + UI en 4 clientes)

`bdots_type_scale.rs` añade 17 helpers, 10 constantes y 1 tipo adaptados de `apps/mobile/src/ui/type-scale.ts`
de **agentes-chat** (Apache 2.0): la escala nativa de dos sistemas —los estilos HIG de Apple en iOS y los roles
de Material 3 en Android— y dónde cae cada variante de texto de la app. **Android no tiene semibold**, así que
allí es medium, y Material 3 fija un *tracking* por rol que iOS no usa. La escala de texto de la persona se
apila sobre la del sistema, y el chrome denso limita cuánto crece. Un número del chrome va en semibold y
conserva su línea; una marca junto a las palabras se centra en las mayúsculas, un pelo por encima de donde se lee
el texto. El endpoint `botInsights` añade el campo `typescale`; la sección «Type scale» se muestra en los cuatro
clientes. **No duplica `bdots_appearance`**, que escala los tokens de la web, no la escala del teléfono.

## Enlaces de la app de agentes-chat (24 adiciones + UI en 4 clientes)

`bdots_app_links.rs` añade 20 helpers, 2 constantes y 2 tipos adaptados de
`apps/mobile/src/features/links/app-links.ts` y `links/logic.ts` de **agentes-chat** (Apache 2.0): dónde abre en
la app una dirección web —la portada de un espacio, una conversación, un hilo, un agente, el drive, la wiki,
los ajustes— o en el navegador cuando la app no tiene pantalla para ella. Solo cambian las direcciones de la
web; las de la propia app y sus rutas quedan como están. Una pantalla del espacio que se está viendo abre
directa; cualquier otra pasa por `/link`, que cambia de espacio o pregunta antes al servidor. Una dirección de
otro sitio o una página sin pantalla abre como web, y **una de ajustes que lleve el resultado de un inicio de
sesión es del sitio, nunca de la app**. Incluye la tabla de 22 secciones, el constructor de `/link`, los ids
seguros, la elección del espacio y la dirección de una conversación. El endpoint `botInsights` añade el campo
`applinks`; la sección «App links» se muestra en los cuatro clientes.

## Deslizamiento de horas de agentes-chat (23 adiciones + UI en 4 clientes)

`bdots_chat_pull.rs` añade 14 helpers, 8 constantes y 1 tipo adaptados de
`apps/mobile/src/features/chat/pull.ts` de **agentes-chat** (Apache 2.0): el tirón lateral que muestra la hora
de cada mensaje. Las columnas están ocultas; al arrastrar la conversación a la izquierda entran desde el borde,
**uno a uno con el dedo hasta 64 pt** y con la goma elástica de Apple más allá. La burbuja de otra persona solo
cede cuando se ha usado el hueco de su derecha, de modo que los dos tipos de fila acaban juntos en el borde con
el tirón completo. Un tirón solo vale hacia la izquierda: el gesto de responder (a la derecha) y el scroll
(arriba y abajo) conservan el suyo, y al soltar vuelve con muelle —o con un ease corto si hay movimiento
reducido—. El endpoint `botInsights` añade el campo `chatpull`; la sección «Time pull» se muestra en los cuatro
clientes. **Primera tanda desde `agentes-chat`**: comprobé que `pullOf`, `giveWay` y `timeShown` no existían.

## Toques de notificación del teléfono de Coucou (22 adiciones + UI en 4 clientes)

`bdots_phone_actions.rs` añade 18 helpers, 3 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/Phone/CoucouPhoneApp.swift` de **Coucou**: qué decide un toque en un banner —aprobar o
denegar una autorización, elegir una opción de una pregunta, mandar la siguiente instrucción a un agente
terminado— y qué banner es el que ya está en pantalla. Una autorización no lleva «kind», solo su huella; un
banner de terminado o de pregunta sí lo lleva. Permitir y Denegar se contestan ahí mismo (**iOS pide
desbloquear antes**), mientras Revisar —o un toque en el banner— abre el comando. El aviso de iCloud y el local
son el mismo banner, así que **solo se muestra uno**. Da además el índice de la opción elegida, el texto escrito
recortado y el resumen de una denegación. El endpoint `botInsights` añade el campo `phoneactions`; la sección
«Phone tap» se muestra en los cuatro clientes. **Reutiliza `bdots_phone_notify`** (categorías e identificadores)
para no repetir constantes ni el parser de `COUCOU_PICK_`.

## Páginas del hub de Coucou (24 adiciones + UI en 4 clientes)

`bdots_hub_pages.rs` añade 17 helpers y 7 constantes adaptados de `NotchBuddy/Sources/App/FlowHub.swift` de
**Coucou**: las dieciocho páginas del hub, sus tres grupos y lo que cada una abre y muestra. Se leen en el orden
de la barra lateral —primero las del dictado (historial, notas, números, diccionario, snippets, estilos,
ajustes), luego las del notch (general, píldoras, agentes, chat, integraciones, voz, atajos) y al final las del
correo (resumen, reglas, bloqueados, VIP)—. Una sección de ajustes nombra la página que abre, **una sección
desconocida cae en General**, y la página siguiente y la anterior dan la vuelta dentro de su propio grupo. Da
también el título y el símbolo de cada página. El endpoint `botInsights` añade el campo `hubpages`; la sección
«Hub pages» se muestra en los cuatro clientes. **Reutiliza `bdots_hub_themes`** (los colores) sin repetirlos.

## Llamadas de la pasarela de WhatsApp de Coucou (30 adiciones + UI en 4 clientes)

`bdots_whatsapp_rest.rs` añade 20 helpers, 8 constantes y 2 tipos adaptados de la mitad REST de
`NotchBuddy/Sources/App/WhatsAppGateway.swift` de **Coucou**: lo que GOWA y OpenWA contestan al preguntarles por
su dispositivo, su QR, sus chats y sus mensajes, y qué release de GOWA encaja en este Mac. El dispositivo es
**el que tiene sesión iniciada** si lo hay, si no el primero; un enlace sin JID está esperando su QR, y el QR
se pide **a la propia pasarela**, nunca a otro host que nombre el enlace. El checksum de una release sale del
archivo de checksums si nombra el fichero, si no del digest de GitHub, y **solo GitHub puede servir la
descarga**. Da también los argumentos de arranque (local, ese puerto, sin guardar medios), el código de error
de una llamada rechazada, las sesiones de OpenWA con su QR en base64, y reutiliza los tipos `Incoming` y
`Media` de `bdots_whatsapp_gateway` para los mensajes guardados. El endpoint `botInsights` añade el campo
`whatsapprest`; la sección «WhatsApp link» se muestra en los cuatro clientes.

## Pasarela de WhatsApp de Coucou (23 adiciones + UI en 4 clientes)

`bdots_whatsapp_gateway.rs` añade 17 helpers, 4 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/WhatsAppGateway.swift` de **Coucou**: lo que las dos pasarelas locales de WhatsApp
envían y responden. Ambas firman el cuerpo con **HMAC-SHA256** y mandan `sha256=<hex>` en su propia cabecera,
así que un envío solo se lee si trae la firma que da el secreto (comparada en tiempo constante, con el nombre
de cabecera sin distinguir mayúsculas). GOWA llama a sus campos de una forma y OpenWA de otra; ambos se
convierten en el mismo mensaje pequeño, y lo que no es un mensaje (un recibo, una reacción, un ping de prueba)
se ignora. Da también los medios de cada uno (documento con su nombre), si un chat es grupo por su JID y si un
texto te menciona. El endpoint `botInsights` añade el campo `whatsappgateway`; la sección «WhatsApp gateway» se
muestra en los cuatro clientes. **Reutiliza `sha2`** (ya usado por el host) para el HMAC y no repite el lado de
la app de `bdots_whatsapp`.

## Búsqueda web y habla de Coucou (26 adiciones + UI en 4 clientes)

`bdots_voice_web.rs` añade 15 helpers, 10 constantes y 1 tipo adaptados de la mitad web de
`NotchBuddy/Sources/App/Voice/VoiceQuery.swift` de **Coucou**: distinguir una búsqueda web de un comando, sacar
la pregunta de «busca en internet …», distinguir una pregunta de una petición, abrir una app por su nombre y el
texto que puede leerse en voz alta. Una búsqueda necesita **una palabra web y un verbo** (o «Google» al
principio): «abre Google Chrome» abre una app, no busca. La consulta conserva mayúsculas y acentos, porque solo
se quita la petición de alrededor; y una respuesta leída pierde enlaces, citas, títulos, viñetas y marcas. El
endpoint `botInsights` añade el campo `voiceweb`; la sección «Web search» se muestra en los cuatro clientes.
**Reutiliza `bdots_entity_resolve::normalise`** para los tokens y no repite la limpieza de `bdots_voice_parse`
ni los temas de `bdots_voice_topics`.

## Limpieza del comando de Coucou (30 adiciones + UI en 4 clientes)

`bdots_voice_parse.rs` añade 20 helpers y 10 constantes adaptados del prólogo de
`NotchBuddy/Sources/App/Voice/IntentParser.swift` de **Coucou**: lo que un comando dictado pierde antes de
entenderse. Se normalizan las palabras y luego se van las partes inútiles: un «dans les pilules» o un «a la
place» al final, un «merci» o «bon alors» al principio, una cortesía como «tu peux», palabras de relleno como
«truc» o «peu», y los posesivos se vuelven artículos («ma» → «la»). Los infinitivos pasan a imperativos, así
que «mettre» y «mets» son una sola palabra para el resto del analizador. El volumen se lee de «volume 50»
pero no de «volume 500», y un «ajoute Stripe enleve Vercel» se parte en dos acciones sin necesidad de «et».
El endpoint `botInsights` añade el campo `voiceparse`; la sección «Spoken parse» se muestra en los cuatro
clientes. **Reutiliza `bdots_entity_resolve::normalise`** y no duplica el vocabulario de `bdots_voice_intents`.

## Turno terminado de Coucou (24 adiciones + UI en 4 clientes)

`bdots_turn_snapshot.rs` añade 18 helpers, 3 constantes y 3 tipos adaptados de
`NotchBuddy/Sources/CoucouKit/TurnSnapshot.swift` de **Coucou**: lo que graba un turno terminado —los archivos
que tocó con su diff, las acciones que ejecutó— y cómo se nombra el registro. Un diff llega por hunks: se
colocan con una **línea de separación** entre ellos, cada línea se corta a 400 caracteres y un archivo que
pasaría el presupuesto de líneas dice que quedó truncado. El registro lleva el nombre de su píldora
(`turn-alpha`), así que el mismo turno se encuentra solo por el nombre. Da además los totales añadido/quitado,
el archivo que más cambió y su parte del total, los archivos nuevos, la línea de una acción y los fallos. El
endpoint `botInsights` añade el campo `turnsnapshot`; la sección «Turn snapshot» se muestra en los cuatro
clientes. **Reutiliza `bdots_voice_answer::plural`** y no repite el archivo de turnos de `bdots_turn_archive`.

## Ajustes de voz de Coucou (29 adiciones + UI en 4 clientes)

`bdots_voice_settings.rs` añade 19 helpers y 10 constantes adaptados de
`NotchBuddy/Sources/App/Voice/VoiceSettings.swift` de **Coucou**: las preferencias de la voz y sus permisos.
Hablar y los subtítulos vienen activados, el idioma de respuesta es inglés y el de escucha automático; los dos
son **independientes**, así que se puede hablar francés y recibir la respuesta en inglés. Un tono o una
velocidad guardados como cero significan «nunca elegido», y ambos se mantienen dentro de su rango (0,8–1,6 y
0,7–1,5). Da además la tabla de claves guardadas, el locale de respuesta, el motor y el tipo de voz, si la
meteo puede pedirse (interruptor y ciudad), y el estado de los permisos de micrófono y reconocimiento con su
etiqueta. El endpoint `botInsights` añade el campo `voicesettings`; la sección «Voice settings» se muestra en
los cuatro clientes. **No repite** los lectores de voz de `bdots_voice_pick` ni las respuestas de
`bdots_voice_answer`.

## Respuesta hablada de Coucou (27 adiciones + UI en 4 clientes)

`bdots_voice_answer.rs` añade 20 helpers, 4 constantes y 3 tipos adaptados de la mitad de respuestas de
`NotchBuddy/Sources/App/Voice/VoiceQuery.swift` de **Coucou**: el retrato desde el que se escribe la respuesta
a una pregunta y una o dos frases por tema, en francés o inglés. Un servicio que nunca se conectó lo dice en
vez de fingir; un despliegue fallido menciona cuándo fue el anterior en línea; un plan dice cuánto lleva usado
de cada ventana; la meteo habla en códigos WMO. Incluye «aprobación pendiente» antes que las sesiones (y solo
nombra tres), el estado de cada sesión en los dos idiomas, el plural correcto («1 payment» / «2 payments») y
la lluvia solo desde el 30 %. El endpoint `botInsights` añade el campo `voiceanswer`; la sección «Spoken
answer» se muestra en los cuatro clientes. **Reutiliza `bdots_voice_topics`** (que decide el tema) sin repetir
la detección.

## Tema de la pregunta de Coucou (28 adiciones + UI en 4 clientes)

`bdots_voice_topics.rs` añade 18 helpers y 10 constantes adaptados de la mitad de preguntas de
`NotchBuddy/Sources/App/Voice/VoiceQuery.swift` de **Coucou**: de qué habla una pregunta dictada —la meteo,
Stripe, GitHub, un despliegue, un plan, la música— para poder buscarla y responder. Una frase que empieza con
un verbo de acción **sigue siendo un comando** («añade GitHub»), nunca una pregunta; la meteo se basta sola
(«¿il pleut ?»), y los demás temas necesitan una palabra interrogativa o un signo de interrogación. Los planes
se separan en el de Claude y el de Codex, y los números de correo significan Resend solo si se pregunta cuántos
se enviaron. El endpoint `botInsights` añade el campo `voicetopics`; la sección «Spoken question» se muestra en
los cuatro clientes. **Reutiliza `bdots_entity_resolve::normalise`** para plegar mayúsculas y acentos,
**`bdots_flow_text::contains_phrase`** para la coincidencia por palabras enteras, y no repite el lector de
correo de `bdots_voice_mail`.

## Correo dictado de Coucou (30 adiciones + UI en 4 clientes)

`bdots_voice_mail.rs` añade 21 helpers, 8 constantes y 1 tipo adaptados de la mitad de correo de
`NotchBuddy/Sources/App/Voice/VoiceQuery.swift` de **Coucou**: un «envía este archivo a Tana, objeto…, cuerpo…»
dictado se convierte en una petición, y las respuestas guiadas rellenan quién, el objeto, el texto y el
adjunto. La frase se lee sobre su forma normalizada, así que da igual que el reconocedor escriba «Tana» o
«tana»; una dirección dicha en voz alta («tana arobase gmail point com») se vuelve `tana@gmail.com`, y
«goku point png» cierra la extensión. Un correo sin destinatario queda guiado, y un marcador como «saying
that» **no es el texto sino lo que el correo debe decir**, para que lo redacte el modelo. Da además la
respuesta del adjunto («oui, Goku.png»), la repetición colapsada, los candidatos de contacto, si el texto es
francés y un correo sencillo sin modelo. El endpoint `botInsights` añade el campo `voicemail`; la sección
«Spoken mail» se muestra en los cuatro clientes. **Reutiliza `bdots_entity_resolve::normalise`** y no
duplica los campos de correo de `bdots_voice_intents`.

## Idiomas de dictado de Coucou (20 adiciones + UI en 4 clientes)

`bdots_flow_languages.rs` añade 18 helpers y 2 constantes adaptados de
`NotchBuddy/Sources/App/FlowLanguages.swift` de **Coucou**: los idiomas en que se puede pegar un dictado, con
lo que distingue a cada variante regional. Hablas en cualquier idioma y el texto se pega en el elegido; el
inglés británico y el americano, el francés suizo y el de Quebec, el español rioplatense y el resto son
entradas propias, cada una con la indicación que se le da al modelo además del nombre del idioma. Da el
nombre en inglés, la indicación, el idioma base y su variante (`pt-BR` → `pt` / `BR`), la familia completa
—8 variantes de inglés, 5 de español, 4 de francés—, el orden alfabético, y una elección guardada que ya no
existe **se rechaza** en vez de usarse. El endpoint `botInsights` añade el campo `flowlanguages`; la sección
«Translate to» se muestra en los cuatro clientes. **Reutiliza `bdots_flow_settings`** (la línea de traducción
ya portada) sin duplicarla.

## Descarga del modelo de voz de Coucou (23 adiciones + UI en 4 clientes)

`bdots_model_download.rs` añade 16 helpers, 6 constantes y 1 tipo adaptados de `Parakeet.swift` (`State`) y
`FlowHubSettings.swift` (`HubRecognitionSettings`) de **Coucou**: el modelo de voz que se descarga una vez y la
fila que cuenta cómo va. Sus cinco estados —no soportado en este Mac, ausente, descargando con fracción,
listo o fallido— tienen cada uno su etiqueta, su color, su icono y **el único botón que tiene sentido**
(descargar, quitar o reintentar). Mientras Parakeet no está listo se usa el reconocimiento del Mac y la fila lo
dice; y **un estado desconocido se lee como ausente**, para que la página nunca se rompa con un valor que no
esperaba. Da además el porcentaje de descarga, la línea de fallo con su motivo y la lista de estados y
acciones. El endpoint `botInsights` añade el campo `modeldownload`; la sección «Speech model» se muestra en
los cuatro clientes. **Reutiliza `bdots_flow_settings`** (qué motor se eligió) y no repite los catálogos de
modelos de `bdots_model_catalog` ni `bdots_model_prefs`, que son de modelos de lenguaje.

## Forma de la píldora de Coucou (28 adiciones + UI en 4 clientes)

`bdots_pill_frame.rs` añade 15 helpers, 12 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/FlowPill.swift` de **Coucou**: la píldora del borde de la pantalla y los puntos que
siguen la voz. Los puntos se acercan al micrófono **rápido al subir y más despacio al bajar**, con un toque de
vida para que un sonido constante no los congele; mientras el Mac convierte la voz en palabras ondulan con su
propia ola pequeña. Da además la forma de la píldora —tumbada en el borde inferior y de pie en los laterales,
con intercambio de ancho y alto—, el panel que la contiene, el ancho de un mensaje y de una tarjeta de cita
(entre 260 y 400), y el tamaño de la fila de nueve puntos. El endpoint `botInsights` añade el campo
`pillframe`; la sección «Pill frame» se muestra en los cuatro clientes. **Reutiliza
`bdots_dictation_keys`** (las nueve bandas y sus niveles) y no repite `bdots_pill_colors` ni
`bdots_pill_sessions`.

## Pandilla de Mochis de Coucou (28 adiciones + UI en 4 clientes)

`bdots_mochi_troupe.rs` añade 14 helpers, 13 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/FlowHubMochis.swift` de **Coucou**: los mini Mochis que pasean por la parte alta de
una página, se paran a ratos, se saludan al encontrarse y se sonrojan al tocarlos. Un caminante avanza una
fracción de la escena por segundo y **nunca da un salto** (se detiene al llegar al sitio que eligió); dos que
se acercan a un pelo se saludan, pero no otra vez hasta pasados doce segundos; y **un fotograma nunca avanza
más de cincuenta milisegundos**, para que una ventana oculta no los haga cruzar la página de golpe. Da además
dónde se dibuja cada uno (media figura dentro por cada lado), cuánto lo levanta el paso, cómo se aclara su
sombra al despegar, el orden de dibujo —los pequeños detrás— y si un clic cae sobre él. El endpoint
`botInsights` añade el campo `mochitroupe`; la sección «Mochi troupe» se muestra en los cuatro clientes.
**Reutiliza `bdots_mochi_desktop`** (posición y mirada en el escritorio, otra cosa) sin repetir su geometría.

## Diccionario de Coucou (26 adiciones + UI en 4 clientes)

`bdots_flow_dictionary.rs` añade 17 helpers, 7 constantes y 2 tipos adaptados de `FlowStore.swift` y
`FlowHubWords.swift` de **Coucou**: las palabras que siempre deben escribirse bien, los reemplazos de lo que
se oyó mal y los snippets (dices el disparador y se pega el texto entero). Una palabra se recorta y **nunca
entra dos veces, sea cual sea su caja**; un reemplazo se recorta por ambos lados y volver a añadir la misma
frase oída **sustituye la anterior** en vez de acumularse; un snippet necesita disparador y texto, y guardarlo
mientras se edita cambia ese snippet en su sitio. Da también la vista previa de un snippet (su primera línea,
cortada por caracteres con `bdots_agent_input::clip`), sus líneas ««ma signature» → Belle journée…» y la línea
del diccionario entero. El endpoint `botInsights` añade el campo `dictionary`; la sección «Dictionary» se
muestra en los cuatro clientes. **Reutiliza `bdots_flow_text`** —que ya aplica snippets, reemplazos y
ortografía a un dictado— y no duplica esa lógica; aquí solo se editan las listas.

## Ajustes de dictado de Coucou (30 adiciones + UI en 4 clientes)

`bdots_flow_settings.rs` añade 18 helpers, 11 constantes y 1 tipo adaptados de la mitad de ajustes de
`NotchBuddy/Sources/App/FlowStore.swift` de **Coucou**: qué reconocedor corre, cuánto se guarda el historial y
qué estilo escribe cada app. Cada app conserva el suyo —correo pulido, chats naturales, código y chats de IA
literales— y las demás toman el estilo por defecto; un valor guardado que ya no existe **cae al valor por
defecto** en vez de romper la página, tanto en el motor como en el estilo y en el estilo de una app. El
historial se guarda 30 días por defecto, para siempre con días negativos y nada con cero, con su corte
temporal y la comprobación de si una entrada se conserva. Da también las seis claves de almacenamiento y la
línea de cada app («Mail · Polished»). El endpoint `botInsights` añade el campo `flowsettings`; la sección
«Dictation settings» se muestra en los cuatro clientes. **Reutiliza `bdots_flow`** (estilos, etiquetas y
validación) y **`bdots_desk`**, sin duplicar la tabla de estilos.

## Gráfico de barras de Coucou (25 adiciones + UI en 4 clientes)

`bdots_insight_bars.rs` añade 17 helpers y 8 constantes adaptados de la mitad del gráfico de
`NotchBuddy/Sources/App/FlowHubInsights.swift` de **Coucou**: las barras de palabras por día. Siete días se
dibujan anchos, con la inicial del día de la semana bajo cada barra; treinta se dibujan estrechos, con el
número del día cada cinco barras y el de hoy siempre. Una barra conserva una cabeza visible —4 px si el día
tiene palabras, 2 si no— para que un día con poco no parezca vacío, y la de hoy se destaca. Da además la
altura del gráfico dejando sitio a las etiquetas, el pico (primero en empate), los días vacíos, el corte de
las seis apps con más palabras y su línea «Mail 75% · Notes 25%». El endpoint `botInsights` añade el campo
`insightbars`; la sección «Daily chart» se muestra en los cuatro clientes. **Reutiliza
`bdots_dictation_stats`** (periodos, totales y barras por app), **`bdots_plan::weekday_short`**,
**`bdots_flow_history::parts`** y **`bdots_desk`**, sin repetir la mitad de totales que ya estaba portada.

## Limpieza de dictado de Coucou (28 adiciones + UI en 4 clientes)

`bdots_dictation_cleanup.rs` añade 16 helpers y 12 constantes adaptados de
`NotchBuddy/Sources/App/FlowCleanup.swift` de **Coucou**: cuándo una respuesta del modelo es creíble al
limpiar un dictado. Una limpieza solo quita lo repetido y arregla la puntuación; nunca responde a las
palabras ni traduce, así que una respuesta vacía, mucho más larga o mucho más corta se rechaza y se queda lo
oído. Los márgenes se cuentan en palabras para una limpieza y en caracteres para una transformación (el
chino y el japonés no tienen espacios, y un prompt es más largo que lo dicho), con un margen propio y más
ancho para un prompt. Da además las instrucciones comunes y por estilo, los cinco apartados de un prompt
(Goal, Context, Steps, Constraints, Done when) con los que el texto realmente usa, el destino de pegado, la
lista de ortografía cortada a 200 términos, y la comprobación de que solo se quitaron muletillas. El
endpoint `botInsights` añade el campo `cleanup`; la sección «Clean-up check» se muestra en los cuatro
clientes. **Reutiliza `bdots_flow`** (estilos y etiquetas), **`bdots_flow_text`** (palabras) y
**`bdots_note_correct::is_filler`**, sin duplicar ninguno.

## Historial de dictado de Coucou (21 adiciones + UI en 4 clientes)

`bdots_flow_history.rs` añade 15 helpers, 4 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/FlowHubHome.swift` y `FlowHubNotes.swift` de **Coucou**: el historial de dictado
agrupado por el día. Da cómo se lee un día —«Hoy», «Ayer», o su día de la semana y fecha—, la clave de día
que comparten dos dictados de la misma fecha, la agrupación por día, la búsqueda por texto o por la app donde
se dictó, y la línea de una entrada («01:00 · …»). También el conteo de palabras por día y total. El endpoint
`botInsights` añade el campo `flowhistory`; la sección «Dictation history» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite las métricas de dictado de `bdots_flow_text` ni el historial de voz de
`bdots_transcript_log` (aquel guarda transcripciones de voz, este el texto dictado con su día).

## Corrección de transcripción de Coucou (26 adiciones + UI en 4 clientes)

`bdots_note_correct.rs` añade 14 helpers, 10 constantes y 2 tipos adaptados de la mitad de corrección de
`NotchBuddy/Sources/App/NoteModels.swift` de **Coucou**: arreglar lo que el reconocimiento de voz oyó mal
(«UG charging» por «EV charging»). La regla que importa: la respuesta **solo puede arreglar una línea, nunca
reescribirla** — un cambio de más de ~45 % de los caracteres, o que sustituya una frase por otra, se rechaza
con la distancia de edición sobre las palabras (sin contar las muletillas). Da además los lotes de ~2500
palabras, la transcripción numerada, la lectura tolerante del JSON aunque venga con texto alrededor, el
nombre de una persona **solo si la llamada lo dice** y **solo para un «Person 2» del diarizador** (nunca uno
que la persona puso), y los términos nuevos que enseña una corrección. El endpoint `botInsights` añade el
campo `notecorrect`; la sección «Transcript fix» se muestra en los cuatro clientes. **Reutiliza
`bdots_flow_text::tokens`** y `bdots_desk`, y no repite el resumen de `bdots_note_summary`.

## Resumen de llamada de Coucou (25 adiciones + UI en 4 clientes)

`bdots_note_summary.rs` añade 14 helpers y 11 constantes adaptados de
`NotchBuddy/Sources/App/NoteTaker.swift` de **Coucou**: quién escribe el resumen de una llamada y cómo. Da
los tres motores (Claude, Apple Intelligence, apagado) con su etiqueta y su respaldo a Claude cuando el
valor guardado no es uno; el nombre de cada persona en la llamada («Person 2», «Person 3»…) y su
instrucción exacta —JSON de una forma concreta, en el idioma de la transcripción, sin inventar—; el corte
de la transcripción a 400 000 caracteres para Claude y los 2048 tokens de respuesta; y **cómo el modelo
pequeño trocea una llamada larga**: por encima de 1200 palabras la nota en partes de 1500 y luego resume las
notas, con las partes cubriendo cada palabra en orden. El endpoint `botInsights` añade el campo
`notesummary`; la sección «Call summary» se muestra en los cuatro clientes. **Reutiliza `bdots_desk`** y no
repite la construcción de la transcripción de `bdots_note_builder`.

## Actividad en vivo de Coucou (21 adiciones + UI en 4 clientes)

`bdots_live_activity.rs` añade 14 helpers y métodos, 5 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/MochiLiveActivity.swift` de **Coucou**: la Live Activity en la pantalla de bloqueo y en
la isla dinámica mientras el Mac está bloqueado y un agente trabaja. Lo central es que la isla compacta solo
tiene sitio para un par de caracteres junto a la cámara: un visto cuando termina, «?» para una pregunta,
«!» para un fallo, y el paso en curso mientras trabaja. Da además el color de cada tono, la barra de pasos
con su tope de doce, cuándo se muestran los botones de aprobación (solo si espera una, con huella) y el reloj
(solo si trabaja y tiene inicio), y las líneas de bloqueo y expandida con los demás detrás. El endpoint
`botInsights` añade el campo `liveactivity`; la sección «Live activity» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite el estado del tablero de `bdots_session_board`.

## Avisos del teléfono de Coucou (28 adiciones + UI en 4 clientes)

`bdots_phone_notify.rs` añade 14 helpers y 14 constantes adaptados de
`NotchBuddy/Sources/Phone/AgentNotifier.swift` de **Coucou**: los avisos del teléfono para lo que pasa en el
Mac con la app en segundo plano. Tres reglas: cada evento se avisa **una vez** (se guarda el último estado
de la sesión, así una app despertada por un push solo ve lo que cambió), nada de hace más de diez minutos se
anuncia, y **dentro de las horas de silencio solo suena lo que espera a la persona** (una aprobación, una
pregunta). Da además las categorías fijas de la notificación con Face ID, la categoría propia de una
pregunta de una sola opción múltiple con hasta cuatro botones (una pregunta con varias se contesta en la
app), el recorte a las tres últimas categorías, y el identificador de la opción elegida. El endpoint
`botInsights` añade el campo `phonenotify`; la sección «Phone alerts» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite el push del teléfono de `bdots_phone_push`.

## Instantáneas de servicio de Coucou (23 adiciones + UI en 4 clientes)

`bdots_service_snapshot.rs` añade 15 helpers y métodos, 5 constantes y 3 tipos adaptados de
`CoucouKit/ServiceSnapshot.swift` y `Phone/ServiceViews.swift` de **Coucou**: lo que el teléfono muestra por
cada servicio. Tres reglas: el Mac escribe solo cuando algo **distinto de la fecha** cambió (un sondeo que
encuentra lo mismo no escribe nada), un servicio que ya no está se borra, y uno que no está conectado dice
«Not connected on your Mac» en vez de mostrar una tarjeta vacía. Da además los siete servicios del teléfono
en su orden, el nombre del registro «service-<píldora>» y su vuelta, y qué es una sesión de agente frente a
un servicio o un proveedor de IA. El endpoint `botInsights` añade el campo `servicesnapshot`; la sección
«Services» se muestra en los cuatro clientes. **Reutiliza `bdots_desk`** y no repite la acción de detalle de
`bdots_service_detail` (esa es la pantalla de dentro; esta es la fila de la lista).

## Detalle de servicio de Coucou (30 adiciones + UI en 4 clientes)

`bdots_service_detail.rs` añade 18 helpers y métodos, 9 constantes y 3 tipos adaptados de
`CoucouKit/ServiceDetail.swift` y `Phone/ServiceStatus.swift` de **Coucou**: un servicio visto de cerca en el
teléfono. Da los cinco tonos con su etiqueta, su color y la cara del personaje; el nombre del registro que
lleva el detalle («detail-<píldora>»); y las dos reglas que importan: **una acción solo corre si el Mac la
ofreció en ese mismo elemento** (nunca una inventada por el teléfono, aunque el tipo coincida en otro
objetivo), y **una acción que no se puede deshacer pregunta primero**, diciendo qué hará. Incluye la
caducidad del cartel de resultado a los diez minutos y las líneas y filas de la tarjeta. El endpoint
`botInsights` añade el campo `servicedetail`; la sección «Service detail» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite el servicio del host de `bdots_service`.

## Fondo del agente de Coucou (20 adiciones + UI en 4 clientes)

`bdots_agent_backdrop.rs` añade 14 helpers y 6 constantes adaptados de
`NotchBuddy/Sources/Phone/AppleStyle.swift` de **Coucou**: el brillo suave que el color de un agente deja
tras una sesión, dibujado como una malla que deriva despacio. La regla que importa: un agente cuyo color es
blanco o gris —VS Code, Cursor— dejaría una bruma gris apagada, así que brilla en azul profundo. Da la
saturación mínima para considerarlo colorido, los nueve puntos de la malla con los bordes fijos y el centro
derivando, cuántos se mueven, las opacidades de arriba abajo con las tres últimas transparentes, el reloj
envuelto para que una app abierta días no pierda precisión, y el intervalo de fotogramas. El endpoint
`botInsights` añade el campo `agentbackdrop`; la sección «Glow» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite el lienzo del personaje de `bdots_bot_screens`.

## Archivo de turnos de Coucou (22 adiciones + UI en 4 clientes)

`bdots_turn_archive.rs` añade 17 helpers y métodos, 3 constantes y 4 tipos adaptados de
`NotchBuddy/Sources/Phone/TurnArchive.swift` de **Coucou**: los turnos que el teléfono vio antes del último
—cuatro por sesión— y el recuento de hoy. Da el paso del último turno al pasado solo si tenía algo que
decir, la poda a cuatro por sesión, el recuento diario **sin doble cuenta** (cada turno por su clave
píldora+inicio, y un archivo contado una vez aunque dos cambios lo nombren), la exigencia de haber terminado
hoy, el reinicio a medianoche, y la línea «N turnos · M archivos · +líneas −líneas». El endpoint
`botInsights` añade el campo `turnarchive`; la sección «Turn archive» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite el motor de foco de `bdots_focus_clock` ni la cola de preguntas.

## Búsqueda y Spotlight de Coucou (22 adiciones + UI en 4 clientes)

`bdots_spotlight_index.rs` añade 13 helpers, 8 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/Phone/SearchAndSpotlight.swift` de **Coucou**: buscar entre los turnos que vio el
teléfono y dejar cada turno terminado en Spotlight. Da el fragmento de unas palabras alrededor del
resultado —**cortado por caracteres, no bytes**, así que no parte un acento, con una marca donde se
cortó—, el título «proyecto · agente», el identificador hecho de la píldora y el segundo de inicio (para
que reindexar reemplace y no duplique), la píldora que abre un resultado, las palabras del registro, la
descripción con los primeros trescientos caracteres de la respuesta, y la caducidad a treinta días. Solo
se indexa un turno terminado y mientras la persona lo tenga encendido. El endpoint `botInsights` añade el
campo `spotlightindex`; la sección «Spotlight» se muestra en los cuatro clientes. **Reutiliza
`bdots_desk`** y no repite la búsqueda de mensajes de `bdots_message_search`.

## Cartera de Coucou (22 adiciones + UI en 4 clientes)

`bdots_portfolio.rs` añade 16 helpers, 5 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/PortfolioController.swift` de **Coucou**: los saldos reales de cuentas de exchange
y monederos propios, leídos con claves de solo lectura o una dirección pública. Da el valor de cada
posición y el total, el reparto por moneda con la mayor y su cuota, los cinco exchanges con sus etiquetas
de credenciales (Coinbase las llama «Key name» y «Private key»; solo OKX pide passphrase) y su prefijo en
el llavero, las dieciséis cadenas con la moneda que guardan (cuatro llevan ETH), y el formato adaptativo:
un valor sin decimales desde mil, dos desde uno y cuatro para una migaja; una cantidad entera desde mil,
cuatro decimales desde uno y seis por debajo. El endpoint `botInsights` añade el campo `portfolio`; la
sección «Portfolio» se muestra en los cuatro clientes. **Reutiliza `bdots_desk`** y no repite los precios
de `bdots_crypto_quotes`.

## Precios de cripto de Coucou (28 adiciones + UI en 4 clientes)

`bdots_crypto_quotes.rs` añade 19 helpers, 8 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/CryptoController.swift` de **Coucou**: el precio de las monedas elegidas y su
cambio de 24 h desde los datos públicos de Coinbase o OKX, sin cuenta ni clave. Da el cambio en porcentaje
y su lectura con signo, el par de cada exchange (OKX cotiza el dólar en USDT), las tres URLs (ticker, velas
y página de la moneda), la lectura del ticker y de las velas horarias de ambos formatos (el cierre está en
el índice 4 y llegan al revés), la lista de monedas que escribe una persona («btc, Eth;sol» → BTC, ETH,
SOL, sin repetir, máximo ocho), los valores por defecto, el umbral de aviso con su cinco por ciento, el
orden con la moneda del último aviso primero, y el precio agrupado por miles o con dos decimales. El
endpoint `botInsights` añade el campo `cryptoquotes`; la sección «Crypto» se muestra en los cuatro
clientes. **Reutiliza `bdots_desk`** y no repite la tarjeta de integración.

## Barrido del buzón de Coucou (20 adiciones + UI en 4 clientes)

`bdots_inbox_sweep.rs` añade 13 helpers y métodos, 6 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/FileDropView.swift` de **Coucou**: la copia de un archivo soltado va a un buzón y
el buzón se barre. Dos reglas importan: el barrido guarda siete días y **mira también los archivos
ocultos**, porque un `.env` soltado es justo la copia que no debe quedarse; y la copia **envejece desde que
aterriza** y no desde la fecha del original, o un archivo viejo se barrería al instante. Incluye además el
caso de un archivo que ya vive en el buzón (se usa donde está), que una copia fallida deja la suelta en el
original, y la línea de tiempo de la animación (el barrido empieza a 1,3 s y la mascota vuelve a crecer a
los 3,1 s). El endpoint `botInsights` añade el campo `inboxsweep`; la sección «Inbox» se muestra en los
cuatro clientes. **Reutiliza `bdots_files::unique_name`** (nunca sobrescribe una copia anterior) y
`bdots_desk`; no repite el nombre libre.
## Suelta de archivos de Coucou (21 adiciones + UI en 4 clientes)

`bdots_clipboard_paste.rs` añade 15 helpers y métodos, 3 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/SessionDrop.swift` de **Coucou**: soltar un archivo sobre una sesión escribe su
ruta en el prompt de esa sesión, como haría un arrastre sobre el terminal. Da el pegado que **pide prestado
el portapapeles**: guarda lo que había, pone las rutas, pulsa ⌘V y devuelve el portapapeles —pero solo si
nadie puso algo nuevo mientras tanto, porque entonces eso es lo que la persona copió—. Sin el permiso de
Accesibilidad no se escribe nada y el texto se queda copiado, que es el aviso que la app muestra. Incluye
las razones del rechazo (sin archivos, sin sesión, sin permiso, en ese orden), el tope de diez archivos, y
las esperas (250 ms tras traer el terminal al frente, 800 ms antes de devolver el portapapeles). El
endpoint `botInsights` añade el campo `clipboardpaste`; la sección «File drop» se muestra en los cuatro
clientes. **Reutiliza `bdots_launch`** (destinos y hit-test) y `bdots_launch_script` (el escapado de rutas);
no repite ninguno de los dos.

## Barra de reproducción de Coucou (23 adiciones + UI en 4 clientes)

`bdots_now_playing_bar.rs` añade 16 helpers y métodos, 6 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/NowPlayingViews.swift` de **Coucou**: la barra fina bajo un tema. Da la fracción
donde se sienta el tirador —**la del dedo mientras arrastra**, no la del reproductor, que si no saltaría
atrás en cada tic—, la conversión de un puntero a fracción con ancho cero protegido, el segundo exacto al
que se busca al soltar, cuándo se puede buscar, las dos etiquetas de tiempo (que siguen al dedo), el grosor
que crece al pasar por encima, cuándo aparece el botón, y la barra de volumen con su icono sacado de la
tabla compartida. El endpoint `botInsights` añade el campo `nowplayingbar`; la sección «Now playing bar» se
muestra en los cuatro clientes. **Reutiliza `bdots_spotify`** (`format_time`, `volume_icon`);
no repite el formato del reloj ni el estado de Spotify.

## Cobros de Stripe de Coucou (23 adiciones + UI en 4 clientes)

`bdots_stripe_balance.rs` añade 14 helpers, 8 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/StripePoller.swift` de **Coucou**: el saldo y los últimos cargos de una cuenta de
cobros. Suma el saldo **por moneda** juntando lo disponible y lo pendiente (un cargo que acaba de entrar
cae en pendiente y debe verse ya), escribe cada importe con dos decimales y su símbolo cuando lo tiene,
distingue una clave secreta de una publicable (la de balance rechaza la publicable), traduce el fallo de
la API a algo que se puede arreglar (401, 403 con el prefijo correcto, sin conexión), y lleva la lista de
cargos: entra el nuevo arriba y solo quedan los tres últimos, con la descripción o el nombre del pagador o
el importe. El endpoint `botInsights` añade el campo `stripebalance`; la sección «Payments» se muestra en
los cuatro clientes. **Reutiliza `bdots_desk`** y no repite la tarjeta de integración de Stripe de
`bdots_integration_cards`; el sondeo y el Keychain quedan en la app.

## Notas de llamada de Coucou (27 adiciones + UI en 4 clientes)

`bdots_note_builder.rs` añade 15 helpers, 9 constantes y 3 tipos adaptados de
`NotchBuddy/Sources/App/NoteModels.swift` de **Coucou**: construir la transcripción de una llamada desde
las dos grabaciones — el micrófono eres tú, el sonido del Mac son los demás, separados por el diarizador.
Da a cada palabra la voz que habla en ese momento (o la más cercana, o el nombre de reserva), agrupa en
líneas por pausa y con tope de 40 s, quita el eco (una línea tuya cuyas palabras también están en la
grabación de los demás, en el mismo momento), reconoce qué voces son reales y cuáles son fragmentos de dos
palabras como «Yeah.» —dándolos a la voz más cercana en el tiempo—, nombra a los hablantes en el orden en
que hablan, calcula el reparto del habla y ordena el conjunto. El endpoint `botInsights` añade el campo
`notebuilder`; la sección «Call notes» se muestra en los cuatro clientes. **Reutiliza
`bdots_echo_filter::TimedWord`** y `bdots_flow_text::tokens`; la parte de huellas de voz (audio) queda
fuera, porque este módulo es puro.

## Instrucciones del teléfono de Coucou (21 adiciones + UI en 4 clientes)

`bdots_phone_instructions.rs` añade 14 helpers y métodos y 7 constantes adaptados de
`NotchBuddy/Sources/App/PhoneLink/InstructionRunner.swift` de **Coucou**: una instrucción escrita en el
teléfono continúa una conversación de Claude Code en el Mac. Da las seis rutas donde suele vivir `claude`
(la app no ve el PATH del shell), la caducidad de 10 minutos (una instrucción vieja se descarta, no se
ejecuta), el compás de sondeo —15 s como red de seguridad, 90 s mientras llegan pushes, y un push cuenta
como reciente durante media hora—, los argumentos con los que se reanuda el turno (`-p <texto> --resume
<sesión>`), las cuatro razones por las que una instrucción no corre (vieja, sin carpeta, sin sesión, sin
`claude`), y que la carpeta se toma **de lo que vio el Mac, nunca del teléfono**. Una píldora que salió a
la suya reanuda su propia sesión. El endpoint `botInsights` añade el campo `phoneinstructions`; la sección
«Phone instructions» se muestra en los cuatro clientes. **Reutiliza `bdots_desk`** y no repite la lectura
del chat del teléfono de `bdots_phone_chat_coucou` ni el registro de sesiones.

## Eventos de GitHub de Coucou (23 adiciones + UI en 4 clientes)

`bdots_pulse_events.rs` añade 14 helpers y métodos, 5 constantes y 4 tipos adaptados de
`NotchBuddy/Sources/App/GitHubPulse.swift` de **Coucou**: qué cambió entre dos sondeos de un perfil. Da la
lectura de los estados de comprobación y de revisión que manda la API, y sobre todo **cuándo avisar**: con
el mismo commit solo se avisa de un cambio real (de pendiente a pasado, o a fallado), y con un commit nuevo
solo si las comprobaciones ya terminaron —un push que aún corre se deja para el siguiente sondeo y no se
anuncia dos veces—. La rama principal avisa de un fallo y nunca de un verde, y una petición de revisión
solo cuenta la primera vez. Además: si hay algo corriendo (lo que pide sondeo más rápido), si el sondeo
está viejo (60 s), y las líneas y filas de la tarjeta. El endpoint `botInsights` añade el campo
`pulseevents`; la sección «GitHub pulse» se muestra en los cuatro clientes. **Reutiliza `bdots_github`**
(que formatea la alerta una vez existe el evento) y `bdots_desk`; no repite ninguno de los dos.

## Contribuciones de GitHub de Coucou (22 adiciones + UI en 4 clientes)

`bdots_contributions.rs` añade 16 helpers y métodos, 4 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/GitHubActivity.swift` de **Coucou**: el calendario de contribuciones de un perfil.
Da la lectura del GraphQL (una respuesta rota devuelve nada, nunca un calendario vacío), el nivel de cada
día según el nombre que manda GitHub, las últimas semanas y los últimos días con sus niveles **regradados
contra el día más activo de la ventana** (los de GitHub son cuartiles del año entero, así que una semana
tranquila se vería vacía), la escala 0–4 con redondeo hacia arriba, el día más activo, los días activos y
los callados, la racha más larga, el total contado día a día (que puede no coincidir con el del payload) y
las líneas y filas de la tarjeta. El endpoint `botInsights` añade el campo `contributions`; la sección
«Contributions» se muestra en los cuatro clientes. **Reutiliza `bdots_github`** (que valida la forma del
payload y los colores por nivel) y `bdots_desk`; no repite ninguno de los dos.

## Archivo de ajustes de Claude de Coucou (21 adiciones + UI en 4 clientes)

`bdots_settings_file.rs` añade 15 helpers y métodos, 5 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/ClaudeSettingsFile.swift` de **Coucou**: reescribir un archivo de ajustes que la
app no posee (`~/.claude/settings.json`) sin perder nunca lo que puso otro. Da la lectura en sus cuatro
casos (ausente, solo espacios —objeto vacío con sus bytes—, objeto válido, ilegible: **no saber qué hay no
es lo mismo que estar vacío**), la forma de `hooks` que nunca se sustituye si es de otro tipo, los grupos
declarados por evento y su cuenta, la regla de que solo se escribe si el archivo sigue teniendo **exactamente
los bytes que se mostraron** (otra herramienta o el editor de la persona y no se toca nada), el nombre del
respaldo con marca de tiempo y sufijo numérico para no perder dos en el mismo segundo, el temporal junto al
destino para que un fallo deje el original entero, y los permisos que se conservan. El endpoint
`botInsights` añade el campo `settingsfile`; la sección «Settings file» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite `bdots_backup_file` (el formato cifrado de las copias de un bot).

## Arranque de sesión de Coucou (22 adiciones + UI en 4 clientes)

`bdots_launch_script.rs` añade 13 helpers, 8 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/LaunchScript.swift` de **Coucou**: cómo se lanza una sesión nueva de Claude Code
desde el notch. Da el script `.command` que se borra solo, entra en el proyecto, exporta el prompt en una
variable de entorno (nunca pegado en la línea de comandos) y arranca `claude` en el shell de inicio de la
persona, con el entrecomillado del shell resuelto (`'it'\''s'`); cómo cada terminal lo ejecuta (Terminal e
iTerm reciben el archivo; Ghostty, Alacritty y Kitty lo arrancan con argumentos; WezTerm con `start --`);
cuál elegir (el de la última sesión si puede, el primero encendido que pueda, si no Terminal); y cómo se
escriben las rutas de los archivos soltados sobre el prompt (barra invertida ante espacios y caracteres
del shell, luego un espacio). El endpoint `botInsights` añade el campo `launchscript`; la sección «Session
launch» se muestra en los cuatro clientes. **Reutiliza `bdots_launch`** (lista de proyectos y layout del
drop) y `bdots_claude_host` (qué terminales existen); no repite ninguno de los dos.

## Equipo de la sesión de Coucou (20 adiciones + UI en 4 clientes)

`bdots_claude_host.rs` añade 13 helpers y métodos, 6 constantes y 1 tipo adaptados de dos archivos de
**Coucou**: `App/ClaudeHost.swift` y `App/ClaudeHookDetection.swift`. Da el terminal donde corre una sesión
de Claude Code a partir del bundle id o del `TERM_PROGRAM` (14 terminales y aplicaciones de agente, con el
bundle id mandando: cmux dice `TERM_PROGRAM=ghostty` y su id propio es el que decide), el nombre que una
persona lee, la píldora donde aterriza (la del editor cuando la sesión no corre en un terminal, la de
Claude Code cuando sí), si es un terminal que se puede traer al frente, si sus tarjetas se muestran en el
notch (apagado por defecto), y si un `~/.claude/settings.json` ya enruta sus hooks aquí, con cuántos. El
endpoint `botInsights` añade el campo `claudehost`; la sección «Session host» se muestra en los cuatro
clientes. **Reutiliza `bdots_desk`** y no repite el registro de sesiones de `bdots_pill_sessions`, que dice
quién está detrás de cada píldora, no en qué aplicación corre.

## Racha de trabajo y reseña de Coucou (26 adiciones + UI en 4 clientes)

`bdots_work_streak.rs` añade 15 helpers y métodos, 9 constantes y 2 tipos adaptados de dos archivos de
**Coucou**: `App/WorkStreak.swift` y `CoucouKit/ReviewPolicy.swift`. Da la racha de trabajo — cuándo
empieza, qué cuenta como pausa (20 min sin actividad de los agentes **o** lejos del teclado), cuánto lleva
corriendo, y la somnolencia en dos pasos (fresco, somnoliento a las 2 h, muy somnoliento a las 3 h) que
alimenta el ánimo del personaje — y la política de reseña: ocho buenos momentos en el Mac o cinco en el
teléfono, nunca en los primeros tres días, una sola vez por versión, y el contador que vuelve a cero tras
pedirla. El endpoint `botInsights` añade el campo `workstreak`; la sección «Work stretch» se muestra en
los cuatro clientes. **Reutiliza `bdots_desk`** y no repite las rachas por días de `bdots_week` ni
`bdots_flow_text`, que cuentan días de actividad, no horas seguidas.

## Atajos de macOS de Coucou (32 adiciones + UI en 4 clientes)

`bdots_shortcut_specs.rs` añade 18 helpers y métodos, 13 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/ShortcutLogic.swift` de **Coucou**: un atajo tal como lo guarda macOS. Da los
cuatro bits de modificador con sus valores reales de `NSEvent`, la máscara de todos juntos, los dos
combos que usa casi toda la app (⌘⇧ y ⌃⌥), la conversión a la máscara Carbon con la que el sistema
registra el atajo, el glifo con que se lee («⌃⌥T», en el orden del Mac), la tabla de los 14 atajos con su
código virtual y su combinación por defecto, los cinco que una build de App Store deja fuera, los dos que
empiezan apagados (el de la isla y el de hablar), dónde se guarda cada uno en las preferencias (la isla
conserva sus claves antiguas), y los 43 nombres de tecla. Detecta choques reutilizando
`bdots_shortcuts_coucou::duplicates`. El endpoint `botInsights` añade el campo `shortcutspecs`; la
sección «Shortcut keys» se muestra en los cuatro clientes. **Reutiliza `bdots_shortcuts_coucou`** (texto de
aceleradores, choques y navegación) y `bdots_desk`; no repite ninguna de las dos cosas.

## Cola de permisos de Coucou (30 adiciones + UI en 4 clientes)

`bdots_approval_queue.rs` añade 24 helpers y métodos, 4 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/ApprovalQueue.swift` de **Coucou**: las peticiones de permiso que esperan una
decisión. Da la cola FIFO (la primera es la que muestra la tarjeta), el cupo de cinco con su rechazo al
llenarse, la posición de cada petición, si la cola mezcla sesiones o agentes, la petición más antigua por
píldora, la píldora donde se muestra (la de la sesión que salió a una propia), los 115 s de espera con las
caducadas y el tiempo que queda, y sobre todo **qué evento posterior la deja sin efecto**: un
`PostToolUse` solo anula la petición de la misma sesión y agente con el mismo tool y la misma entrada
(para que una decisión llegue siempre a quien preguntó), y un `Stop`, `SessionEnd` o `Interrupt` anula
todas las de esa sesión. El endpoint `botInsights` añade el campo `approvalqueue`; la sección
«Permissions» se muestra en los cuatro clientes. **No duplica `bdots_approvals`**, que pinta las líneas de
la tarjeta; este lleva la cola detrás.

## Cola de preguntas de Coucou (29 adiciones + UI en 4 clientes)

`bdots_question_queue.rs` añade 23 helpers y métodos, 3 constantes y 3 tipos adaptados de
`NotchBuddy/Sources/App/QuestionQueue.swift` de **Coucou**: las preguntas que esperan respuesta, una por
sesión detrás de una píldora. Da la cola FIFO (la primera es la que muestra la tarjeta), el cupo de cinco
con su rechazo al llenarse, el reparto de registros por píldora (el primero es la píldora misma, los demás
«píldora#q2», «píldora#q3»; una sesión que salió a su propia píldora usa la de esa), el reemplazo por
sesión (una pregunta nueva ocupa el sitio y el registro de la anterior, y la anterior vuelve para que su
terminal reciba respuesta), la píldora donde se muestra, los 120 s de espera con sus preguntas caducadas
y el tiempo que queda, y las líneas y filas de la tarjeta. El endpoint `botInsights` añade el campo
`questionqueue`; la sección «Waiting answers» se muestra en los cuatro clientes. **No duplica
`bdots_agent_input`**: aquel lee el contenido de la pregunta, este lleva la cola de las pendientes.

## Cápsula de subtítulos de Coucou (30 adiciones + UI en 4 clientes)

`bdots_caption_box.rs` añade 19 helpers puros y 11 constantes adaptados de
`NotchBuddy/Sources/App/Voice/VoiceCaptionManager.swift` de **Coucou**: la cápsula que cuelga bajo la isla
mientras una persona habla. Da el ancho del panel y el de su columna de texto (sin los márgenes ni el
hueco del chevrón), el alto de la respuesta partida en líneas, el doblez a dos líneas, el despliegue
hasta un tope de 250 pt con su scroll, cuándo aparece el chevrón y cómo gira, las dos líneas (lo que oye,
en vivo o el marcador; y la respuesta, vacía mientras el micrófono está abierto), si la cápsula se ve, a
qué altura cuelga del notch o de la isla abierta, cuándo se oculta sola (2 s tras terminar) y el alto
total para lo que contiene. El endpoint `botInsights` añade el campo `captionbox`; la sección «Caption»
se muestra en los cuatro clientes. **No duplica `bdots_flow_text` ni `bdots_voice_text`**: esto mide la
caja, no el texto que dice.

## Vocabulario de voz de Coucou (22 adiciones + UI en 4 clientes)

`bdots_voice_intents.rs` añade 16 helpers puros, 5 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/Voice/VoiceIntent.swift` de **Coucou**: en qué se convierte un comando hablado.
Da las 22 intenciones (reproducir, pausar, siguiente, subir el volumen, añadir una píldora, varias,
reemplazar, dejar solo, preguntar, abrir una app, buscar en la web…), el destino de música, los tres
resultados de la tarjeta, las seis preguntas de seguimiento y los cuatro pasos del correo guiado; dice
cuántos argumentos quiere cada intención (con la reproducción que no nombra app como caso válido), si un
comando quedó completo, cuáles se pueden deshacer y con qué, qué pregunta deja abierta (y que solo se
repite una vez), cómo avanza el correo paso a paso y cómo se lee un resultado. El endpoint `botInsights`
añade el campo `voiceintents`; la sección «Voice commands» se muestra en los cuatro clientes. **Reutiliza
`bdots_voice_followup`** (el contexto de seguimiento) y `bdots_entity_resolve` (el nombre hablado); no
repite ninguno de los dos.

## Nombres hablados de Coucou (20 adiciones + UI en 4 clientes)

`bdots_entity_resolve.rs` añade 15 helpers puros, 3 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/Voice/EntityResolver.swift` de **Coucou**: convertir lo que una persona dice en
una de sus píldoras. Da la tabla de 52 alias que el reconocimiento de voz escribe mal («gitub», «vee s
code», «cal»), la normalización de un nombre sin mayúsculas ni acentos, la distancia de Levenshtein por
caracteres, la tolerancia según la longitud (una edición para una consulta corta, dos para el resto), y
la resolución en orden: alias → nombre exacto → palabra del nombre → nombre cercano, negándose cuando dos
píldoras encajan igual (ambigua). Incluye además la lectura exacta sin el paso difuso, los nombres
cercanos ordenados, y las líneas y filas de la tarjeta. El endpoint `botInsights` añade el campo
`entityresolve`; la sección «Name matching» se muestra en los cuatro clientes. **No duplica
`bdots_voice_followup::resolve_target`**, que solo compara por subcadena; este añade el alias, la palabra
completa y la distancia con desambiguación.

## Historial de transcripciones de Coucou (21 adiciones + UI en 4 clientes)

`bdots_transcript_log.rs` añade 16 helpers puros, 3 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/Voice/VoiceTranscriptHistory.swift` de **Coucou**: las últimas veinte cosas que oyó
el micrófono en una sesión de voz, en memoria y nunca en disco. Da el búfer circular (la más nueva
primero, la más vieja cae), el origen de cada una (analizador, contexto de seguimiento, cerebro, varias
acciones, respuesta, ruido ignorado o frase que cierra la conversación) con su etiqueta, si un origen
existe y el respaldo a «ignored», la limpieza del texto, si merece guardarse (no es solo puntuación),
la entrada más nueva, cuánto hace que se oyó («just now», «3 min ago»), la última de un origen, el conteo
por origen, el más común, el recorte para la lista y la exportación a texto («[tiempo] [origen]
transcripción → intención»). El endpoint `botInsights` añade el campo `transcriptlog`; la sección
«Transcripts» se muestra en los cuatro clientes. **Reutiliza `bdots_localfmt::ms_to_iso`** para la marca
de tiempo y `bdots_desk` para los conteos; no repite el historial de dictado de `bdots_dictation_stats`.

## Detector de voz por energía de Coucou (20 adiciones + UI en 4 clientes)

`bdots_energy_vad.rs` añade 12 helpers puros, 6 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/Voice/EnergyVAD.swift` de **Coucou**: cuándo empieza y acaba el habla en el
micrófono por energía, para que el reconocimiento pare en el silencio en vez de correr sobre ruido. Da la
calibración rápida del ruido de la sala (medio segundo sin disparar), la deriva lenta del piso después, el
arranque cuando la potencia supera 8× el piso, el cierre tras 35 marcos de silencio (2× por debajo), el
techo de 30 s que fuerza el final y convierte una racha ruidosa en el nuevo ambiente, el reinicio que
conserva el piso aprendido, y el reescalado a cualquier ritmo de búfer manteniendo las mismas duraciones
y el mismo suavizado por segundo (macOS entrega búferes de 100 ms). El endpoint `botInsights` añade el
campo `energyvad`; la sección «Voice activity» se muestra en los cuatro clientes. **Reutiliza
`bdots_echo_filter`** (que mide la energía del eco con los mismos marcos) y no repite su análisis.

## Frase de activación de Coucou (21 adiciones + UI en 4 clientes)

`bdots_wake_phrase.rs` añade 15 helpers puros, 5 constantes y 1 tipo adaptados de
`NotchBuddy/Sources/App/Voice/WakePhrase.swift` de **Coucou**: encontrar la frase que despierta al
asistente en una transcripción y quedarse con el comando que la sigue. Da la normalización por palabra
(minúsculas, sin puntuación) que pliega las variantes que escribe el reconocimiento de voz («cuckoo»,
«kuku», «kucou» → «coucou»; «okay», «o.k» → «ok»), la normalización de una transcripción entera, las
cuatro formas de la frase («ok coucou», «ok cou cou», «hey coucou», «hey cou cou»), la búsqueda por
palabra completa en cualquier punto, el comando tras la **última** aparición con su mayúsculas y
puntuación originales y sin la puntuación inicial, si hay frase, dónde empieza el comando, cuántas veces
se oyó, las lecturas de la tarjeta y sus filas. El endpoint `botInsights` añade el campo `wakephrase`;
la sección «Wake phrase» se muestra en los cuatro clientes. **Reutiliza `bdots_desk`** y no repite la
política de fin de turno de `bdots_turn_end`.

## Fin de turno de voz de Coucou (21 adiciones + UI en 4 clientes)

`bdots_turn_end.rs` añade 15 helpers puros y 6 constantes adaptados de
`NotchBuddy/Sources/App/Voice/TurnEndPolicy.swift` de **Coucou**: cuánto silencio cierra un comando
hablado. Da el silencio base (1,6 s), el extendido (2,6 s) cuando la última palabra deja la frase abierta
(«y», «para», «añade»…, 64 palabras en francés e inglés), el de una respuesta que Coucou pidió en texto
libre (3,2 s, porque una pausa de dos segundos no debe cortar a nadie), el techo de 15 s por turno, la
frase de cierre de la conversación («merci», «that's all», «stop», 14 variantes) con su normalización
(apóstrofos, signos, espacios), la última palabra, el conteo de palabras y la línea y las filas de la
tarjeta. El endpoint `botInsights` añade el campo `turnend`; la sección «Turn end» se muestra en los
cuatro clientes. No duplica `bdots_dictation_keys` (los atajos de la tecla) ni `bdots_flow_text`.

## Tablero de sesiones de Coucou (30 adiciones + UI en 4 clientes)

`bdots_session_board.rs` añade 18 helpers puros, 9 constantes y 3 tipos adaptados de
`NotchBuddy/Sources/App/SessionBoard.swift` de **Coucou**: qué muestra una píldora cuando un cliente
corre varias sesiones a la vez. Da la urgencia de cada sesión (espera tu respuesta, turno que acaba de
fallar, turno que acaba de terminar, trabajo en curso, final antiguo, inactiva), qué sesión muestra la
píldora (la más urgente y, a igualdad, la activa más tarde), cuánto la retiene antes de que otra igual de
urgente la sustituya, cuándo una sesión que empieza a esperar sale a una píldora propia («píldora#2»,
con el primer número libre) y cuándo vuelve (deja de esperar y ha estado fuera lo suficiente, o no queda
nadie dentro), si un hermano lleva horas callado (no fuerza la salida), los pasos con su tope de 20, y el
relleno de los cuatro huecos junto a la píldora enfocada (una espera toma el sitio de la última inactiva,
luego de la última terminada, y las que sobran se juntan en un «+N»). El endpoint `botInsights` añade el
campo `sessionboard`; la sección «Session board» se muestra en los cuatro clientes. **Reutiliza
`bdots_desk`** y no repite la pertenencia de `bdots_pill_sessions`.

## Protocolo de emparejamiento de Coucou (30 adiciones + UI en 4 clientes)

`bdots_link_protocol.rs` añade 16 helpers puros y 14 constantes adaptados de
`NotchBuddy/Sources/App/AndroidLink/AndroidLinkProtocol.swift` de **Coucou**: el lado del emparejamiento
de un enlace con el teléfono. Da el token que es el secreto compartido (16 a 128 caracteres de
`[A-Za-z0-9_-]`, y uno nuevo de 32 símbolos a partir de bytes aleatorios), la codificación de un enlace
(RFC 3986, solo `:` se salva además de los no reservados), el enlace de emparejamiento que lleva un QR, el
id corto del certificado (16 hex) y el registro de descubrimiento que solo publica `v` y `fp`, el nombre
del equipo recortado a 48, si una dirección IPv4/IPv6 es local (privada, loopback, enlace local), el
nombre del proyecto sin ruta, el corte de texto y de pasos, y las filas y líneas de la tarjeta. Los bytes
deben coincidir con los de Rust y Kotlin porque el teléfono no distingue un Mac de un PC. El endpoint
`botInsights` añade el campo `linkprotocol`; la sección «Pairing» se muestra en los cuatro clientes.
**Reutiliza `bdots_launch`** (el último segmento de una ruta) y `bdots_desk`; no repite el enlace ni los
permisos de `bdots_link_admission`.

## Cupos del enlace de Coucou (21 adiciones + UI en 4 clientes)

`bdots_link_admission.rs` añade 13 helpers puros, 6 constantes y 2 tipos adaptados de
`NotchBuddy/Sources/App/AndroidLink/AndroidLinkAdmission.swift` de **Coucou** (los mismos números que su
`admission.rs` en Rust): quién puede abrir un enlace antes de decir quién es. Una dirección aguanta dos
conexiones que aún no han saludado, los extraños (direcciones que nunca se autenticaron) comparten cuatro
de esos cupos, una dirección que se autenticó antes se recuerda (ocho, solo en memoria) y sale del grupo
de extraños, y cuando el grupo se aprieta el saludo tiene tres segundos en vez de diez. Da el cupo por
dirección, el motivo del rechazo, la presión del enlace («free»/«tight»/«full»), cuándo se aprieta, los
cupos libres en total y por extraños o por dirección, y las filas y líneas de la tarjeta. El endpoint
`botInsights` añade el campo `linkadmission`; la sección «Link slots» se muestra en los cuatro clientes.
**Reutiliza `bdots_desk`** y no repite los permisos de `bdots_pair_grants`.

## Elección de voz de Coucou (20 adiciones + UI en 4 clientes)

`bdots_voice_pick.rs` añade 15 helpers puros y 5 constantes adaptados de
`NotchBuddy/Sources/App/Voice/VoiceGenderNames.swift` y `VoiceSpeaker.swift` de **Coucou**: qué voz del
sistema habla. Da el género cuando macOS no lo dice (por su identificador «siri_female_en-US» o por su
primer nombre, sin acentos ni mayúsculas, con 45 nombres femeninos y 31 masculinos), qué voces se pueden
usar (nunca las de novedad ni la voz personal), si una voz habla un idioma («en» toma «en-US»), el rango
de calidad (premium sobre enhanced sobre la de serie), la mejor voz para un idioma y un género (calidad
primero, luego la misma región, el otro género si no hay del elegido), cómo se lee en Ajustes («Ava
(Premium)»), cuántas hay de un género, si un cambio de género aún encuentra voz, y las líneas y filas de
la tarjeta. El endpoint `botInsights` añade el campo `voicepick`; la sección «Voice» se muestra en los
cuatro clientes. **Reutiliza `bdots_voice_text`** (las palabras que dice) y `bdots_desk`; no repite la
conversión de números a texto.

## Píldora del temporizador de Coucou (21 adiciones + UI en 4 clientes)

`bdots_focus_display.rs` añade 18 helpers puros y 3 constantes adaptados de
`NotchBuddy/Sources/App/CoucoudoroController.swift` de **Coucou**: lo que la cuenta atrás dice en su
píldora. Da la frase de cada cambio de fase («Focus · Rest»), cuánto dura el aviso, si sigue fresco, lo
que queda, el texto de la píldora (aviso, reloj o nombre), la pintura que deja una pausa y la de una
reanudación, si un cambio de ajustes obliga a un tic (solo mientras corre y no está pausado), si toca
sondeo, cuándo debe dispararse el único temporizador (justo tras el plazo), el estado tras terminar, el
porcentaje transcurrido, cuándo apagarse (píldora oculta o tiempo agotado en pausa), la línea de la
pausa, y las líneas y filas de la tarjeta. El endpoint `botInsights` añade el campo `focusdisplay`; la
sección «Focus pill» se muestra en los cuatro clientes. **Reutiliza `bdots_focus_clock`** (el motor);
no repite el reloj ni las fases.

## Esquinas de la isla de Coucou (29 adiciones + UI en 4 clientes)

`bdots_island_placement.rs` añade 17 helpers puros y 12 constantes adaptados de
`NotchBuddy/Sources/App/IslandPlacement.swift` de **Coucou**: dónde vive la isla, en el notch o en una de
las cuatro esquinas, y la geometría de una isla de esquina. Da cuáles son esquina, izquierda, derecha o
inferior, el centro del círculo de Mochis cerca de su esquina y el de Mochi tirado hacia él, los centro
de las píldoras que salen de la baldosa (hacia dentro a lo largo del borde) y el rectángulo que las
contiene, los puntos del cuarto de círculo de los demás Mochis, el origen del panel en la pantalla, el
rectángulo de la isla dentro del panel, el de la baldosa que muestra un arrastre, y adónde manda un
soltado (una esquina cerca de una, el notch cerca del centro de arriba). Incluye la etiqueta, la línea y
el estado de la tarjeta. El endpoint `botInsights` añade el campo `islandplacement`; la sección «Island
corner» se muestra en los cuatro clientes. **Reutiliza `bdots_island_layout`** (los tamaños de las
vistas) y `bdots_desk`; no duplica esas medidas.

## Clasificación de correo de Coucou (20 adiciones + UI en 4 clientes)

`bdots_mail_triage.rs` añade 15 helpers puros y 5 constantes adaptados de
`NotchBuddy/Sources/App/MailTriage.swift` de **Coucou**: las reglas, las palabras vetadas y los VIP con
que se ordena el correo, y la búsqueda de su píldora. Da la normalización sin mayúsculas ni acentos,
la búsqueda como palabra completa («sale» no está en «salesforce», y una dirección se busca como texto
plano), la dirección sola de «Nombre <dirección>», cada condición (remitente, dominio, asunto, texto,
cuenta), el VIP que nombra un mensaje (dirección entera o dominio), la primera palabra vetada, si hace
falta leer el texto para decidir, la decisión con su orden (VIP primero y nunca movido, luego vetadas,
luego las reglas), cómo la lee una persona, la etiqueta de cada acción, el análisis de la consulta
(`de:`/`from:`, `objet:`/`subject:` con comillas), si un mensaje pasa la consulta y el filtro rápido
(sin leer, marcado, hoy), y las líneas y filas de la tarjeta. El endpoint `botInsights` añade el campo
`mailtriage`; la sección «Mail triage» se muestra en los cuatro clientes. Reutiliza
`bdots_agent_input` y `bdots_desk`.

## Filtro de eco de Coucou (22 adiciones + UI en 4 clientes)

`bdots_echo_filter.rs` añade 12 helpers puros y 10 constantes adaptados de
`NotchBuddy/Sources/App/NoteEcho.swift` de **Coucou**: sin auriculares, la voz de los demás sale por los
altavoces y vuelve al micrófono, que la transcribe como tuya. Da el nivel RMS por tramos de 20 ms y los
percentiles, la correlación de Pearson, el umbral bajo el cual el Mac no suena, el análisis de cómo
llega su sonido al micrófono (el retardo donde mejor se sigue y la fuerza del eco, con `None` cuando
sonó poco para saberlo), si un tramo es solo eco, qué palabras son de los altavoces (con suavizado de
una palabra suelta entre dos del otro tipo), la lista sin el eco y el recuento, la misma desde las
muestras crudas, y la línea y el estado de la tarjeta. El endpoint `botInsights` añade el campo
`echofilter`; la sección «Echo filter» se muestra en los cuatro clientes. Reutiliza `bdots_desk`;
**no abre ningún dispositivo**: es aritmética sobre niveles.

## Dictado multilingüe de Coucou (22 adiciones + UI en 4 clientes)

`bdots_dictation_lanes.rs` añade 17 helpers puros y 5 constantes adaptados de
`NotchBuddy/Sources/App/AnalyzerDictation.swift` de **Coucou**: el dictado que escucha en varios idiomas
a la vez y se queda con el que tuvo más confianza. Da la unión de dos tramos de habla (un espacio, nunca
dos), la confianza media de las palabras, los idiomas a escuchar (el elegido o el juego automático), si
el Mac puede escucharlos todos (soportados e instalados), qué idioma ofrece el reconocedor para uno
pedido, el idioma con más confianza de los que oyeron algo, lo que devuelve terminar (texto, idioma,
confianza y si se eligió entre varios), la proporción de remuestreo y la capacidad de un búfer
convertido, las lenguas que aun habría que instalar y el texto de reserva cuando el mejor no oyó nada.
El endpoint `botInsights` añade el campo `dictationlanes`; la sección «Dictation languages» se muestra en
los cuatro clientes. Reutiliza `bdots_agent_input` y `bdots_desk`.

## Estadísticas de dictado de Coucou (17 adiciones + UI en 4 clientes)

`bdots_dictation_stats.rs` añade 14 helpers puros y 3 constantes adaptados de
`NotchBuddy/Sources/App/FlowHubInsights.swift` de **Coucou**: los periodos de la página de estadísticas
de dictado (semana, mes o todo) y cómo se leen sus totales y sus barras por app. Da los días de un
periodo (7, 30 o todos), dónde empieza en una serie que termina hoy, la porción de la serie que cubre,
su etiqueta, el siguiente periodo en el orden del selector, si un periodo es de los nuestros, los
totales de un conjunto de dictados (palabras, segundos, cuántos), una duración en palabras («18 min»,
«3 h 52»), las barras por app ordenadas con su porcentaje, la app con más palabras, cuántas apps hubo,
la línea del periodo y el estado de la tarjeta. El endpoint `botInsights` añade el campo
`dictationstats`; la sección «Dictation stats» se muestra en los cuatro clientes. **Reutiliza
`bdots_week`** (la serie de días), `bdots_flow_text` (los minutos ahorrados), `bdots_desk` y
`bdots_agent_input`.

## Sesiones por tarjeta de Coucou (22 adiciones + UI en 4 clientes)

`bdots_pill_sessions.rs` añade 16 helpers puros y 6 constantes adaptados de
`NotchBuddy/Sources/App/PillSessionRegistry.swift` de **Coucou**: las sesiones de agente que viven tras
una sola tarjeta. Dos `claude` en dos proyectos caen en la misma tarjeta, y sin un registro por sesión
la primera que termina borraba la tarjeta y los diffs que la segunda seguía llenando. Da el registro con
su barrido de silencio (12 h sin oírla, una sesión se va; 30 min sin eventos mid-turn, su `Stop` se
perdió y deja de contar como trabajando), la nota de una sesión con sus datos sin borrar los que ya
sabía, el fin de turno y el fin de sesión con su alcance (`pill` solo cuando era la última viva, para
que la tarjeta sobreviva al cierre de una hermana), quién es dueño del nombre y el directorio (la más
antigua mid-turn, si no la que trabajó al final, si no la más antigua viva), qué muestra cada sesión, y
los recuentos de vivas y trabajando. Incluye de qué cliente viene la tarjeta (bundle id, `term_program`
o agente, nunca la sesión) y la línea del estado. El endpoint `botInsights` añade el campo `pillsessions`;
la sección «Card sessions» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y
`bdots_agent_input`.

## Tecla de dictado de Coucou (29 adiciones + UI en 4 clientes)

`bdots_dictation_keys.rs` añade 16 helpers puros y 13 constantes adaptados de
`NotchBuddy/Sources/App/FlowKeyLogic.swift` de **Coucou**: la lógica de una tecla de pulsar-para-hablar.
Da la máquina de estados (mantener y soltar para pegar, dos toques para manos libres, un toque si el
ajuste lo permite), el umbral de pulsación (0,30 s) y la ventana del doble toque (0,40 s), la pulsación
que abre el micrófono, el soltar que termina o espera, la otra tecla que cancela un atajo, Esc, el tic
que descarta un toque sin segundo, el bloqueo desde el botón del micrófono y el reinicio; el atajo
personalizado que se mantiene como una tecla (baja cuando están todas sus teclas y sube al soltar una),
las teclas perdidas sin soltar (un campo de contraseña las oculta), cuándo se traga una pulsación para
que no llegue a la app, qué modificadores son reales (Mayús solo pone mayúscula), qué atajos no se
permiten (demasiadas teclas, tecla prohibida, sin modificador, modificador solo) y el bit de cada
modificador en los eventos; y las bandas de frecuencia del medidor (9 bandas de 90 Hz a 7 kHz, sus bins
de FFT sin solaparse, y el nivel en dB llevado a 0–1). El endpoint `botInsights` añade el campo
`dictationkeys`; la sección «Dictation key» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Reloj de concentración de Coucou (21 adiciones + UI en 4 clientes)

`bdots_focus_clock.rs` añade 15 helpers puros y 6 constantes adaptados de
`NotchBuddy/Sources/App/CoucoudoroEngine.swift` de **Coucou**: una cuenta atrás de trabajo y descanso
anclada a un plazo, para que un tic tardío no estire la sesión. Da los largos saneados (menos de un
segundo sube a uno), el arranque de una fase de trabajo, la parada, la pausa (congela lo que queda y
borra el plazo), la reanudación, lo que resta (nunca negativo, `None` en reposo), el tic que avanza de
fase sin repetir las que un Mac dormido se perdió: solo la fase que contiene el momento, con el plazo en
el horario original y no `ahora` más un largo; el reloj legible (`25:00`, y las horas de más de 99
minutos sin cero), los minutos acotados a 1–60, la configuración con sus valores por defecto de 25 y 5
minutos, la etiqueta y el color de la fase, la línea y el estado de la tarjeta. El endpoint
`botInsights` añade el campo `focusclock`; la sección «Focus clock» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Versión de la app de Coucou (20 adiciones + UI en 4 clientes)

`bdots_release_pick.rs` añade 12 helpers puros y 8 constantes adaptados de
`NotchBuddy/Sources/App/MacUpdate.swift` de **Coucou**: cuál de las releases de GitHub es la de este
Mac, si es más nueva y qué decir de ella. Da la versión de una etiqueta (`v0.5.1` sí; `windows-v0.5.0`
y `linux-latest` no), la comparación numérica (`0.10.0` > `0.9.3`), el titular del primer punto de
«## What's new» (su parte en negrita, o el punto recortado), la release más nueva saltando borradores,
prereleases y las que no traen el zip de Mac, los hosts permitidos (solo `github.com`, su API y
`*.githubusercontent.com`), cuándo la app puede reemplazarse a sí misma (solo desde `/Applications` o
`~/Applications`), cuándo toca mirar otra vez, cuándo anunciar (más nueva y sin un «más tarde» reciente),
cuándo mostrar la pista, si el zip trae la app anunciada (bundle id y versión) y la línea del estado.
El endpoint `botInsights` añade el campo `releasepick`; la sección «App release» se muestra en los
cuatro clientes. **Reutiliza `bdots_app_update::compare_versions`**, `bdots_agent_input` y
`bdots_desk`.

## Seguimientos de voz de Coucou (21 adiciones + UI en 4 clientes)

`bdots_voice_followup.rs` añade 16 helpers puros y 5 constantes adaptados de
`NotchBuddy/Sources/App/Voice/ConversationContext.swift` de **Coucou**: el último comando, para resolver
un seguimiento relativo. Da el verbo y el objetivo de un comando (`pill_add:vercel`), cómo se escribe,
cuáles se recuerdan (`pill_add`, `music_play`, `volume_up`…), qué se guarda tras un turno, las palabras
de una frase, el objetivo de un «lo mismo con otro» (`et X aussi`, `aussi X`, `X aussi`, `pareil pour
X`, `same for X`…), las frases que deshacen (`remets la`, `undo`, `annule ca`…), el comando inverso
(con `music_pause` sin objetivo y los añadidos múltiples simplificados a uno), el objetivo que existe
(exacto o por coincidencia parcial), la repetición en otro objetivo, y la línea y la tarjeta del estado.
El endpoint `botInsights` añade el campo `voicefollow`; la sección «Voice follow-ups» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Dictado de Coucou: palabras y números (23 adiciones + UI en 4 clientes)

`bdots_flow_text.rs` añade 18 helpers puros y 5 constantes adaptados de
`NotchBuddy/Sources/App/FlowText.swift` de **Coucou**: lo que un dictado hace a las palabras antes de
pegarlas, y los números de su página de estadísticas. Da las palabras y números de una frase, si una
palabra puede corregirse (dos letras mínimo, sin `C++`), las apariciones de una frase como palabras
completas (ignorando mayúsculas y lo que separa sus palabras: «rendez vous» encuentra «Rendez-vous»,
pero «art» no está en «partir»), su reemplazo conservando los separadores, la marca con la que un
snippet se aparta mientras corre el resto, la preparación completa (snippets primero, luego
reemplazos, luego el diccionario), el remate de las marcas, si una reescritura las respetó, el flujo
entero, el recuento de palabras, la velocidad en palabras por minuto y los minutos ahorrados, la racha
de días, la clave de un día, el número corto (`36.8K`) y la línea de una fila. El endpoint
`botInsights` añade el campo `dictationflow`; la sección «Dictation flow» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Valores por defecto del bot de AppuBot (22 adiciones + UI en 4 clientes)

`bdots_global_defaults.rs` añade 17 helpers puros y 5 constantes adaptados de
`apps/desktop/src/main/core/services/globalDefaults.ts` de **AppuBot** (Apache 2.0): qué toma un bot de
los ajustes y qué es suyo. Da las claves que puede seguir (`model`, `mode`) y los campos que cubre cada
una, el texto de un campo sea cadena o booleano, si el modelo del bot es el de los ajustes (agente,
modelo, esfuerzo, modo rápido y sin opciones propias), si sus permisos son el nivel de los ajustes, qué
sigue un bot guardado sin `follows` (cada valor que ya era el de los ajustes, sin cambiar nada), el parche
con los valores de los ajustes para un bot, el modo que un agente ofrece (el pedido si existe, si no
`ask`), qué sigue tras un cambio a mano (lo vuelto a pedir se sigue; lo que el parche pone distinto pasa a
ser suyo; una clave de una versión nueva se conserva), las claves que se recuperan al pedirlas, la línea
que lee una fila, y los campos que un cambio dejaría en manos del bot. El endpoint `botInsights` añade el
campo `globaldefaults`; la sección «Global defaults» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`.

## Catálogo de modelos de AppuBot (23 adiciones + UI en 4 clientes)

`bdots_model_catalog.rs` añade 17 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/modelCatalog.ts` de **AppuBot** (Apache 2.0): el catálogo de modelos
de cada agente. Da el agente base de un id (antes del sufijo de cuenta), cuáles toman sus opciones de un
catálogo propio, si los niveles guardados siguen sirviendo para la versión de hoy (una nueva los lee
otra vez), si el catálogo hay que leerlo de nuevo (caducado o de otra versión, con `force`), si una
respuesta merece guardarse (sin modelos no es respuesta), la ruta que se manda a la sesión para un
modelo, la fila de un modelo con sus niveles y su nivel por defecto, si lo que reportó una sesión enseña
algo nuevo, cuántos lotes cuesta una lectura, si se llegó a todos los niveles y cuándo reintentar, el
estado que ve un selector, el modelo con el que empieza un chat, los modelos que lista (catálogo o los
conocidos) y los niveles de reserva, y la línea con la antigüedad de la lectura. El endpoint
`botInsights` añade el campo `modelcatalog`; la sección «Model catalog» se muestra en los cuatro
clientes. **Reutiliza `bdots_connstate::is_stale`**, `bdots_agent_input` y `bdots_desk`.

## Vectores de memoria de AppuBot (19 adiciones + UI en 4 clientes)

`bdots_memory_embed.rs` añade 13 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/memoryEmbedCore.ts` de **AppuBot** (Apache 2.0): el texto que la
búsqueda de memoria compara. Da el prefijo e5 de una búsqueda y de un hecho guardado, los ids con que
se corta un texto largo (todas menos la última de las 256 primeras, conservando el fin de secuencia),
la máscara de atención sin relleno, el promedio del estado oculto sobre los tokens, la normalización que
convierte un producto escalar en coseno, el producto escalar, el coseno, la semejanza en tanto por
ciento, el orden por cercanía con desempate estable, la comprobación de que un vector tiene las 384
dimensiones y es finito, y una vista previa corta. El endpoint `botInsights` añade el campo
`memoryembed`; la sección «Memory vectors» se muestra en los cuatro clientes. Reutiliza `bdots_desk`;
**no trae onnxruntime ni el modelo**: son las reglas alrededor.

## Filas de ventana de AppuBot (19 adiciones + UI en 4 clientes)

`bdots_computer_view.rs` añade 13 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/computerView.ts` de **AppuBot** (Apache 2.0): lo que un bot ya leyó
de los elementos de una ventana, para que una mirada posterior diga solo lo que cambió. Da el estado
inicial de una vista, la línea de una fila (`[12] Button "Save" = "…"`, sin el prefijo `AX`, recortada),
la lista entera de una primera mirada, la clave por la que se distinguen dos filas (rol y etiqueta), las
filas agrupadas en el orden del recorrido, los números de una lectura completa y dónde empieza el
siguiente, cómo siguen los números conocidos a sus filas en un recorrido que el bot no vio (una fila
desaparecida o con sus semejantes cambiadas pierde el número), el cambio como líneas `+` / `~` / `-` con
la decisión de enviar la lista entera cuando cambió demasiado, si la ventana muestra un texto, cuántas
líneas de cambio hay y la marca que lleva una línea. El endpoint `botInsights` añade el campo
`windowrows`; la sección «Window rows» se muestra en los cuatro clientes. Reutiliza `bdots_agent_input`
y `bdots_desk`.

## Control de pantalla de AppuBot (22 adiciones + UI en 4 clientes)

`bdots_screen_control.rs` añade 19 helpers puros y 3 constantes adaptados de
`apps/desktop/src/main/core/services/screenControl.ts` de **AppuBot** (Apache 2.0): el testigo del
visor en vivo. Quién tiene el control y cómo se lee el intento de tomarlo (con el motivo del rechazo),
si una clave es del que lo tiene, el nuevo plazo tras cada entrada, si un cambio de plazo merece avisar
a los visores, lo que queda y si caducó, el objeto que un visor pinta (nombre, canal, desde, restante),
el estado «libre / mío / de otro» con si puede tomarlo, la línea y el icono y el color del estado, si
bloquea los pasos de los bots, las claves de canal (`conn:3`, `vnc:7`) y su lectura, y el id de cada
turno. El endpoint `botInsights` añade el campo `screencontrol`; la sección «Screen control» se muestra
en los cuatro clientes. Reutiliza `bdots_pair_grants::time_left` para «59 s / 2 min» en vez de repetir
el formateador.

## Computadora enlazada de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_linked_computer.rs` añade 21 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/macFiles.ts` de **AppuBot** (Apache 2.0): si un ordenador propio
está enlazado y cómo se muestra su estado, el nombre de un archivo que llega en una cabecera
(`%20` decodificado y saneado), si una ruta cae dentro de una carpeta tal como la lee el ordenador que
la presta (uno de Windows acepta ambas barras y cualquier mayúscula), el texto de «no se pudo
alcanzar», el tipo y las palabras de un rechazo (401, 404 sin código, 403, 413), el aviso de versión
antigua según lo que se pidió, el tope de 100 MiB por archivo, por qué una carpeta no acepta cambios,
qué cubre una llamada de control, las respuestas ofrecidas al permiso (la pantalla no tiene «una vez»),
cómo se lee lo que contestó la persona, qué se recuerda por chat y la pregunta exacta que se hace.
El endpoint `botInsights` añade el campo `linkedcomputer`; la sección «Linked computer» se muestra en
los cuatro clientes. **Reutiliza `bdots_files`** (`is_under`, `safe_name`) y `bdots_storage`
(`human_bytes`); no repite esas reglas.

## API exterior de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_outside_api.rs` añade 20 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/outsideApi.ts` de **AppuBot** (Apache 2.0): las claves de los bots
que se alcanzan desde fuera de la app y la del modo MCP. Da la clave de un bot y la del MCP con sus
prefijos y 32 bytes en hex, el hash SHA-256 con que se guarda (nunca la clave), la pista que puede
mostrarse (`ck_bot_…cdef`), si una clave tiene forma de las nuestras y de qué tipo es, la comparación
en tiempo constante, qué rutas cuentan (`local`, `tailscale` solo si está encendido, nunca `public`) con
el motivo exacto del rechazo, cuándo hay que reescribir el último uso, la dirección del API, el archivo
que lee el servidor MCP y la configuración para un cliente MCP, las filas de claves de bots que todavía
existen con su antigüedad de uso, el reemplazo al crear otra y la revocación de una o de todas, y si el
MCP está encendido. El endpoint `botInsights` añade el campo `outsideapi`; la sección «Outside API» se
muestra en los cuatro clientes. Reutiliza `bdots_desk` y el `sha2` que ya usa el host.

## Concesiones de emparejamiento de AppuBot (19 adiciones + UI en 4 clientes)

`bdots_pair_grants.rs` añade 13 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/grantsSeen.ts` de **AppuBot** (Apache 2.0): si un nonce tiene
forma de nonce de concesión, lectura del archivo tolerando filas rotas y repetidas, poda de las
concesiones ya caducadas, si un nonce ya se tomó, si queda sitio en el registro (tope 2 048), el motivo
exacto por el que una concesión se rechaza (nonce inválido, caducada, repetida o registro lleno), la
toma (que devuelve el registro nuevo o nada), el archivo tal como se escribe, el tiempo que le queda a
una concesión (`30 s`, `5 min`, `2 h`), qué parte del registro está llena, si hace falta reescribirlo
tras una poda y cuál caduca antes. El endpoint `botInsights` añade el campo `pairgrants`; la sección
«Pairing grants» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Apps en su propio servidor de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_direct_apps.rs` añade 18 helpers puros y 12 constantes adaptados de
`apps/desktop/src/main/core/services/directApps.ts` de **AppuBot** (Apache 2.0): el sufijo `_direct` de
estas apps y su id, el nombre con que un bot llama a una herramienta (`PAYPAL_DIRECT__create_invoice`),
de qué app es una herramienta, las palabras útiles de una tarea (sin palabras vacías ni cortas), la
puntuación de una herramienta (su nombre pesa tres veces su descripción), la clasificación de
herramientas con desempate por orden, la descripción en una línea, la fila de una herramienta y la de
una app, qué app sustituye a una de Composio que no se puede conectar, si una app se puede usar ahora
(abierta, o con tokens sin vencer), cuándo un token pide renovarse, si una lista de herramientas sigue
fresca, el nombre de un archivo de respuesta guardado y qué pasa con una respuesta demasiado grande
(datos, o vista previa y aviso). Incluye la tabla de las 13 apps y las dos que no piden inicio de
sesión. El endpoint `botInsights` añade el campo `directapps`; la sección «App servers» se muestra en
los cuatro clientes. Reutiliza `bdots_agent_input` y `bdots_desk`.

## Actualizaciones de CLIs de agente de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_provider_updates.rs` añade 15 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/providerUpdates.ts` de **AppuBot** (Apache 2.0): orden de versiones
con prerelease (`2.0.0-beta.1` < `2.0.0`, partes numéricas antes que palabras, metadatos `+build`
ignorados) que delega en `bdots_app_update::compare_versions` cuando ninguna lleva prerelease, si una
versión es más nueva, cómo se instaló un CLI (`app`, `brew-cask`, `brew-formula`, `npm`, `other`, con
rutas de Windows plegadas), la tabla de los cuatro CLIs con su paquete de npm, su nombre de Homebrew y
su actualizador propio, el comando que actualiza (brew, propio o npm) con su etiqueta, de dónde se lee
la última versión (cask, formula o npm) y su campo, el valor de un campo anidado (`versions.stable`), si
una entrada de caché sigue fresca, el final de la salida de una actualización y su última línea, y la
frase del estado («2.0.14 → 2.0.15», «Up to date (2.0.15)», «Not checked yet»). El endpoint
`botInsights` añade el campo `agentupdates`; la sección «Agent updates» se muestra en los cuatro
clientes. Reutiliza `bdots_app_update`, `bdots_agent_input` y `bdots_desk`.

## Ventana en primer plano de AppuBot (22 adiciones + UI en 4 clientes)

`bdots_foreground.rs` añade 15 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/foreground.ts` de **AppuBot** (Apache 2.0): lectura del id de la
ventana activa desde `xprop` (`0x0` es nadie), propiedades `xprop` con su nombre y valor (saltando «not
found»), cadenas entrecomilladas con `\"`, `\\` y escapes octales en UTF-8, la app por la clase de
`WM_CLASS`, el título por `_NET_WM_NAME` y si no `WM_NAME`, el pid, si una app es la pantalla de bloqueo,
la respuesta del script de PowerShell (`id`, `pid`, app y título en base64 para que la página de código
de la consola no rompa acentos), el «ready» del script, la petición de un id, si la ventana es la propia
de la app, cómo se describe la ventana («firefox · Docs», «This app», «The lock screen», «Nothing in
front»), el id siguiente y el propio script de Windows. El endpoint `botInsights` añade el campo
`focusedwindow`; la sección «Window in front» se muestra en los cuatro clientes. Reutiliza
`bdots_agent_input`, `bdots_desk` y `bdots_mcp_remote::base64url`; no duplica el decodificador.

## Salas de bots de AppuBot (29 adiciones + UI en 4 clientes)

`bdots_groups.rs` añade 20 helpers puros y 9 constantes adaptados de `packages/chat-core/src/groups.ts`
y `apps/desktop/src/main/core/services/groups.ts` de **AppuBot** (Apache 2.0): el silencio (`NO_REPLY`,
también vestido como `**NO_REPLY**` o `(NO REPLY)`, quitado de una respuesta larga sin tocar frases como
«the bank sent no reply»), la reacción de vuelta (`🙏` ante una queja), el jefe de la sala (el elegido,
si no el primer `chief`), quién nombra un mensaje con `@Nombre` (el nombre más largo primero, `@everyone`
y `@all`), sus enlaces de mención fuera del código, quién responde (los nombrados; del usuario al jefe o
todos; de un miembro al jefe; del jefe a nadie; nunca el autor), la pausa tras el tope de saltos, cómo
se nombra al autor, la vista previa de la sala, el título de un hilo, la lista de miembros con el jefe
marcado, el texto que recibe un miembro con las reglas, la unión de varios mensajes en un turno, el
prefacio de un mensaje entre bots, el texto de una respuesta (solo sus partes de texto) y la posición de
los avatares en el mosaico (polígono regular). El endpoint `botInsights` añade el campo `groups`; la
sección «Group room» se muestra en los cuatro clientes. Reutiliza `bdots_agent_input` y `bdots_desk`.

## Espacio y limpieza de AppuBot (24 adiciones + UI en 4 clientes)

`bdots_storage.rs` añade 17 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/storage.ts` de **AppuBot** (Apache 2.0): tamaño legible
(`0 B`, `1.4 MB`, `12 GB`, hasta TB), cuenta de archivos con singular y plural, reconocimiento del log
propio `appubot-YYYY-MM-DD.log` y la fecha que lleva, fecha límite según los días de conservación
(`0` conserva todo), si un registro o un log están pasados, cuándo puede irse una carpeta sin registro
(espera de un día), ids obsoletos, registros que se quedan (más nuevos primero, tope 5 000), fila de un
espacio con su porcentaje, espera hasta el próximo barrido, frase del barrido («Freed 1.5 KB from 1
file» / «Nothing to clean»), cuándo fue la última limpieza en palabras, si un cambio de ajustes acorta
la conservación, y qué espacios merecen fila. El endpoint `botInsights` añade el campo `storage`; la
sección «Storage» se muestra en los cuatro clientes. Reutiliza `bdots_agent_input`.

## Reglas de uso del ordenador de AppuBot (28 adiciones + UI en 4 clientes)

`bdots_computer_rules.rs` añade 19 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/computerHelpers.ts` de **AppuBot** (Apache 2.0): qué acciones solo
pueden apuntar a una ventana (ratón en segundo plano), cuáles son teclado; tiempos de asentamiento por
acción y huecos entre pasos de un lote; modificadores normalizados (`cmd`/`option`) y su nombre por
sistema (en Windows y Linux Cmd es Ctrl, Option es Alt, Meta es Win o Super); `detail` como objeto;
ajuste de una captura sin deformarla; qué apps son navegador (nombres de macOS y de proceso en
Windows/Linux); roles de contenido web, de campo de texto y de elemento pulsable por sistema; argumentos
de apertura de una app con URL; la app en ejecución que un nombre designa; acciones con secreto
enmascaradas; y qué lee cada acción en el registro («Clicked at 10,21», «Typed "…"», «Dragged from 1,2 to
3,4», «Scrolled up», «Copied to the clipboard»). El endpoint `botInsights` añade el campo
`computerrules`; la sección «Computer use» se muestra en los cuatro clientes. Reutiliza
`bdots_agent_input` y `bdots_desk`.

## Composio de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_composio.rs` añade 21 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/composioConnect.ts` de **AppuBot** (Apache 2.0): la cuenta de
Composio como un solo servidor MCP tras OAuth estándar. Codifica componentes de URL, valida el
verificador PKCE y su longitud, arma el alta como cliente público, la consulta de autorización con
`S256`, `resource` y los cuatro ámbitos, y los formularios de canje y renovación; también las
cabeceras MCP con token y sesión, los cuerpos `initialize`/`initialized`/`tools/call`, el texto de un
fallo HTTP con su detalle, el resultado de una herramienta (texto y error), cuándo reiniciar una
sesión terminada una sola vez, el tope de sesiones guardadas y los tokens con una hora por defecto.
El endpoint `botInsights` añade el campo `composio`; la sección «Composio» se muestra en los cuatro
clientes. **Reutiliza `bdots_mcp_remote`** (`authorize_params`, `tokens_of`, `account_of`,
`PROTOCOL_VERSION`) y `bdots_desk`; no duplica el protocolo.

## MCP remoto de AppuBot (29 adiciones + UI en 4 clientes)

`bdots_mcp_remote.rs` añade 21 helpers puros y 8 constantes adaptados de
`apps/desktop/src/main/core/services/mcpRemote.ts` de **AppuBot** (Apache 2.0): lectura de los
parámetros de `WWW-Authenticate`, direcciones well-known del recurso y del emisor (RFC 8414 y OpenID),
listas de strings, direcciones solo https (loopback para pruebas), respuesta JSON o SSE de JSON-RPC,
tokens con vencimiento y cuenta del `id_token`, método de autenticación del cliente, parámetros de
autorización con PKCE, ámbitos pedidos, páginas de `tools/list`, texto de una herramienta y fila del
servidor. El endpoint `botInsights` añade el campo `mcpremote`; la sección «Remote MCP» se muestra en
los cuatro clientes. Reutiliza `bdots_agent_input` y `bdots_desk`.

## Grabación de entrada de AppuBot (33 adiciones + UI en 4 clientes)

`bdots_input_recorder.rs` añade 21 helpers puros y 12 constantes adaptados de
`apps/desktop/src/main/core/services/inputRecorder.ts` de **AppuBot** (Apache 2.0): caracteres de un
teclado US (Shift y Bloq Mayús), nombres de tecla de la ayuda, modificadores en el orden de Windows
(`win`/`cmd`/`super`), conteo de doble y triple clic por tiempo y distancia, arrastre (>5 puntos), unión
del texto tecleado (0,6 s) y del desplazamiento (0,3 s), su dirección, y por qué un Wayland no deja
grabar. El endpoint `botInsights` añade el campo `inputsteps`; la sección «Input steps» se muestra en
los cuatro clientes. Reutiliza `bdots_desk`.

## Energía de AppuBot (33 adiciones + UI en 4 clientes)

`bdots_power.rs` añade 23 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/power.ts` de **AppuBot** (Apache 2.0): cuándo aplica el modo tapa
cerrada, la regla de sudoers por usuario y sus dos comandos exactos, lecturas del arranque, la batería y
`SleepDisabled`, pausas por batería baja (15 %/20 %) y por calor, guiones del vigilante y de la
recuperación al iniciar sesión, el plist del LaunchAgent y qué marcas de ejecuciones anteriores hay que
deshacer. El endpoint `botInsights` añade el campo `powerlid`; la sección «Power» se muestra en los
cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Tailscale de AppuBot (26 adiciones + UI en 4 clientes)

`bdots_tailscale.rs` añade 18 helpers puros y 8 constantes adaptados de
`apps/desktop/src/main/core/services/tailscale.ts` de **AppuBot** (Apache 2.0): estado del `tailscale
status` (en marcha, IPs, MagicDNS sin punto final, tailnet, cuenta), direcciones (normalizar `::ffff:` y
la zona, loopback, rangos 100.64/10 y fd7a:115c:a1e0::/48, LAN privadas, link-local), direcciones LAN
útiles ordenadas por interfaz, y los hosts que un teléfono debe probar (Tailscale primero solo si corre).
El endpoint `botInsights` añade el campo `tailnet`; la sección «Tailnet» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Día gratis de AppuBot (29 adiciones + UI en 4 clientes)

`bdots_promo.rs` añade 20 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/promo.ts` de **AppuBot** (Apache 2.0): la máquina de estados del día
gratis (ofrecido, en marcha, terminado), cuándo se vuelve a ofrecer, el temporizador de su final (con
tope de 31 días), qué se apunta cuando un bot pasa al regalo y qué se olvida al salir, y a dónde vuelve
cada bot al terminar (su agente si sigue instalado, el de nuevos bots, o Claude Code). El endpoint
`botInsights` añade el campo `freeday`; la sección «Free day» se muestra en los cuatro clientes.
Reutiliza `bdots_desk` y `bdots_agent_input`.

## Modo enseñar de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_teach.rs` añade 14 helpers puros y 11 constantes adaptados de
`apps/desktop/src/main/core/services/teach.ts` de **AppuBot** (Apache 2.0): una grabación convertida en
pasos legibles (clic/doble/triple con su etiqueta y rol, clic derecho con modificadores, arrastre con
origen y destino, texto escrito, teclas, desplazamiento), muestreo de capturas, dónde se dio la demo
(equipo, servidor propio o computer a través de su pantalla), si un toque es clic o arrastre y si una
tirada de texto se une a la anterior. El endpoint `botInsights` añade el campo `teachsteps`; la sección
«Teach mode» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Perfiles de agente de AppuBot (27 adiciones + UI en 4 clientes)

`bdots_provider_profiles.rs` añade 19 helpers puros y 8 constantes adaptados de
`apps/desktop/src/main/core/services/providerProfiles.ts` de **AppuBot** (Apache 2.0): carpetas de
configuración que se vuelven agentes propios — ids hex de Synara, `~/.claude-work` y `~/.config/codex`,
lo que deja un agente que corrió allí, el nombre y slug de un perfil, rutas expandidas (`~`, `$HOME`)
tal como las escribe un arranque de shell, y carpetas que nunca son perfil. El endpoint `botInsights`
añade el campo `agentprofiles`; la sección «Agent profiles» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Búsqueda en chats de AppuBot (23 adiciones + UI en 4 clientes)

`bdots_message_search.rs` añade 14 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/messageSearch.ts` de **AppuBot** (Apache 2.0): consulta FTS5 por
palabras con prefijo, extracto con sus rangos de coincidencia, texto que se indexa (Markdown quitado y
recortado a 20 000 caracteres), qué chats se buscan (todos menos los de grupo), orden y pendientes del
pase de indexado y límite de resultados. El endpoint `botInsights` añade el campo `msgsearch`; la
sección «Chat search» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Texto para voz de AppuBot (26 adiciones + UI en 4 clientes)

`bdots_voice_text.rs` añade 19 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/kokoroText.ts` de **AppuBot** (Apache 2.0): números a palabras
(hasta billones, dígito a dígito pasada la escala), años ("nineteen ninety"), ordinales ingleses
(incluidos `twelfth`/`twentieth`), decimales, dinero por moneda, horas (`9:00` → "nine o'clock",
`10:05` → "ten oh five"), porcentajes, siglas leídas letra a letra y nombres unidos partidos
("GitHub" → "Git Hub"). El endpoint `botInsights` añade el campo `voicetext`; la sección «Voice text»
se muestra en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Bloques de documento de AppuBot (23 adiciones + UI en 4 clientes)

`bdots_doc_blocks.rs` añade 19 helpers puros y 4 constantes adaptados de
`apps/desktop/src/main/core/documents/model.ts` de **AppuBot** (Apache 2.0): saltos de página
(`<!-- pagebreak -->`, `\pagebreak`, `\newpage`), cerca de gráfico, encabezados 1–6, reglas
horizontales, marcadores de lista con su número y sangría, casillas `[ ]`/`[x]`, lo que empieza cada
línea, rutas Windows de imágenes, unión de textos con el mismo estilo, imágenes que nombra el documento
y validación de un gráfico JSON. El endpoint `botInsights` añade el campo `docblocks`; la sección
«Document blocks» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Disposición de diapositivas de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_slide_layout.rs` añade 20 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/documents/slides.ts` de **AppuBot** (Apache 2.0): diapositiva 16:9 en
pulgadas, diapositiva de título frente a contenido, columna de texto junto a un gráfico/tabla/imagen,
tamaño del cuerpo según el texto, pilas de visuales con su hueco y encaje de una imagen centrada con sus
proporciones. El endpoint `botInsights` añade el campo `slidelayout`; la sección «Slide layout» se
muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Hilos laterales de AppuBot (39 adiciones + UI en 4 clientes)

`bdots_side_threads.rs` añade 29 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/taskMachine.ts` y `packages/chat-core/src/sideThreads.ts` de
**AppuBot** (Apache 2.0): la tabla completa de estados (new → working/queued → waiting/blocked →
done/failed/stopped, con `reopen`), orden de fuerza para una fila que resume varios, árbol de hilos bajo
un chat, estado que se eleva, despertar del padre con sus informes (urgentes, reintentos, esperar a
todos), topes de profundidad/ritmo/presupuesto y los prompts que leen los agentes. El endpoint
`botInsights` añade el campo `sidethreads`; la sección «Side threads» se muestra en los cuatro clientes.
Reutiliza `bdots_desk` y `bdots_agent_input`.

## Hojas y vistas previas de AppuBot (36 adiciones + UI en 4 clientes)

`bdots_doc_sheets.rs` añade 22 helpers puros y 14 constantes adaptados de
`apps/desktop/src/main/core/documents/html.ts` de **AppuBot** (Apache 2.0): papel A4 (794/1123 px y
márgenes), escape HTML, marcas de un texto (código, negrita, cursiva, tachado, enlaces seguros), tag de
cada bloque, letras de columna (A…ZZ…AAA), nombres de hoja de Excel, celdas numéricas y límites de la
vista previa (300 filas × 40 columnas). El endpoint `botInsights` añade el campo `docsheets`; la sección
«Document sheets» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Notas de trabajo de AppuBot (24 adiciones + UI en 4 clientes)

`bdots_work_notes.rs` añade 18 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/notes.ts` de **AppuBot** (Apache 2.0): tope de 500 caracteres,
clave que compara notas por letras y dígitos, rechazo de repetidas, límite de 30 por turno, nota que se
debe al usuario, y el motivo que lee el bot en cada rechazo (incluida la corrida programada de una
rutina). El endpoint `botInsights` añade el campo `worknotes`; la sección «Work notes» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Documentos del bot de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_documents.rs` añade 19 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/documents.ts` de **AppuBot** (Apache 2.0): formatos que puede
crear (PDF, Word, Excel, PowerPoint) y qué entra en cada uno, tamaño de PNG/JPEG/GIF/WebP leído de sus
primeros bytes, límites de imagen (25 MB) y filas, nombres de archivo y de hoja, y rutas de imagen
locales. El endpoint `botInsights` añade el campo `docmake`; la sección «Documents» se muestra en los
cuatro clientes. Reutiliza `bdots_files`, `bdots_desk` y `bdots_agent_input`.

## Resumen matinal de AppuBot (21 adiciones + UI en 4 clientes)

`bdots_today_digest.rs` añade 17 helpers puros y 4 constantes adaptados de
`apps/desktop/src/main/core/services/todayDigest.ts` de **AppuBot** (Apache 2.0): cuándo sale (a partir
de las 9, una vez al día, solo si hay algo que contar), clave del día, recuento de chats que te
necesitan y bots que terminaron, y el texto del aviso. El endpoint `botInsights` añade el campo
`todaydigest`; la sección «Morning digest» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y
`bdots_agent_input`.

## Traspasos entre bots de AppuBot (20 adiciones + UI en 4 clientes)

`bdots_handoffs.rs` añade 14 helpers puros y 6 constantes adaptados de
`packages/chat-core/src/handoff.ts` y `services/handoffs.ts` de **AppuBot** (Apache 2.0): qué `@Nombres`
son direcciones (sin código, citas, enlaces ni `@everyone`), quién toma el mensaje siguiente, tope de 6
saltos, palabras citadas, mensajes de bots desde el último del usuario, lo que el bot del chat se perdió y
la nota de pausa. El endpoint `botInsights` añade el campo `handoffs`; la sección «Hand-offs» se muestra
en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Objetivos de chat de AppuBot (31 adiciones + UI en 4 clientes)

`bdots_chat_goals.rs` añade 20 helpers puros y 11 constantes adaptados de
`apps/desktop/src/main/core/services/goals.ts` de **AppuBot** (Apache 2.0): estados del objetivo,
efecto de pausar/reanudar/detener/borrar, motivos de pausa (turnos, tiempo, parada, error), turnos y
hora extra al reanudar, porcentaje usado y fila del objetivo. El endpoint `botInsights` añade el campo
`chatgoals`; la sección «Chat goals» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y
`bdots_agent_input`.

## Fuentes de uso de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_usage_sources.rs` añade 21 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/usage.ts` de **AppuBot** (Apache 2.0): carpeta de cada agente
(Claude Code, Codex, Grok, Pi, OpenCode, Copilot, Gemini CLI), qué ficheros son logs, qué líneas se
parsean, lectura incremental (offset, reescritura detectada, cola a medias), firma de una base con su
WAL y el reparto en trozos. El endpoint `botInsights` añade el campo `usagesources`; la sección
«Usage sources» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Bases SQLite de uso de AppuBot (29 adiciones + UI en 4 clientes)

`bdots_usage_db.rs` añade 20 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/usageSqlite.ts` de **AppuBot** (Apache 2.0, lectura de OpenCode
adaptada de T3 Code, MIT): bases OpenCode válidas y su orden, tablas/columnas presentes, listas de
`SELECT` y `WHERE`, paseo paginado por `rowid`, carpetas de sesión y ficheros de almacén antiguos. El
endpoint `botInsights` añade el campo `usagedb`; la sección «Usage databases» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Logs de uso de AppuBot (31 adiciones + UI en 4 clientes)

`bdots_usage_logs.rs` añade 24 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/usageLogs.ts` de **AppuBot** (Apache 2.0, a su vez adaptado de
T3 Code, MIT): rangos y buckets, conteo de tokens por log, ids de modelo normalizados (proveedor,
variante, Bedrock, fecha), tabla de precios, coste y ahorro por caché, nombres legibles, si una carpeta
está en la de bots y el reparto de coste de Grok. El endpoint `botInsights` añade el campo `usagelogs`;
la sección «Usage logs» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Push a teléfonos de AppuBot (32 adiciones + UI en 4 clientes)

`bdots_phone_push.rs` añade 21 helpers puros y 11 constantes adaptados de
`apps/desktop/src/main/core/services/push.ts` de **AppuBot** (Apache 2.0): qué teléfonos reciben un
aviso y qué dice cada uno (con o sin vista previa), escalera de reintentos, cola con tope y reemplazo
por chat, id de colapso y respuestas del relé. El endpoint `botInsights` añade el campo `phonepush`;
la sección «Phone push» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Avisos del sistema de AppuBot (27 adiciones + UI en 4 clientes)

`bdots_os_notices.rs` añade 19 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/notifications.ts` de **AppuBot** (Apache 2.0): toast en la app
frente a notificación del sistema, si hay alguien en el equipo, contador de avisos cloud, destino del
clic y enlaces a los ajustes de cada sistema. El endpoint `botInsights` añade el campo `osnotices`; la
sección «Notifications» se muestra en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Ámbitos de inicio de sesión de AppuBot (26 adiciones + UI en 4 clientes)

`bdots_logins.rs` añade 18 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/logins.ts` de **AppuBot** (Apache 2.0): ámbitos `member:<id>` y
`member:unassigned`, carpetas por miembro (0700), entorno de inicio de sesión, línea «usa los logins
de…» y filas de miembros. El endpoint `botInsights` añade el campo `loginscopes`; la sección
«Logins» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Límites de plan de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_plan_limits.rs` añade 20 helpers puros y 12 constantes adaptados de
`apps/desktop/src/main/core/services/limits.ts` de **AppuBot** (Apache 2.0): cuándo se releen los
límites (fresco, forzado, tras un turno, tras un reinicio de ventana, con retroceso), porcentaje y
tono restantes, agentes con límites, comparación de versiones de Antigravity y cola del rollout de
Codex. El endpoint `botInsights` añade el campo `planlimits`; la sección «Plan limits» se muestra en
los cuatro clientes. Reutiliza `bdots_desk`.

## Archivos y skills de AppuBot (55 adiciones + UI en 4 clientes)

`bdots_files.rs` añade 18 helpers puros y 8 constantes adaptados de
`apps/desktop/src/main/core/services/files.ts` de **AppuBot** (Apache 2.0): nombres que todo sistema
guarda, nombres únicos, rutas entregables y su límite de 2 GB, nombres de páginas HTML y tipos MIME.
`bdots_skills.rs` añade 14 helpers puros y 6 constantes de `skills.ts`: slug de skill, frontmatter de
`SKILL.md`, render del cuerpo, marca de enseñada y filas ordenadas. El endpoint `botInsights` añade
los campos `filestore` y `skilllibrary` (nombres libres: `files` y `skills` ya existían); las secciones
«Files» y «Skills» se muestran en los cuatro clientes. Reutiliza `bdots_desk` y `bdots_agent_input`.

## Catálogo ACP de AppuBot (29 adiciones + UI en 4 clientes)

`bdots_acp_registry.rs` añade 20 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/acpRegistry.ts` de **AppuBot** (Apache 2.0): nombre de plataforma
del registro, elección de instalación (binario/npx/uvx), nombres y especificaciones de paquetes, bins
de npm/uv, pistas de instalación, validación de iconos SVG y ventana de caché. El endpoint
`botInsights` añade el campo `acpregistry`; la sección «ACP registry» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Cursor del agente de AppuBot (26 adiciones + UI en 4 clientes)

`bdots_agent_cursor.rs` añade 16 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/agentCursor.ts` de **AppuBot** (Apache 2.0): dónde puede dibujarse
el cursor, tiempo de deslizamiento por distancia, reacción de cada acción y estado de ánimo. El
endpoint `botInsights` añade el campo `agentcursor`; la sección «Agent cursor» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Telegram de AppuBot (29 adiciones + UI en 4 clientes)

`bdots_telegram.rs` añade 19 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/telegramShared.ts` de **AppuBot** (Apache 2.0): tokens en
mensajes de error, esperas de reintento, clave del avatar, límites de texto de Telegram, validación
de token y código de emparejamiento. El endpoint `botInsights` añade el campo `telegramshared`; la
sección «Telegram» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Transferencia de bots de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_bot_bundle.rs` añade 21 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/services/botBundle.ts` de **AppuBot** (Apache 2.0): qué partes viajan en
un bundle, límites de tamaño, nombres de skills compartidas, rutas seguras, remapeo de ids y
cabeceras del zip que se lee. El endpoint `botInsights` añade el campo `botbundle`; la sección
«Bot bundle» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Archivo de respaldo de AppuBot (27 adiciones + UI en 4 clientes)

`bdots_backup_file.rs` añade 17 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/backupFile.ts` de **AppuBot** (Apache 2.0): magia y cabecera del
archivo sellado, costes de la clave scrypt, geometría de fotogramas y nonces, registros de la lista y
rutas seguras al restaurar. El endpoint `botInsights` añade el campo `backupfile`; la sección
«Backup file» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Modelos de respaldo de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_backups.rs` añade 18 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/backups.ts` de **AppuBot** (Apache 2.0): qué modelo responde
cuando el del chat no puede, clasificación de errores, bloqueos por plan, inicio de sesión o caída,
y elección del primer candidato disponible. El endpoint `botInsights` añade el campo `backups`; la
sección «Backups» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Pantallas por bot de AppuBot (28 adiciones + UI en 4 clientes)

`bdots_bot_screens.rs` añade 21 helpers puros y 7 constantes adaptados de
`apps/desktop/src/main/core/services/botScreens.ts` de **AppuBot** (Apache 2.0): pantalla propia por
bot en un equipo cloud, cuándo duerme por inactividad, qué pantalla usa un turno y la fila de estado.
El endpoint `botInsights` añade el campo `botscreens`; la sección «Bot screens» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Instalación de agente de AppuBot (26 adiciones + UI en 4 clientes)

`bdots_agent_setup.rs` añade 20 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/agentSetup.ts` de **AppuBot** (Apache 2.0): instalación de
Claude Code al primer arranque de un equipo cloud, intentos con sus esperas, estados
`installing`/`retrying`/`failed`, errores cortos del instalador y cuándo una sesión espera.
El endpoint `botInsights` añade el campo `agentsetup`; la sección «Agent setup» se muestra en los
cuatro clientes. Reutiliza `bdots_agent_input` y `bdots_desk`.

## Formularios de agente de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_agent_input.rs` añade 20 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/agentInput.ts` de **AppuBot** (Apache 2.0): tarjeta de
pregunta o formulario para una elicitación, emparejamiento de la respuesta con los ids del agente,
valores por defecto y respuestas en palabras. El endpoint `botInsights` añade el campo `agentinput`;
la sección «Agent input» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Personajes de AppuBot (27 adiciones + UI en 4 clientes)

`bdots_characters.rs` añade 17 helpers puros y 10 constantes adaptados de
`apps/desktop/src/main/core/services/characters.ts` de **AppuBot** (Apache 2.0): validación de fotos
JPEG, elección de agente, límites de generación y nombres de personajes. El endpoint `botInsights`
añade el campo `characters`; la sección «Characters» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`.

## Reinicio y reanudación de AppuBot (24 adiciones + UI en 4 clientes)

`bdots_update_resume.rs` añade 18 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/updateRestart.ts` de **AppuBot** (Apache 2.0): cuándo reiniciar,
veredicto del archivo de reanudación, intento de instalación y hilos pendientes. El endpoint
`botInsights` añade el campo `updateresume`; la sección «Update resume» se muestra en los cuatro
clientes. Reutiliza `bdots_app_update` y `bdots_desk`.

## Actualizaciones de AppuBot (20 adiciones + UI en 4 clientes)

`bdots_app_update.rs` añade 14 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/appUpdate.ts` de **AppuBot** (Apache 2.0): estados del
actualizador, errores cortos y política de versión que detiene builds antiguos. El endpoint
`botInsights` añade el campo `appupdate`; la sección «App update» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Exportación cloud de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_cloud_export.rs` añade 19 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/cloudExport.ts` de **AppuBot** (Apache 2.0): exclusiones del
export, redacción de secretos, CRC-32 de zip y fechas DOS. El endpoint `botInsights` añade el campo
`cloudexport`; la sección «Cloud export» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Geometría de Mochi (25 adiciones + UI en 4 clientes)

`bdots_mochi_geometry.rs` añade 15 helpers puros y 10 constantes portados de `mochi/outfits.ts` de
**coucou**: cabeza superelíptica, proyección 3D, silueta frontal, ojos y contorno del cuerpo. El
endpoint `botInsights` añade el campo `mochigeometry`; la sección «Mochi geometry» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Login por dispositivo de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_device_login.rs` añade 20 helpers puros y 5 constantes adaptados de
`apps/desktop/src/main/core/services/deviceLogin.ts` de **AppuBot** (Apache 2.0): lectura de la
salida de login, códigos, enlaces, caducidad, tokens y envoltura de pseudo-terminal. El endpoint
`botInsights` añade el campo `devicelogin`; la sección «Device login» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Directorio de apps de AppuBot (23 adiciones + UI en 4 clientes)

`bdots_apps_directory.rs` añade 15 helpers puros y 8 constantes adaptados de
`apps/desktop/src/main/core/services/composioDirectory.ts` de **AppuBot** (Apache 2.0): toolkits
ocultos, motivos de no disponibilidad, tipos de login, nombres de categoría y split listado. El
endpoint `botInsights` añade el campo `appsdir`; la sección «Apps directory» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Páginas cloud de AppuBot (21 adiciones + UI en 4 clientes)

`bdots_cloud_pages.rs` añade 15 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/services/cloudPages.ts` de **AppuBot** (Apache 2.0): ids y rutas de
página, huella de contenido, entradas guardadas y hueco de barrido. El endpoint `botInsights` añade
el campo `cloudpages`; la sección «Cloud pages» se muestra en los cuatro clientes. Reutiliza
`bdots_cloud_files`, `bdots_cloud_cache` y `bdots_desk`.

## Archivos cloud de AppuBot (24 adiciones + UI en 4 clientes)

`bdots_cloud_files.rs` añade 19 helpers puros y 5 constantes adaptados de
`apps/desktop/src/main/core/services/cloudFiles.ts` de **AppuBot** (Apache 2.0): copias por
computadora, presupuesto, caducidad y plan de barrido LRU. El endpoint `botInsights` añade el campo
`cloudfiles`; la sección «Cloud files» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Analítica anónima de AppuBot (20 adiciones + UI en 4 clientes)

`bdots_analytics_queue.rs` añade 16 helpers puros y 4 constantes adaptados de
`apps/desktop/src/main/core/services/analytics.ts` de **AppuBot** (Apache 2.0): cola de eventos,
lotes, reintentos y nombres de agente. El endpoint `botInsights` añade el campo `analytics`; la
sección «Analytics» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Crédito de lanzamiento de AppuBot (21 adiciones + UI en 4 clientes)

`bdots_credit.rs` añade 17 helpers puros y 4 constantes adaptados de
`apps/desktop/src/main/core/services/credit.ts` de **AppuBot** (Apache 2.0): agente AppuBot AI,
reglas de modelo, estado del crédito, porcentajes y entorno de Claude Code. El endpoint
`botInsights` añade el campo `credit`; la sección «Launch credit» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Plan de correo (23 adiciones + UI en 4 clientes)

`bdots_mail_plan.rs` añade 18 helpers puros y 5 constantes portados de `views/mailplan.ts` de
**coucou**: nombres de archivo, notas del plan, líneas de acciones, estados y controles por fase. El
endpoint `botInsights` añade el campo `mailplan`; la sección «Mail plan» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Ogg/Opus de AppuBot (30 adiciones + UI en 4 clientes)

`bdots_ogg.rs` añade 21 helpers puros y 9 constantes adaptados de
`apps/desktop/src/main/core/audio/ogg.ts` de **AppuBot** (Apache 2.0): CRC-32 de Ogg, lacing,
posiciones de granule y cabecera OpusHead. El endpoint `botInsights` añade el campo `ogg`; la
sección «Ogg/Opus» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Caché cloud de AppuBot (22 adiciones + UI en 4 clientes)

`bdots_cloud_cache.rs` añade 17 helpers puros y 5 constantes adaptados de
`apps/desktop/src/main/core/services/cloudCache.ts` de **AppuBot** (Apache 2.0): claves y nombres de
archivo, dueños y poda de computadoras que dejan de ser de la persona. El endpoint `botInsights`
añade el campo `cloudcache`; la sección «Cloud cache» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`.

## Tarjeta de diff (21 adiciones + UI en 4 clientes)

`bdots_diff_card.rs` añade 18 helpers puros y 3 constantes portados de `views/diff.ts` de **coucou**:
símbolos por tipo de línea, conteos, notas y filas de la tarjeta. El endpoint `botInsights` añade el
campo `diffcard`; la sección «Diff card» se muestra en los cuatro clientes. Reutiliza `bdots_diff` y
`bdots_desk`.

## Retorno de login de AppuBot (25 adiciones + UI en 4 clientes)

`bdots_auth_return.rs` añade 20 helpers puros y 5 constantes adaptados de
`apps/desktop/src/main/core/services/authReturn.ts` de **AppuBot** (Apache 2.0): retorno OAuth por
loopback, normalización de direcciones y validación de `state`/`code`/`error`. El endpoint
`botInsights` añade el campo `authreturn`; la sección «Auth return» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Audio PCM de AppuBot (26 adiciones + UI en 4 clientes)

`bdots_pcm_audio.rs` añade 20 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/audio/pcm.ts` de **AppuBot** (Apache 2.0): cabecera WAV canónica, mezcla
a mono, conversión de muestras y aritmética de remuestreo. El endpoint `botInsights` añade el campo
`pcmaudio`; la sección «PCM audio» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Puente MCP de AppuBot (23 adiciones + UI en 4 clientes)

`bdots_mcp_bridge.rs` añade 19 helpers puros y 4 constantes adaptados de
`apps/desktop/src/main/core/services/bridgeEnv.ts` de **AppuBot** (Apache 2.0): especificación del
servidor MCP, variables de entorno, flags y URL del gateway en loopback. El endpoint `botInsights`
añade el campo `mcpbridge`; la sección «MCP bridge» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`.

## Cuentas conectadas de AppuBot (21 adiciones + UI en 4 clientes)

`bdots_app_accounts.rs` añade 18 helpers puros y 3 constantes adaptados de
`apps/desktop/src/main/core/services/composioAccounts.ts` de **AppuBot** (Apache 2.0): varias
cuentas por app, etiquetas, cuenta por defecto y elección por nombre o id. El endpoint `botInsights`
añade el campo `appaccounts`; la sección «App accounts» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`.

## Frames en vivo de AppuBot (24 adiciones + UI en 4 clientes)

`bdots_live_frames.rs` añade 18 helpers puros y 6 constantes adaptados de
`apps/desktop/src/main/core/liveFrames.ts` de **AppuBot** (Apache 2.0, `sarthakguptadev/AppuBot`):
niveles de calidad por enlace, umbrales de backlog, subida/bajada y RTT suavizado. El endpoint
`botInsights` añade el campo `liveframes`; la sección «Live frames» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Detalle del calendario (21 adiciones + UI en 4 clientes)

`bdots_calendar_detail.rs` añade 18 helpers puros y 3 constantes portados de `views/calendar.ts` de
**coucou**: validación de la respuesta, navegación mes/día/reserva, rejilla y rangos horarios. El
endpoint `botInsights` añade el campo `calendardetail`; la sección «Calendar detail» se muestra en
los cuatro clientes. Reutiliza `bdots_calendar` y `bdots_desk`.

## Tarjeta «Qué hay de nuevo» (22 adiciones + UI en 4 clientes)

`bdots_whats_new_view.rs` añade 18 helpers puros y 4 constantes portados de `views/whatsnew.ts` de
**coucou**: cuadrícula de novedades, etiquetas y valores de estadísticas, botones y clave de
reconstrucción. El endpoint `botInsights` añade el campo `whatsnewview`; la sección «What's new» se
muestra en los cuatro clientes. Reutiliza `bdots_whats_new`, `bdots_recap` y `bdots_desk`.

## Tarjeta de forge (23 adiciones + UI en 4 clientes)

`bdots_forge_card.rs` añade 19 helpers puros y 4 constantes portados de `views/github.ts` de
**coucou**: proveedores, selección de sección, resaltado de filas y apertura segura. El endpoint
`botInsights` añade el campo `forgecard`; la sección «Forge card» se muestra en los cuatro clientes.
Reutiliza `bdots_github` y `bdots_desk`.

## Tarjetas de integraciones (24 adiciones + UI en 4 clientes)

`bdots_integration_cards.rs` añade 19 helpers puros y 5 constantes portados de `views/integrations.ts`
de **coucou**: comprobación de datos, estados de conexión, enlaces y filas de listas. El endpoint
`botInsights` añade el campo `integrationcards`; la sección «Integration cards» se muestra en los
cuatro clientes. Reutiliza `bdots_pills` y `bdots_desk`.

## Dictado Flow (24 adiciones + UI en 4 clientes)

`bdots_flow.rs` añade 20 helpers puros y 4 constantes portados de `core/flow.ts` de **coucou**:
claves de dictado, ids de atajos personalizados, colores de hablantes y reloj. El endpoint
`botInsights` añade el campo `flow`; la sección «Flow» se muestra en los cuatro clientes. Reutiliza
`bdots_key_combos` y `bdots_desk`.

## Reglas de vistas (21 adiciones + UI en 4 clientes)

`bdots_view_rules.rs` añade 17 helpers puros y 4 constantes portados de `views/views.ts` de
**coucou**: ticker de sesión, aclarado de colores, vistas y washes. El endpoint `botInsights` añade
el campo `viewrules`; la sección «View rules» se muestra en los cuatro clientes. Reutiliza
`bdots_pills`, `bdots_pill_colors`, `bdots_recap` y `bdots_desk`. Además, `bdots_hub_themes` ahora
reutiliza `theme_for` en `theme_color` para no repetir la búsqueda.

## Frames del escritorio (22 adiciones + UI en 4 clientes)

`bdots_desktop_frames.rs` añade 17 helpers puros y 5 constantes portados de `desktop/main.ts` de
**coucou**: tamaño del canvas, ritmo de frames despierto/dormido y geometría del arrastre. El
endpoint `botInsights` añade el campo `desktopframes`; la sección «Desktop frames» se muestra en los
cuatro clientes. Reutiliza `bdots_mini_bots`, `bdots_mochi_desktop` y `bdots_desk`.

## Temas del hub (23 adiciones + UI en 4 clientes)

`bdots_hub_themes.rs` añade 20 helpers puros y 3 constantes portados de `hub/hero.ts` de **coucou**:
19 temas, paleta, reparto de Mochis y variables CSS de la banda. El endpoint `botInsights` añade el
campo `hubthemes`; la sección «Hub themes» se muestra en los cuatro clientes. Reutiliza
`bdots_pill_colors` y `bdots_desk`.

## Fuentes por script (22 adiciones + UI en 4 clientes)

`bdots_fonts.rs` añade 17 helpers puros y 5 constantes portados de `core/fonts.ts` de **coucou**:
familias para Devanagari, CJK y árabe, pilas del sistema y shorthand CSS. El endpoint `botInsights`
añade el campo `fonts`; la sección «Fonts» se muestra en los cuatro clientes. Reutiliza
`bdots_i18n`, `bdots_share_card` y `bdots_desk`.

## Canvas de subida (26 adiciones + UI en 4 clientes)

`bdots_upload_canvas.rs` añade 17 helpers puros y 9 constantes portados de `upload/canvas.ts` de
**coucou**: ajuste de fuentes, botones, chips y el cuerpo superelíptico de Mochi. El endpoint
`botInsights` añade el campo `uploadcanvas`; la sección «Upload canvas» se muestra en los cuatro
clientes. Reutiliza `bdots_share_card` y `bdots_desk`.

## Píldoras de plan (20 adiciones + UI en 4 clientes)

`bdots_plan_pills.rs` añade 16 helpers puros y 4 constantes portados de `views/usage.ts` de
**coucou**: visibilidad de las píldoras de Claude y Codex, tarjeta abierta y cuándo refrescar. El
endpoint `botInsights` añade el campo `planpills`; la sección «Plan pills» se muestra en los cuatro
clientes. Reutiliza `bdots_plan` y `bdots_desk`.

## Mini Mochis (24 adiciones + UI en 4 clientes)

`bdots_mini_bots.rs` añade 20 helpers puros y 4 constantes portados de `mochi/minibots.ts` de
**coucou**: tamaño del canvas, límite de DPR, poda y sincronización de estados. El endpoint
`botInsights` añade el campo `minibots`; la sección «Mini bots» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Ticker de tareas (24 adiciones + UI en 4 clientes)

`bdots_ticker.rs` añade 18 helpers puros y 6 constantes portados de `views/ticker.ts` de **coucou**:
tres filas, cola de pasos, progreso de transición y commit. El endpoint `botInsights` añade el campo
`ticker`; la sección «Ticker» se muestra en los cuatro clientes. Reutiliza `bdots_anim` y
`bdots_desk`.

## Recap para el teléfono (25 adiciones + UI en 4 clientes)

`bdots_recap_phone.rs` añade 22 helpers puros y 3 constantes portados de `recap/phone.ts` de
**coucou**: números de la última semana, agente y proyecto principales, y privacidad de proyectos.
El endpoint `botInsights` añade el campo `recapphone`; la sección «Phone recap» se muestra en los
cuatro clientes. Reutiliza `bdots_recap` y `bdots_desk`.

## Tarjeta de compartir (25 adiciones + UI en 4 clientes)

`bdots_share_card.rs` añade 16 helpers puros y 9 constantes portados de `recap/share.ts` de
**coucou**: lienzo 1080×1920, paleta, detección de scripts unidos, ajuste de fuentes y badges. El
endpoint `botInsights` añade el campo `sharecard`; la sección «Share card» se muestra en los cuatro
clientes. Reutiliza `bdots_recap` y `bdots_desk`.

## Puerta de frames (22 adiciones + UI en 4 clientes)

`bdots_frame_gate.rs` añade 18 helpers puros y 4 constantes portados de `hub/frames.ts` de **coucou**:
cuándo dibujar los canvas, visibilidad de página y recorte de cajas. El endpoint `botInsights`
añade el campo `frames`; la sección «Frames» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`.

## Sonidos (26 adiciones + UI en 4 clientes)

`bdots_sound.rs` añade 21 helpers puros y 5 constantes portados de `core/sound.ts` de **coucou**:
los 29 WAV integrados, categorías, volumen y sonidos personalizados. El endpoint `botInsights`
añade el campo `sounds`; la sección «Sounds» se muestra en los cuatro clientes. Reutiliza
`bdots_anim` y `bdots_desk`.

## Suscripciones (20 adiciones + UI en 4 clientes)

`bdots_subscriptions.rs` añade 17 helpers puros y 3 constantes portados de `core/subscriptions.ts` de
**coucou**: filas de suscripción, proveedores activos y etiqueta del chip de modelo. El endpoint
`botInsights` añade el campo `subscriptions`; la sección «Subscriptions» se muestra en los cuatro
clientes. Reutiliza `bdots_providers` y `bdots_desk`.

## Secuencia de subida (30 adiciones + UI en 4 clientes)

`bdots_upload_sequence.rs` añade 16 helpers puros y 14 constantes portados de `upload/sequence.ts`
de **coucou**: curva de progreso, línea de tiempo de la caída y keyframes de compresión. El endpoint
`botInsights` añade el campo `uploadseq`; la sección «Upload sequence» se muestra en los cuatro
clientes. Reutiliza `bdots_anim` y `bdots_desk`.

## Combinaciones de teclas (25 adiciones + UI en 4 clientes)

`bdots_key_combos.rs` añade 22 helpers puros y 3 constantes portados de `hub/keys.ts` de **coucou**:
códigos de teclado válidos, orden de modificadores, límite de cuatro teclas y etiquetas. El endpoint
`botInsights` añade el campo `keycombos`; la sección «Key combos» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Calendario local (23 adiciones + UI en 4 clientes)

`bdots_calendar.rs` añade 21 helpers puros y 2 constantes portados de `core/calendar.ts` de
**coucou**: validación de reservas, claves de día local y rejilla mensual de 42 celdas. El endpoint
`botInsights` añade el campo `calendar`; la sección «Calendar» se muestra en los cuatro clientes.
Reutiliza `bdots_recap` y `bdots_desk`.

## Colores de píldoras (22 adiciones + UI en 4 clientes)

`bdots_pill_colors.rs` añade 20 helpers puros y 2 constantes portados de `core/pill-colors.ts` de
**coucou**: paleta, normalización hexadecimal, preferencia por píldora y color por defecto. El
endpoint `botInsights` añade el campo `pillcolors`; la sección «Pill colors» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Saludo de Mochi (22 adiciones + UI en 4 clientes)

`bdots_greeting.rs` añade 16 helpers puros y 6 constantes portados de `mochi/greeting.ts` de
**coucou**: línea de tiempo del saludo, geometría de referencia, límites de Mochi y colapso. El
endpoint `botInsights` añade el campo `greeting`; la sección «Greeting» se muestra en los cuatro
clientes. Reutiliza `bdots_anim` y `bdots_desk`.

## Armario de Mochi (20 adiciones + UI en 4 clientes)

`bdots_wardrobe.rs` añade 17 helpers puros y 3 constantes portados de `mochi/wardrobe.ts` de
**coucou**: selecciones de atuendo, Pascua, atuendos de temporada y cabecera del armario. El endpoint
`botInsights` añade el campo `wardrobe`; la sección «Wardrobe» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Agentes de la isla (27 adiciones + UI en 4 clientes)

`bdots_agents.rs` añade 22 helpers puros y 5 constantes portados de `island/agents.ts` de **coucou**:
catálogo de agentes, tarjetas de aprobación, validación de ids, nombres y colores. El endpoint
`botInsights` añade el campo `islandagents`; la sección «Island agents» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Hooks de aprobación (20 adiciones + UI en 4 clientes)

`bdots_hooks.rs` añade 17 helpers puros y 3 constantes portados de `island/hooks.ts` de **coucou**:
nombres de hook, resolución de aprobaciones y extracción del paso que muestra la isla. El endpoint
`botInsights` añade el campo `hooks`; la sección «Hooks» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Máquina de estados de la isla (25 adiciones + UI en 4 clientes)

`bdots_fsm.rs` añade 18 helpers puros y 7 constantes portados de `island/fsm.ts` de **coucou**:
transiciones, retardos, entradas de ratón y reglas de hover/alerta. El endpoint `botInsights` añade
el campo `fsm`; la sección «Island FSM» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Búsqueda de ajustes (22 adiciones + UI en 4 clientes)

`bdots_settings_search.rs` añade 19 helpers puros y 3 constantes portados de `hub/search.ts` de
**coucou**: normalización sin acentos, palabras de consulta, coincidencias y rango de resultados.
El endpoint `botInsights` añade el campo `settingssearch`; la sección «Settings search» se muestra en
los cuatro clientes. Reutiliza `bdots_desk`.

## Estado de actualización (20 adiciones + UI en 4 clientes)

`bdots_update_state.rs` añade 16 helpers puros y 4 constantes portados de `core/update.ts` de
**coucou**: fases de actualización, ofertas, progreso y reglas para abrir la tarjeta. El endpoint
`botInsights` añade el campo `updatestate`; la sección «Update state» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Chat del teléfono (22 adiciones + UI en 4 clientes)

`bdots_phone_chat_coucou.rs` añade 19 helpers puros y 3 constantes portados de
`core/phone-chat.ts` de **coucou**: ids de modelo, listas permitidas y proveedores utilizables.
El endpoint `botInsights` añade el campo `phonechat`; la sección «Phone chat» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Estado de la app (23 adiciones + UI en 4 clientes)

`bdots_state.rs` añade 16 helpers puros y 7 constantes portados de `core/state.ts` de **coucou**:
tareas placeholders, badges, retención de diffs y ajustes por defecto. El endpoint `botInsights`
añade el campo `state`; la sección «State» se muestra en los cuatro clientes. Reutiliza
`bdots_desk`. Este commit también corrige los errores de CI (host, iOS y Android) detectados en la
verificación previa.

## Lanzamiento (22 adiciones + UI en 4 clientes)

`bdots_launch.rs` añade 17 helpers puros y 5 constantes portados de `core/launch.ts` de **coucou**:
carpetas de proyecto, rutas raíz/home y la lista de objetivos de arrastre de la isla. El endpoint
`botInsights` añade el campo `launch`; la sección «Launch» se muestra en los cuatro clientes.
Reutiliza `bdots_desk`.

## Diffs de archivos (21 adiciones + UI en 4 clientes)

`bdots_diff.rs` añade 16 helpers puros y 5 constantes portados de `core/diff.ts` de **coucou**:
nombres de archivo, límites de tamaño, diffs de edición, pasos codificados y vistas de una línea.
El endpoint `botInsights` añade el campo `diff`; la sección «File diffs» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Uso del plan (28 adiciones + UI en 4 clientes)

`bdots_plan.rs` añade 22 helpers puros y 6 constantes portados de `core/plan.ts` de **coucou**:
parseo de los límites de Claude y Codex, porcentajes, colores, etiquetas de píldora y de reinicio.
El endpoint `botInsights` añade el campo `plan`; la sección «Plan usage» se muestra en los cuatro
clientes. `bdots_closed` reutiliza `plan_color` de este módulo. Reutiliza `bdots_desk`.

## Isla cerrada (26 adiciones + UI en 4 clientes)

`bdots_closed.rs` añade 20 helpers puros y 6 constantes portados de `core/closed.ts` de **coucou**:
estilos de la isla cerrada, contenido (hora, fecha, plan de Claude, música), colores del medidor y
anchura. El endpoint `botInsights` añade el campo `closed`; la sección «Closed island» se muestra en
los cuatro clientes. Reutiliza `bdots_desk`.

## Animación (28 adiciones + UI en 4 clientes)

`bdots_anim.rs` añade 22 helpers puros y 6 constantes portados de `core/anim.ts` de **coucou**:
easing, bezier, integración de resortes y curvas temporizadas. El endpoint `botInsights` añade el
campo `anim`; la sección «Animation» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

Además se restaura CI: se corrige el `json!` y el límite de recursión del host, el `format!` de
`bdots_recap`/`bdots_memoryctx`, la palabra reservada `internal` en Swift, el glob del workflow de
Linux, las llaves perdidas por merges en 15 archivos Kotlin y el valor por defecto de entrada de voz.

## Spotify (26 adiciones + UI en 4 clientes)

`bdots_spotify.rs` añade 20 helpers puros y 6 constantes portados de `core/spotify.ts` de **coucou**:
posición extrapolada, tipos de pista, volumen, reproducción y condiciones de baile de Mochi. El
endpoint `botInsights` añade el campo `spotify`; la sección «Spotify» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Mochi desktop (25 adiciones + UI en 4 clientes)

`bdots_mochi_desktop.rs` añade 15 helpers puros y 10 constantes portados de `mochi/desktop-logic.ts` de
**coucou**: suspensión por inactividad, hit-testing del cuerpo redondo, mirada, alertas, distancia del
puntero y geometría de arrastre. El endpoint `botInsights` añade el campo `mochidesktop`; la sección
«Mochi desktop» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Novedades (21 adiciones + UI en 4 clientes)

`bdots_whats_new.rs` añade 16 helpers puros y 5 constantes portados de `whats-new/whats-new.ts` de
**coucou**: comparación de versiones, búsqueda de release, texto localizado, iconos, decisión de
apertura y pistas de actualización. El endpoint `botInsights` añade el campo `whatsnew`; la sección
«What's new» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Resumen semanal (21 adiciones + UI en 4 clientes)

`bdots_recap.rs` añade 16 helpers puros y 5 constantes portados de `recap/summary.ts` de **coucou**:
fechas de semana, auto-show del lunes, nombres de agentes, unión de intervalos y resúmenes semanales.
El endpoint `botInsights` añade el campo `recap`; la sección «Weekly recap» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## Layout del island (29 adiciones + UI en 4 clientes)

`bdots_island_layout.rs` añade 12 helpers puros y 17 constantes portados de `core/layout.ts` de
**coucou**: tamaños del island, colocación del bot, colores de brillo, colores de proyecto y washes.
El endpoint `botInsights` añade el campo `islandlayout`; la sección «Island layout» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Atajos de coucou (19 adiciones + UI en 4 clientes)

`bdots_shortcuts_coucou.rs` añade 14 helpers puros y 5 constantes portados de `core/shortcuts.ts` de
**coucou**: aceleradores, pulsaciones grabadas, duplicados, choques de AltGr y navegación del island.
El endpoint `botInsights` añade el campo `coucoushortcuts`; la sección «Shortcuts» se muestra en los
cuatro clientes. Reutiliza `bdots_desk`.

## Pills de coucou (21 adiciones + UI en 4 clientes)

`bdots_pills.rs` añade 15 helpers puros y 6 constantes portados de `core/pills.ts` de **coucou**:
catálogo, soporte por sistema, integraciones declaradas y orden de pills. El endpoint `botInsights`
añade el campo `pills`; la sección «Pills» se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## Correo de coucou (22 adiciones + UI en 4 clientes)

`bdots_coucou_mail.rs` añade 15 helpers puros y 7 constantes portados de `core/mail.ts` de
**coucou**: ids de mensaje, remitentes, filtros, reglas, razones de triage y bloques de plan. El
endpoint `botInsights` añade el campo `coucoumail`; la sección «Mail» se muestra en los cuatro
clientes. Reutiliza `bdots_desk`.

## WhatsApp (29 adiciones + UI en 4 clientes)

`bdots_whatsapp.rs` añade 21 helpers puros y 8 constantes portados de `core/whatsapp.ts` de
**coucou**: estados de enlace, previews de mensajes, errores de envío, pasos de instalación, webhook
y palabras de Settings. El endpoint `botInsights` añade el campo `whatsapp`; la sección «WhatsApp»
se muestra en los cuatro clientes. Reutiliza `bdots_desk`.

## GitHub y fondo aurora (54 adiciones + UI en 4 clientes)

Del repo `coucou` (`windows/src/core/github.ts`) se portaron 30 helpers puros en `bdots_github.rs`:
pull requests, CI, colores de contribuciones, enlaces seguros y cuadrícula. Del repo `OpenMausBot`
(`src/lib/aurora-field.ts`) se portaron 24 helpers en `bdots_aurora_field.rs`: el fondo dinámico con
una banda de luz que cruza la pantalla, dithering Bayer, campo de estrellas con semilla y variables
CSS — el fondo dinámico e interactivo que se pidió integrar. El endpoint `botInsights` añade los
campos `github` y `aurora`, con sección en los cuatro clientes. Ambos reutilizan `bdots_desk`.

## Pasada final: correo, media, respuestas y avisos (94 adiciones + UI en 4 clientes)

Investigación de lo que faltaba en los repos de referencia: cuatro áreas puras sin portar, todas
cerradas en una sola pasada.

- `bdots_mail.rs` (27): direcciones, choix de buzón, niveles y políticas de correo, de `client/lib/mail.ts`.
- `bdots_media.rs` (24): moods de stickers, categorías GIF, metadata y ajustes, de `engine/media.ts`.
- `bdots_reply_policy.rs` (23): centinelas, texto visible y veredictos, de `engine/reply-policy.ts`.
- `bdots_notices.rs` (20): clases de aviso, silencio, guiado de handoff, de `engine/notices.ts`.

El endpoint `botInsights` añade los campos `mail`, `media`, `replypolicy` y `notices`, con sección en
Desktop, iOS, Android y TUI. Reutilizan `bdots_desk`. Checks: `rustfmt --check` y `npm run typecheck`
limpios; sin compilaciones, según la regla.

## Etiquetas de herramientas (27 adiciones + UI en 4 clientes)

`bdots_tool_labels.rs` añade 21 helpers puros y 6 constantes portados de `tool-labels.ts` y
`tool-review.ts` de **agentes-chat 0.7.5**: palabras de nombres, prefijos de apps, claves de catálogo,
etiquetas en inglés y pt-BR, búsqueda y decisiones de revisión. Reutiliza `bdots_desk`. El endpoint
`botInsights` añade el campo `toollabels`; la sección «Tool labels» se muestra en los cuatro clientes.

## Bloques de contexto (30 adiciones + UI en 4 clientes)

`bdots_context_blocks.rs` añade 24 helpers puros y 6 constantes portados de `engine/context.ts` de
**agentes-chat 0.7.5**: detección de no-reply, reacciones, plegado de repetidos, bloques de conversación
y turno, orden estable para caché y textos de prompt. Reutiliza `bdots_desk`. El endpoint `botInsights`
añade el campo `contextblocks`; la sección «Context blocks» se muestra en los cuatro clientes.

## Trabajo y herramientas (30 adiciones + UI en 4 clientes)

`bdots_work.rs` añade 24 helpers puros y 6 constantes portados de `work.ts` de **agentes-chat
0.7.5**: metadatos de trabajo, plegado de pasos y llamadas, agrupación de apps, duración, cabecera,
cancelación y estados de herramientas. Reutiliza `bdots_desk`. El endpoint `botInsights` añade el
campo `work`; la sección «Work» se muestra en los cuatro clientes.

## Acceso a canales (30 adiciones + UI en 4 clientes)

`bdots_channel_access.rs` añade 24 helpers puros y 6 constantes portados de `utils/config.ts` de
**mercury-agent 2.7.0**: listas de acceso de Telegram/Signal/Discord/Slack, códigos de emparejamiento,
aprobación, promoción, limpieza y configuración de proveedores y nube. Reutiliza `bdots_desk`. El
endpoint `botInsights` añade el campo `channelaccess`; la sección «Channel access» se muestra en los
cuatro clientes.

## Árbol de layout (29 adiciones + UI en 4 clientes)

`bdots_layout_tree.rs` añade 23 helpers puros y 6 constantes portados de `pane-shell/tree/model.ts`
del TUI de **hermes-agent 3.14**: nodos split/group, búsqueda, recorridos, normalización, borrado de
panes, pesos y migración. Reutiliza `bdots_desk`. El endpoint `botInsights` añade el campo `layout`;
la sección «Layout» se muestra en los cuatro clientes.

## Stash de borradores (27 adiciones + UI en 4 clientes)

`bdots_draft_stash.rs` añade 21 helpers puros y 6 constantes portados de `composer-draft-stash.ts`
y `draft-title.ts` de **hermes-agent 3.14**: timestamps, fusión por entry más reciente, compactación,
adopción legacy, hashes de mirror y títulos derivados. Reutiliza `bdots_desk`. El endpoint
`botInsights` añade el campo `draftstash`; la sección «Draft stash» se muestra en los cuatro clientes.

## Servicio de arranque (30 adiciones + UI en 4 clientes)

`bdots_service.rs` añade 24 helpers puros y 6 constantes portados de `cli/service.ts` de
**mercury-agent 2.7.0**: parseo de plist/systemd/Task XML/reg query, comillas de Windows, rutas de
servicio, plists y units generados y detección de deriva. Reutiliza `bdots_desk`. El endpoint
`botInsights` añade el campo `service`; la sección «Service» se muestra en los cuatro clientes.

## Plugins (29 adiciones + UI en 4 clientes)

`bdots_plugins.rs` añade 23 helpers puros y 6 constantes portados de `plugins/store.ts` y
`plugins/types.ts` de **mercury-agent 2.7.0**: ids y rutas, compatibilidad semver, migración de
settings, secretos y caducidad de locks. Reutiliza `bdots_desk`. El endpoint `botInsights` añade el
campo `plugins`; la sección «Plugins» se muestra en los cuatro clientes.

## Secuencias CSI (30 adiciones + UI en 4 clientes)

`bdots_csi.rs` añade 24 helpers puros y 6 constantes portados de `csi.ts` del TUI de
**hermes-agent 3.14**: rangos de bytes CSI, construcción de secuencias, movimiento de cursor,
borrado, scroll, estilos de cursor y regiones. Reutiliza `bdots_desk`. El endpoint `botInsights`
añade el campo `csiterm`; la sección «Terminal sequences» se muestra en los cuatro clientes.

## Acciones de prompt (29 adiciones + UI en 4 clientes)

`bdots_prompt_actions.rs` añade 23 helpers puros y 6 constantes portados de `use-prompt-actions/utils.ts`
de **hermes-agent 3.14**: ids de sesión, clasificación de errores del gateway, superficies de
propiedad, guards de envío en vuelo, recibos y nombres de imágenes. Reutiliza `bdots_desk`. El
endpoint `botInsights` añade el campo `promptactions`; la sección «Prompt actions» se muestra en los
cuatro clientes.

## Almacén de bots (30 adiciones + UI en 4 clientes)

`bdots_bot_store.rs` añade 24 helpers puros y 6 constantes portados de `bots/store.ts` de
**mercury-agent 2.7.0**: ids de bot, nombres de entregables, validación de manifiestos, jerarquía de
flota, herramientas peligrosas y plantillas de persona. Reutiliza `bdots_textfmt` y `bdots_desk`.
El endpoint `botInsights` añade el campo `botstore`; la sección «Bot store» se muestra en los cuatro
clientes.

## Preferencias de modelo (30 adiciones + UI en 4 clientes)

`bdots_model_prefs.rs` añade 24 helpers puros y 6 constantes portados de `model-prefs.ts` de
**mercury-agent 2.7.0**: refs de modelo, niveles de razonamiento, preferencias por modelo y por chat,
opciones de Anthropic/OpenRouter, nombres legibles y agrupación por proveedor. Reutiliza
`bdots_desk`. El endpoint `botInsights` añade el campo `modelprefs`; la sección «Model preferences»
se muestra en los cuatro clientes.

## Router (30 adiciones + UI en 4 clientes)

`bdots_router.rs` añade 24 helpers puros y 6 constantes portados de `router.ts` de **agentes-chat
0.7.5**: umbrales, preguntas de destinatario, aplicación de política de selección, reacciones
sociales, parseo de JSON del router y normalización de scores. Reutiliza `bdots_desk`. El endpoint
`botInsights` añade el campo `router`; la sección «Router» se muestra en los cuatro clientes.

## Política de comandos (30 adiciones + UI en 4 clientes)

`bdots_cmd_policy.rs` añade 24 helpers puros y 6 constantes portados de `command-policy.ts` de
**agentes-chat 0.7.5**: parseo de shell, comandos simples, rutas secretas, listas de denegación,
merges y pushes, código en línea y redacción de aprobaciones. Reutiliza `bdots_desk`. El endpoint
`botInsights` añade el campo `cmdpolicy`; la sección «Command policy» se muestra en los cuatro clientes.

## Misiones (30 adiciones + UI en 4 clientes)

`bdots_missions.rs` añade 24 helpers puros y 6 constantes portados de `missions.ts` de **agentes-chat
0.7.5**: tiras de plan por celdas, conteos, partes de espera, plazos de actualización, spans,
tiempo de tareas, PRs, líneas de salida, cambios de plan, comandos del composer y metadatos de
mensajes. Reutiliza `bdots_desk`. El endpoint `botInsights` añade el campo `missions`; la sección
«Missions» se muestra en los cuatro clientes.

## Sin IA (30 adiciones + UI en 4 clientes)

`bdots_no_ai.rs` añade 21 helpers puros y 9 constantes portados de `no-ai.ts` de **agentes-chat
0.7.5**: tarjetas `noAi`, estado de mensajes retenidos, líneas de plan, intents de conexión,
mapas plan↔CLI, elecciones del picker y claves de presentación. Reutiliza `bdots_textfmt` y
`bdots_desk`. El endpoint `botInsights` añade el campo `noai`; la sección «No AI» se muestra en los
cuatro clientes.

## Dispositivos (30 adiciones + UI en 4 clientes)

`bdots_devices.rs` añade 24 helpers puros y 6 constantes portados de `devices.ts` de **agentes-chat
0.7.5**: estados y pills, portraits, nombres y líneas, audiencias, orden y filas de la lista, enlaces
de conexión, etapas y checklist de Android y emparejamiento Wi-Fi. Reutiliza `bdots_desk`. El endpoint
`botInsights` añade el campo `devices`; la sección «Devices» se muestra en los cuatro clientes.

## Bóveda de secretos (30 adiciones + UI en 4 clientes)

`bdots_vault.rs` añade 23 helpers puros y 7 constantes portados de `bot-secrets.ts` de **rakazo
v0.14.0**: tipos de autenticación, variables de comando y nombres reservados, códigos de un solo
uso, campos de login, claves de autenticador y otpauth, etiquetas de identificador, marcas de tarjeta,
Luhn, resúmenes, vencimientos y presentación. Reutiliza `bdots_textfmt`, `bdots_desk` y `bdots_more`.
El endpoint `botInsights` añade el campo `vault`; la sección «Vault» se muestra en los cuatro clientes.

## Replay de herramientas (28 adiciones + UI en 4 clientes)

`bdots_tool_replay.rs` añade 21 helpers puros y 7 constantes portados de `tool-step-calls.ts` de
**rakazo v0.14.0**: acotación de texto conservando inicio y fin, redacción de secretos y campos de
credenciales, recorte recursivo de argumentos, resultados retenidos, permiso de replay por trigger
y presupuesto de caracteres. Reutiliza `bdots_more`, `bdots_textfmt` y `bdots_desk`. El endpoint
`botInsights` añade el campo `toolreplay`; la sección «Tool replay» se muestra en los cuatro clientes.

## Limpieza de secretos (27 adiciones + UI en 4 clientes)

`bdots_secret_cleanup.rs` añade 20 helpers puros y 6 constantes portados de `secret-cleanup.ts` de
**rakazo v0.14.0**: ids de registro de secretos, claves de trabajo de limpieza, prefijos y tipos de
referencia, validación de columnas de titular, ventanas de tiempo y presentación. Reutiliza
`bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo `secretcleanup`; la sección
«Secret cleanup» se muestra en los cuatro clientes.

## Avatar de bot (22 adiciones + UI en 4 clientes)

`bdots_avatar.rs` añade 17 helpers puros y 5 constantes portados de `bot-avatar-colors.ts` de
**rakazo v0.14.0**: hash FNV-1a y PRNG determinista, expansión/canales hex, luminancia y contraste
WCAG, resolución de color de persona, tono e tinta del ojo,墨水 de burbuja e iniciales. Reutiliza
`bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo `avatar`; la sección
«Avatar» se muestra en los cuatro clientes.

## Proveedores de modelos (26 adiciones + UI en 4 clientes)

`bdots_providers.rs` añade 22 helpers puros y 4 constantes portados de `providers.ts` de
**agentes-chat 0.7.5**: catálogo de proveedores, detección de claves por prefijo, guess de
proveedor, placeholders, sitios de keys, flags de plan/billing/privacidad, model choices y
presentación. Reutiliza `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo
`providers`; la sección «Providers» se muestra en los cuatro clientes.

## Planes de código (23 adiciones + UI en 4 clientes)

`bdots_plans.rs` añade 19 helpers puros y 4 constantes portados de `plans.ts` de **agentes-chat
0.7.5**: resolución de planes por proveedor, modelos OpenCode Go, claves y patrones, sign-in,
Gemini personal, alias de modelos y presentación. Reutiliza `bdots_textfmt` y `bdots_desk`. El
endpoint `botInsights` añade el campo `plans`; la sección «Coding plans» se muestra en los cuatro
clientes.

## Cuentas de IA (25 adiciones + UI en 4 clientes)

`bdots_accounts.rs` añade 21 helpers puros y 4 constantes portados de `ai-accounts.ts` de
**agentes-chat 0.7.5**: estados de sign-in, agrupación de planes por identidad, logins usados,
acciones de cuenta existente, títulos y presentación. Reutiliza `bdots_textfmt` y `bdots_desk`.
El endpoint `botInsights` añade el campo `accounts`; la sección «Accounts» se muestra en los cuatro
clientes.

## Motor de cerebro (23 adiciones + UI en 4 clientes)

`bdots_engine.rs` añade 19 helpers puros y 4 constantes portados de `brain.ts` de **agentes-chat
0.7.5**: clases de motor y estado, resolución de brain/executor, estados de opción, líneas «what
thinks», modelos automáticos, nombres de computadora y presentación. Reutiliza `bdots_i18n`,
`bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo `engine`; la sección
«Engine» se muestra en los cuatro clientes.

## Selector de cerebro (23 adiciones + UI en 4 clientes)

`bdots_brain_picker.rs` añade 19 helpers puros y 4 constantes portados de `brain-picker.ts` de
**agentes-chat 0.7.5**: familias Claude, modelos gratis, descripciones con precio, texto de búsqueda,
opciones y grupos, líneas de plan, sign-in propio y presentación. Reutiliza `bdots_i18n`,
`bdots_localfmt`, `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo
`brainpicker`; la sección «Brain picker» se muestra en los cuatro clientes.

## Reglas de aprobación (24 adiciones + UI en 4 clientes)

`bdots_approval_rules.rs` añade 18 helpers puros y 6 constantes portados de `approval-rules.ts` de
**agentes-chat 0.7.5**: nombres de acciones, kinds recordados, reglas de comando, targets de lectura
SQL, scopes, cobertura de acciones, decisión de aprobación y presentación. Reutiliza `bdots_more`,
`bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo `approvalrules`; la sección
«Approval rules» se muestra en los cuatro clientes.

## Iteraciones (21 adiciones + UI en 4 clientes)

`bdots_iteration.rs` añade 16 helpers puros y 5 constantes portados de `turn_iteration_prep.py` de
**hermes-agent**: anclaje del turno, presupuesto de iteraciones y aviso único, neutralización de
filas fantasma de interrupción, emparejamiento de rondas de herramientas, steer y reembolsos por
reinicio. Reutiliza `bdots_more`, `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade
el campo `iteration`; la sección «Iteration» se muestra en los cuatro clientes.

## Recurrencia (23 adiciones + UI en 4 clientes)

`bdots_rrule.rs` añade 18 helpers puros y 5 constantes portados de `rrule.ts` de **agentes-chat
0.7.5**: frecuencias, validación de weekdays/horas/fechas, intervalos, setpos, conversión a cron,
nombres de weekdays, descripciones y zonas horarias. Reutiliza `bdots_i18n`, `bdots_textfmt` y
`bdots_desk`. El endpoint `botInsights` añade el campo `rrule`; la sección «Recurrence» se muestra
en los cuatro clientes.

## Autocompletado (26 adiciones + UI en 4 clientes)

`bdots_autofill.rs` añade 20 helpers puros y 6 constantes portados de `vault_login_classifier.py`
de **hermes-agent**: normalización de texto, tokens de autocomplete, clasificación de controles de
login, detección de OTP, selección del mejor campo de contraseña, clasificación de checkout y
presentación. Reutiliza `bdots_textfmt`, `bdots_desk` e `bdots_i18n`. El endpoint `botInsights`
añade el campo `autofill`; la sección «Autofill» se muestra en los cuatro clientes.

## Verificación al terminar (25 adiciones + UI en 4 clientes)

`bdots_verify.rs` añade 19 helpers puros y 6 constantes portados de `verification_stop.py` de
**hermes-agent**: política de verificación, tokens de configuración, clasificación de rutas de
código/prosa, directorios candidatos, formato acotado de rutas y estados, evidencia y decisión de
recordatorio. Reutiliza `bdots_more`, `bdots_desk` y `bdots_textfmt`. El endpoint `botInsights`
añade el campo `verify`; la sección «Verification» se muestra en los cuatro clientes.

## Pin de ventana de contexto (20 adiciones + UI en 4 clientes)

`bdots_context_pin.rs` añade 18 helpers puros y 2 constantes portados de `context_pin.py` de
**hermes-agent**: pins explícitos de ventana, detección de fallback, marcadores y sufijos de
display, metadatos locales de ventana anunciada, desacuerdo de pin y etiquetas. Reutiliza
`bdots_textfmt`, `bdots_localfmt`, `bdots_more`, `bdots_activity` y `bdots_desk`. El endpoint
`botInsights` añade el campo `contextpin`; la sección «Window pin» se muestra en los cuatro clientes.

## Tablas markdown (21 adiciones + UI en 4 clientes)

`bdots_md_tables.rs` añade 20 helpers puros y una constante portados de `markdown_tables.py` de
**hermes-agent**: detección de filas y divisores, anchos de display CJK/emoji, padding, renderizado
uniforme, wrapping, realineación y diseño vertical para tablas angostas. Reutiliza `bdots_desk`.
El endpoint `botInsights` añade el campo `mdtables`; la sección «Markdown tables» se muestra en los
cuatro clientes.

## Presupuesto de contexto (20 adiciones + UI en 4 clientes)

`bdots_context_select.rs` añade 17 helpers puros y 3 constantes portados de `context-selection.ts`
de **rakazo v0.14.0**: estimación neutral de tokens, overhead de framing, coste fijo, presupuesto
disponible, estrategias, protección de mensajes, ajuste del historial, estado de caché y marker de
omisión. Reutiliza `bdots_desk`. El endpoint `botInsights` añade el campo `contextselect`; la
sección «Context budget» se muestra en los cuatro clientes.

## Selector de uso (22 adiciones + UI en 4 clientes)

`bdots_picker.rs` añade 18 helpers puros y 4 constantes portados de `model_picker_usage.py` de
**hermes-agent**: fracciones de uso, estilos de gauge, barras `[||||      ]`, porcentaje usado,
duración hasta el reset, ordenación de modelos destacados, modelos gratis y etiquetas del picker.
Reutiliza `bdots_quota`, `bdots_desk` y `bdots_textfmt`. El endpoint `botInsights` añade el campo
`picker`; la sección «Usage picker» se muestra en los cuatro clientes.

## Paleta de comandos (22 adiciones + UI en 4 clientes)

`bdots_palette.rs` añade 18 helpers puros y 4 constantes portados de `messaging-commands.ts` y
`command-palette.tsx` de **rakazo v0.14.0**: comandos del dueño (yes/no/leave/stop en varios
idiomas), normalización de búsqueda, filtrado de bots y acciones, ranking por prefijo, páginas
recientes y presentación. Reutiliza `bdots_textfmt`, `bdots_desk`, `bdots_more` y `bdots_i18n`.
El endpoint `botInsights` añade el campo `palette`; la sección «Command palette» se muestra en los
cuatro clientes.

## Atajos de teclado (22 adiciones + UI en 4 clientes)

`bdots_shortcuts.rs` añade 18 helpers puros, un `ShortcutHost`, `KeyMods` y dos constantes de
`shell-shortcuts.ts` de **rakazo v0.14.0**: resolución de modificador primario, chords de cita,
comandos del shell, etiquetas de atajos, disponibilidad en web y presentación. Reutiliza
`bdots_i18n`, `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo `shortcuts`;
la sección «Shortcuts» se muestra en los cuatro clientes.

## Métricas eval y conexiones (41 adiciones + UI en 4 clientes)

Módulos con los que terminaron los agentes hijos T-86 y T-87:
- `bdots_eval_extra.rs`: 24 helpers puros y constantes de los evals de **hermes-agent**
  (static_metrics.py, goal_judge_wait.py): conteo de líneas, percentiles, umbrales, ciclos de
  importación y parseo de veredictos del juez.
- `bdots_connstate_extra.rs`: 12 helpers puros de `connection-context.ts` de **rakazo v0.14.0**:
  claves de conexión, proveedores Composio, recuperación y selección de conexiones para un run.

El endpoint `botInsights` añade los campos `evalextra` y `connextra`, con secciones «Eval metrics» y
«Connections extra» en Desktop, iOS, Android y TUI.

## Búsqueda rankeada (19 adiciones + UI en 4 clientes)

`bdots_search_extra.rs` es el módulo con el que terminó el agente hijo T-85: 12 helpers puros y
7 constantes portados del código de búsqueda de **agentes-chat 0.7.5** (fold con acentos, términos,
operadores `from:`/`in:`/`has:`, RRF, recency, vector literal y resumen). Reutiliza `bdots_search`
y `bdots_desk`. El endpoint `botInsights` añade el campo `searchextra`; la sección «Ranked search»
se muestra en los cuatro clientes.

## Contexto de memoria (22 adiciones + UI en 4 clientes)

`bdots_memoryctx.rs` añade 16 helpers puros, 3 constantes y un scrubber con estado portados de
`memory_context.py` de **hermes-agent**: fencing `<memory-context>`, sanitización de salida,
notas del sistema inyectadas, scrubber de deltas con cola de tag parcial, bloque de recall y dedup
de bullets repetidos. Reutiliza `bdots_more` y `bdots_desk`. El endpoint `botInsights` añade el
campo `memoryctx`; la sección «Memory context» se muestra en los cuatro clientes.

## Errores de API (24 adiciones + UI en 4 clientes)

`bdots_apierror.rs` añade 21 helpers puros y 3 constantes portados de `api_error_summary.py` de
**hermes-agent**: markers de parseo de stream y DNS, detección de entitlement xAI, prefijo HTTP,
coerción de detalles estructurados, clasificación (auth/rate/context/model/transient), retry,
redacción log-safe y resúmenes. Reutiliza `bdots_more`, `bdots_mailtext` y `bdots_desk`. El endpoint
`botInsights` añade el campo `apierror`; la sección «API errors» se muestra en los cuatro clientes.

## Historial (22 adiciones + UI en 4 clientes)

`bdots_history.rs` añade 21 helpers puros y una constante portados de `history_commentary.py` y
`message_content.py` de **hermes-agent**: proyección display-only de commentary, strip de `<think>`,
fases de items de Codex, flag `commentary_withheld`, aplanado de contenido y conteos. Reutiliza
`bdots_stream`, `bdots_mailtext`, `bdots_more` y `bdots_desk`. El endpoint `botInsights` añade el
campo `history`; la sección «History» se muestra en los cuatro clientes.

## Revisión en idle (24 adiciones + UI en 4 clientes)

`bdots_review.rs` añade 21 helpers puros y 3 constantes portados de `review_idle_queue.py` de
**hermes-agent**: modos de deferral, edad máxima, ciclo de vida de turns, quiet window, coalescing
por sesión conservando el tiempo original, age-out, gating de despacho, sufijos de sesión y
resúmenes. Reutiliza `bdots_desk`. El endpoint `botInsights` añade el campo `review`; la sección
«Review queue» se muestra en los cuatro clientes.

## Blueprints (25 adiciones + UI en 4 clientes)

`bdots_blueprint.rs` añade 22 helpers puros y 3 constantes portados de `blueprint_catalog.py` y
`blueprint_plugins.py` de **hermes-agent**: tipos de slot, validación de claves/namespaces/nombres,
horas `HH:MM`, placeholders de plantillas, presets de weekdays,表达式 cron, comandos slash, deep
links y resúmenes. Reutiliza `bdots_desk` y `bdots_textfmt`. El endpoint `botInsights` añade el
campo `blueprint`; la sección «Blueprint» se muestra en los cuatro clientes.

## Stream (22 helpers + UI en 4 clientes)

`bdots_stream.rs` añade 22 helpers puros portados de `stream_delivery.py` de **hermes-agent**:
filas retenidas, publicación del mensaje final, entrega de deltas, limpieza de `<think>`, dedup de
texto interim, commentary de Codex, propiedad del writer de stream, eventos y chunking.
Reutiliza `bdots_desk`. El endpoint `botInsights` añade el campo `stream`; la sección «Stream» se
muestra en los cuatro clientes.

## Locales y plurales (26 adiciones + UI en 4 clientes)

`bdots_i18n.rs` añade 24 helpers puros y 2 constantes portados de `packages/i18n` de
**agentes-chat 0.7.5**: registro de locales, nombres nativos/ingleses, tags Intl, inicio de semana,
scripts y dirección, resolución de tags de navegador (`pt-PT`, `zh-*`, `in`), formas plurales CLDR
y huecos de traducción. Reutiliza `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade
el campo `i18n`; la sección «Locale» se muestra en los cuatro clientes.

## Cuotas (25 adiciones + UI en 4 clientes)

`bdots_quota.rs` añade 24 helpers puros y una constante portados de `account_usage.py` de
**hermes-agent**: ventanas de uso, gauges en puntos base, etiquetas de reset, niveles de agotamiento,
scope de cuenta/modelo, ordenación de ventanas y estados de cuenta. Reutiliza `bdots_activity`,
`bdots_extra`, `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights` añade el campo `quota`; la
sección «Quota» se muestra en los cuatro clientes.

## Apariencia (28 adiciones + UI en 4 clientes)

`bdots_appearance.rs` añade 23 helpers puros y 5 constantes portados de `packages/ui-tokens` de
**rakazo v0.14.0**: preferencias de apariencia, resolución system/light/dark, paletas móvil y web,
nombres de variables CSS, escala tipográfica y de fuente, colores de bots y barras, contraste,
luminancia, mezcla y alpha. Reutiliza `bdots_textfmt` y `bdots_desk`. El endpoint `botInsights`
añade el campo `appearance`; la sección «Appearance» se muestra en los cuatro clientes.

## Conexiones, evaluación y búsqueda (40 adiciones + UI en 4 clientes)

Tres módulos puros creados en paralelo por agentes hijos (T-83/T-84/T-85 agotaron su tiempo y no
escribieron archivos, así que se completaron en esta sesión):

- `bdots_connstate.rs` (13 helpers + 1 constante) portado de `connection-context.ts` de **rakazo
  v0.14.0**: estados de conexión, frescura, backoff exponencial, selección por bot, conteos y
  etiquetas de canal.
- `bdots_eval.rs` (13 helpers) portado de los evals de **hermes-agent**: scores acotados, umbrales,
  veredictos, notas, promedio, mediana, tasa de aprobado y tolerancias.
- `bdots_search.rs` (13 helpers) portado de los helpers de búsqueda de **agentes-chat 0.7.5**:
  normalización de consultas, términos, coincidencias, relevancia, filtros, resaltado y resúmenes.

Reutilizan `bdots_desk`, `bdots_activity` y `bdots_more`. El endpoint `botInsights` añade los campos
`connstate`, `eval` y `search`; las secciones «Connections», «Evaluation» y «Search» se muestran en
los cuatro clientes.

## Correo y datos (24 helpers + UI en 4 clientes)

`bdots_mailtext.rs` añade 24 helpers puros y constantes portados de `mail/text.ts`,
`databases/text.ts` y `api-key-text.ts` de **agentes-chat 0.7.5**: bloques untrusted, recorte de
cuerpos y celdas, normalización y reglas de direcciones, mailbox de Gmail, filas acotadas y
detección/redacción de claves API. Reutiliza `bdots_textfmt`, `bdots_more`, `bdots_desk` y
`bdots_activity`. El endpoint `botInsights` añade el campo `mailtext`; la sección «Mail & data» se
muestra en los cuatro clientes.

## Notificaciones (27 helpers + UI en 4 clientes)

`bdots_notify.rs` añade 27 helpers puros portados de `notification_presentation.py`,
`warning_notifications.py`, `delivery.py` y `delivery_ledger.py` de **hermes-agent**: eventos
freeform, silenciado de diagnósticos, políticas de notificación, narración de silencio, ids de
obligación, errores de flood, backoff de reintento y estados de entrega con marcadores honestos.
Reutiliza `bdots_more`, `bdots_desk` y `bdots_activity`. El endpoint `botInsights` añade el campo
`notify`; la sección «Notifications» se muestra en los cuatro clientes.

## Markdown (27 helpers + UI en 4 clientes)

`bdots_markdown.rs` añade 27 helpers puros portados de `packages/ui/src/markdown.ts` de
**agentes-chat 0.7.5**: URLs seguras, spans de código/negrita, menciones, wikilinks, ids internos,
inline a prosa, listas, reglas, fences, encabezados, celdas y alineación de tablas, `<details>` y
bloques anchos. Reutiliza `bdots_textfmt`, `bdots_activity` y `bdots_desk`. El endpoint `botInsights`
añade el campo `markdown`; la sección «Markdown» se muestra en los cuatro clientes.

## Formato local (27 helpers + UI en 4 clientes)

`bdots_localfmt.rs` añade 27 helpers puros portados de `format.ts` de **agentes-chat 0.7.5**:
signos decimales y agrupación por locale, dinero, porcentajes, tokens cortos, aritmética civil de
días sin crate de fechas, conversión epoch ↔ ISO, reloj de 12/24 h, fechas cortas y largas,
días de la semana, etiquetas relativas, formas ordinales y resúmenes. Reutiliza `bdots_extra`,
`bdots_text`, `bdots_textfmt`, `bdots_desk` y `bdots_activity`. El endpoint `botInsights` añade el
campo `localfmt`; la sección «Local format» se muestra en los cuatro clientes.

## Higiene de texto (28 helpers + UI en 4 clientes)

`bdots_textfmt.rs` añade 28 helpers puros portados de `text.ts` y `html-text.ts` de
**agentes-chat 0.7.5**: slugs y handles con plegado de acentos, validación y extracción de correos,
corrección de dominios webmail, reglas de contraseña, parseo de importes, sentences y palabras,
excerpt, escape/decode de HTML, limpieza de caracteres invisibles y bidi, y resúmenes. Reutiliza
`bdots_activity` (shorten), `bdots_extra` (plain_text) y `bdots_desk`. El endpoint `botInsights`
añade el campo `textfmt`; la sección «Text hygiene» se muestra en los cuatro clientes.

Además se corrige la ruta histórica `bdots_more::shorten` con una reexportación desde
`bdots_activity`, para que los ~40 módulos que la usan no queden con una referencia rota.

## Presupuesto de contexto (23 helpers + UI en 4 clientes)

`bdots_agenteschat.rs` añade 23 helpers puros portados de **agentes-chat 0.7.5**: formatos de
contexto, ventanas de plan `[1m]`, ajuste de límites, claves y agrupación de timeline, ventanas de
placeholder, esfuerzos automáticos, timeouts, fallbacks y resúmenes. Reutiliza `bdots_activity` y
`bdots_desk`. El endpoint `botInsights` añade el campo `agenteschat`; la sección «Context budget»
se muestra en los cuatro clientes.

## Modelo de run (23 helpers + UI en 4 clientes)

`bdots_openbot.rs` añade 23 helpers puros portados de `agent-langgraph-ts` de **OpenBot-CopilotKit
v1.1.1**: esfuerzos de razonamiento (RUN_EFFORTS, Anthropic, Google), rangos y etiquetas, rutas de
gateway, threads de plan Claude, modelos forwardados, requiresResponsesApi, send-once y resúmenes.
Reutiliza `bdots_more` y `bdots_desk`. El endpoint `botInsights` añade el campo `openbot`; la sección
«Run model» se muestra en los cuatro clientes.

## OpenDots (23 helpers + UI en 4 clientes)

`bdots_opendots.rs` añade 23 helpers puros portados de los modelos compartidos de **OpenDots**:
validación de contenedores Learning, settings de entrega, prefijos de mensajes internos
(scheduled task / voice receipt), extracción de ids, iconos, reviews con estrellas y resúmenes.
Reutiliza `bdots_more` y `bdots_desk`. El endpoint `botInsights` añade el campo `opendots`; la
sección «Learning» se muestra en los cuatro clientes.

## Contexto (23 helpers + UI en 4 clientes)

`bdots_context.rs` añade 23 helpers puros portados de `context-pruning.ts` de **rakazo v0.14.0**:
herramientas que muestran estado de página, conteos a conservar, umbral de texto obsoleto,
normalización de límites, conteo de imágenes, detección de screenshots, decisiones de poda,
notas, iconos y resúmenes. Reutiliza `bdots_desk`, `bdots_more`, `bdots_text`. El endpoint
`botInsights` añade el campo `context`; la sección «Context window» se muestra en los cuatro clientes.

## Vivacidad (23 helpers + UI en 4 clientes)

`bdots_liveness.rs` añade 23 helpers puros portados de `activity_tracking.py` y
`delivery_outcome.py` de **hermes-agent**: estados de vivacidad, frescura y edad de actividad,
generaciones y fencing, cadencia de heartbeat, resultados de entrega de cron, errores, y
ensamblaje. Reutiliza `bdots_text`, `bdots_more`, `bdots_desk`. El endpoint `botInsights` añade el
campo `liveness`; la sección «Liveness» se muestra en los cuatro clientes.

## Dictado de voz (23 helpers + UI en 4 clientes)

`bdots_dictation.rs` añade 23 helpers puros portados del crate `mercury-voice` de **mercury-agent
1.5.4** (repo de referencia distinto de bdots): modelos y etiquetas de engine, URLs WebSocket,
detección de voz en frames PCM16, peaks y niveles, eventos parciales/finales, idiomas y titulares.
Reutiliza `bdots_more` y `bdots_desk`. El endpoint `botInsights` añade el campo `dictation`; la
sección «Voice dictation» se muestra en los cuatro clientes.

## Acceso público (23 helpers + UI en 4 clientes)

`bdots_access.rs` añade 23 helpers puros portados de `app-access.ts`, `app-store.ts`,
`apps-runtime.ts` y `email-routing.ts`: modos de enlace, colecciones visibles, validación de
nombres, limpieza de listas, solapamientos, acceso leído, callers, nombres de apps en vivo y
estado de routing de correo. Reutiliza `bdots_more`, `bdots_desk`, `bdots_extra`. El endpoint
`botInsights` añade el campo `access`; la sección «Public access» se muestra en los cuatro clientes.

## Bloques de mensaje (23 helpers + UI en 4 clientes)

`bdots_blocks.rs` añade 23 helpers puros portados de `message-parts.ts` y `guards.ts`: bloques de
texto/show/steps/event/approval, iconos, tonos, detección de lo que el bot dijo, origen del
mensaje, respuestas silenciosas, conteos y titular de transcript. Reutiliza `bdots_text`,
`bdots_more`, `bdots_activity`, `bdots_desk`. El endpoint `botInsights` añade el campo `blocks`
desde la última entrada del historial; la sección «Last message» se muestra en los cuatro clientes.

## Directorio (23 helpers + UI en 4 clientes)

`bdots_directory.rs` añade 23 helpers puros portados de `bot-cache.ts`, `email-directory.ts` e
`integrations.ts` del bdots actualizado: estados de caché de bots, conteos listos/sin leer/ocupados,
normalización de directorio, validación y partes de email, nombres y headers de integraciones,
razones de búsqueda, titulares y líneas. Reutiliza `bdots_more`, `bdots_text`, `bdots_desk`,
`bdots_extra` y `bdots_activity`. El endpoint `botInsights` añade el campo `directory`; la sección
«Directory» se muestra en los cuatro clientes.

## Estilo de prompt (23 helpers + UI en 4 clientes)

`bdots_prompts.rs` añade 23 helpers puros portados de `models.ts` y `prompt.ts` del bdots
actualizado: nombres de modelo, contexto, precios, líneas de check-in y rutina, conteo de
entradas reportadas, zona horaria, tipos de prompt (clock/watch), iconos, tonos, longitud,
instrucciones y ensamblaje. Reutiliza `bdots_desk`, `bdots_text`, `bdots_cron`, `bdots_more`,
`bdots_extra` y `bdots_fresh`. El endpoint `botInsights` añade el campo `prompts`; la sección
«Prompt style» se muestra en los cuatro clientes.

## Último bdots (35 helpers + UI en 4 clientes)

Tras actualizar el repo de referencia `fayazara/bdots` (commits `8cc548b..af2ecfb`), se portaron
35 helpers nuevos de sus fuentes recientes en `host/src/bdots_fresh.rs`: razones de error,
títulos de aprobación, rutas de skills aprendidas, notas de producto, perfiles demo, IDs de
receipt, nombres de apps, hints de navegador, clasificación de recursos, digest de bundles,
etiquetas de prompts, modelos de deployment, búsquedas y estados de checkout. Reutilizan los
validadores ya portados. El endpoint `botInsights` añade el campo `fresh`; la sección «Latest from
bdots» se muestra en los cuatro clientes.

## Perfil del agente (23 helpers + UI en 4 clientes)

`bdots_agent.rs` añade 23 helpers puros sobre el agente del bot: cuenta backend, modo, fast mode y
origen del catálogo, con normalización de cuentas, iconos, tonos, puntuación, titular, líneas y
resúmenes. Reutiliza `bdots_identity`, `bdots_tuning`, `bdots_desk` y `bdots_text`. El endpoint
`botInsights` añade el campo `agent` desde la configuración existente; la sección «Agent profile»
se muestra en los cuatro clientes.

## Ritmo de conversación (23 helpers + UI en 4 clientes)

`bdots_conversation.rs` añade 23 helpers puros sobre la mezcla de entradas de chat (mensajes,
respuestas, pensamientos, herramientas, planes, aprobaciones, avisos): etiquetas, iconos, tonos,
conteos, porcentajes, barras, ratios, detector de trabajo vs charla, titulares y resúmenes.
Reutiliza `bdots_text`, `bdots_activity` y `bdots_desk`. El endpoint `botInsights` añade el campo
`conversation` desde el `history` que el host ya consulta; la sección «Conversation» se muestra en
los cuatro clientes.

## Fallos recientes (23 helpers + UI en 4 clientes)

`bdots_failures.rs` añade 23 helpers puros sobre los errores recientes de herramientas: razones
legibles (reutilizando `bdots_extra::tool_result_error`), categorías (permiso, límite de tasa,
red, otro), iconos, tonos, conteos, porcentajes, barras, titulares y resúmenes. El endpoint
`botInsights` añade el campo `failures`, derivado del mismo `history` que usa `activity`; la
sección «Recent failures» se muestra en los cuatro clientes.

## Aprobaciones pendientes (23 helpers + UI en 4 clientes)

`bdots_approvals.rs` añade 23 helpers puros sobre las tarjetas de aprobación en espera: urgencia
por antigüedad, títulos y detalles (reutilizando `bdots_pure` y `bdots_text`), conteos, barras,
ordenación, titulares y resúmenes. El endpoint `botInsights` añade el campo `approvals` desde
`store.pending_approvals`; la sección «Approvals» se muestra en los cuatro clientes.

## Zonas horarias (23 helpers + UI en 4 clientes)

`bdots_timezone.rs` añade 23 helpers puros sobre las zonas horarias de las rutinas: etiquetas,
iconos, tonos, detección de zona local vs remota, conteos, porcentajes, barras, ordenación,
titulares y resúmenes. Reutiliza `bdots_cron`, `bdots_text`, `bdots_activity` y `bdots_desk`. El
endpoint `botInsights` añade el campo `timezone`, derivado de los `schedules` que el host ya
calcula; la sección «Time zones» se muestra en los cuatro clientes.

## Resumen ejecutivo (23 helpers + UI en 4 clientes)

`bdots_digest.rs` añade 23 helpers puros que condensan el estado del bot en siete cifras (salud,
trabajo reciente, semana, rutinas, memoria, sincronización y sugerencias), con formatos, iconos,
tonos, puntuación global, titular, orderedación y una línea resumen. Reutiliza `bdots_health`,
`bdots_advice`, `bdots_week`, `bdots_session`, `bdots_memory` y `bdots_text`. El endpoint
`botInsights` añade el campo `digest`, construido solo desde datos que el host ya calcula; la
sección «At a glance» se muestra en los cuatro clientes.

## Recomendaciones (23 helpers + UI en 4 clientes)

`bdots_advice.rs` añade 23 helpers puros que convierten los hallazgos existentes del bot en una
lista de sugerencias priorizadas (nombre, descripción, carpeta, modelo, confianza, presupuesto,
fallbacks, rutinas, conectores, skills, memoria, sincronización). Reutiliza `bdots_health`,
`bdots_profile`, `bdots_activity`, `bdots_memory`, `bdots_session` y `bdots_text`. El endpoint
`botInsights` añade el campo `advice`, construido solo desde datos que el host ya calcula; la
sección «Suggestions» se muestra en los cuatro clientes.

## Sesión y sincronización (23 helpers + UI en 4 clientes)

`bdots_session.rs` añade 23 helpers puros sobre el estado de sesión y sincronización: sesión
activa, revisión y marca de lectura, revisiones sin leer, barra de progreso, estado de archivo,
puntuación, etiquetas, titular, líneas y estados. Reutiliza `bdots_text`, `bdots_more` y
`bdots_activity`. El endpoint `botInsights` añade el campo `session` desde `BotRow` (session_id,
rev, read_rev, deleted); la sección «Session» se muestra en los cuatro clientes.

## Espacio de trabajo (23 helpers + UI en 4 clientes)

`bdots_workspace.rs` añade 23 helpers puros sobre el entorno de trabajo del bot: carpeta, comando
del agente, comando de verificación y perfil de navegador, con normalización de rutas y comandos,
puntuación de completitud, etiquetas, titular, líneas de display y estados. Reutiliza `bdots_text`,
`bdots_more` y `bdots_desk`. El endpoint `botInsights` añade el campo `workspace` desde
`config.cwd`, `config.command`, `config.verify_command` y `config.browser_profile`; la sección
«Workspace» se muestra en los cuatro clientes.

## Memoria (23 helpers + UI en 4 clientes)

`bdots_memory.rs` añade 23 helpers puros sobre la memoria del bot: switches de notas
compartidas y memoria de ejecución, detección de skills de memoria, puntuación, etiquetas,
titular, líneas de display y estados. Reutiliza `bdots_library`, `bdots_profile` y `bdots_text`.
El endpoint `botInsights` añade el campo `memory` desde `config.shared_memory`,
`config.harness_memory` y `config.skills`; la sección «Memory» se muestra en los cuatro clientes.

## Ajustes del modelo (21 helpers + UI en 4 clientes)

`bdots_tuning.rs` añade 21 helpers puros para las opciones de configuración ACP del modelo
(effort, reasoning, fast, verbosity): títulos, iconos, tonos, detectores on/off, conteos,
etiquetas de esfuerzo, titular, ordenación y ensamblaje. Reutiliza `bdots_desk`, `bdots_text` y
`bdots_more`. El endpoint `botInsights` añade el campo `tuning` desde `config.model_options` y
`config.fast_mode`, y la sección «Model tuning» se muestra en los cuatro clientes.

## Cuentas conectadas (23 helpers + UI en 4 clientes)

`bdots_connectors.rs` añade 23 helpers puros que clasifican los conectores del bot (chat, correo,
código, archivos, dinero, web), con títulos, iconos, tonos, conteos, porcentajes, barras,
duplicados, detectores de capacidad, titular y ensamblaje. Reutiliza `bdots_library`,
`bdots_more` y `bdots_activity`. El endpoint `botInsights` añade el campo `connectors` desde
`config.connectors` y la sección «Connected accounts» se muestra en los cuatro clientes.

## Identidad en el roster (23 helpers + UI en 4 clientes)

`bdots_identity.rs` añade 23 helpers puros sobre cómo aparece un bot: colores, formas y looks
(usando las constantes reales de `store::model`), banda del roster, sección, modo, rango, foto,
catálogo, visibilidad y notificaciones, además de puntuación, titular y ensamblaje. Reutiliza
`bdots_text` y `bdots_more`. El endpoint `botInsights` añade el campo `identity` desde la
configuración existente y la sección «Identity» se muestra en los cuatro clientes.

## Resiliencia y fallbacks (22 helpers + UI en 4 clientes)

`bdots_fallbacks.rs` añade 22 helpers puros sobre la cadena de agentes de respaldo y los
interruptores que mantienen al bot funcionando (modo rápido, ahorro, modelo de fondo): iconos y
tonos por posición, etiquetas de backend, detectores de modelo/comando, conteos, puntuación de
resiliencia, titular, barra, ordenación y ensamblaje. Reutiliza `bdots_desk`, `bdots_profile` y
`bdots_activity`. El endpoint `botInsights` añade el campo `resilience` desde `config.fallbacks`
y los switches, y la sección «Resilience» se muestra en los cuatro clientes.

## Confianza y aprobaciones (22 helpers + UI en 4 clientes)

`bdots_trust.rs` añade 22 helpers puros sobre el modo de permiso y las reglas de aprobación:
iconos/tonos de decisión y permiso, detectores de patrones anchos y comandos, conteos por
decisión, puntuación de confianza, etiquetas, titular, ordenación de reglas y ensamblaje.
Reutiliza `bdots_more`, `bdots_text` y `bdots_desk`. El endpoint `botInsights` añade el campo
`trust` desde `config.permission` y `config.approval_rules`, y la sección «Trust» se muestra en
los cuatro clientes.

## Biblioteca de skills (21 helpers + UI en 4 clientes)

`bdots_library.rs` añade 21 helpers puros para la biblioteca de skills: títulos, detectores de
script/referencia/asset, conteo y porcentajes por tipo, barras, duplicados, títulos distintos,
ordenación, "más útiles", titular, tono y ensamblaje de líneas. Reutiliza `bdots_desk`,
`bdots_text` y `bdots_more`. El endpoint `botInsights` añade el campo `library`, construido desde
`config.skills`, y la sección «Skill library» se muestra en los cuatro clientes.

## Resumen de rutinas (21 helpers + UI en 4 clientes)

`bdots_routines.rs` añade 21 helpers puros que resumen las rutinas de un bot: activas/pausadas,
programadas, próxima ejecución, porcentaje y barra de actividad, mezcla de disparadores (cron
vs evento), ordenación por proximidad, titular y tono. Reutiliza `bdots_cron`, `bdots_text` y
`bdots_activity`. El endpoint `botInsights` añade el campo `routineSummary`, construido desde el
mismo array `routines` que ya calcula el host (sin recalcular), y la sección «Schedule» se muestra
en los cuatro clientes.

## Resumen semanal (21 helpers + UI en 4 clientes)

`bdots_week.rs` añade 21 helpers puros que convierten la actividad diaria en tendencias,
picos, rachas, promedios y un titular en lenguaje natural. Reutiliza `bdots_activity`,
`bdots_text` y `bdots_profile`. El endpoint `botInsights` añade el campo `week` y la sección
«This week» se muestra en el Insights existente de los cuatro clientes.

## Perfil de capacidades (23 helpers + UI en 4 clientes)

`bdots_profile.rs` añade 23 helpers puros que resumen qué puede hacer un bot (computadora,
conectores, skills, rutinas, delegación, web, correo, memoria, agente, modelo, fallbacks,
verificación, modelo de fondo, perfil de navegador y reglas de aprobación). Reutiliza los
validadores de los módulos anteriores en vez de duplicarlos. El endpoint `botInsights` añade el
campo `profile` y la sección «Capabilities» se muestra en el Insights existente de los cuatro
clientes.

## Salud de configuración (23 helpers + UI en 4 clientes)

`bdots_health.rs` aporta 23 helpers puros que validan la configuración de un bot (nombre,
descripción, modelo, carpeta, skills, rutinas, presupuesto, conectores, nombre de secreto y slug)
y producen una puntuación, un titular y una lista ordenada de hallazgos. Reutiliza los validadores
ya portados en lugar de duplicarlos. El endpoint `botInsights` añade el campo `health`, y la
sección «Health» se renderiza dentro de la pantalla de Insights existente en Desktop, iOS,
Android y TUI.

## Timeline de actividad (23 helpers + UI en 4 clientes)

`bdots_activity.rs` añade 23 helpers puros para dar forma a la actividad reciente de un bot:
`kind_icon`, `kind_tone`, `is_write`, `call_detail`, `first_line`, `shorten`, `strip_ansi`,
`call_status`, `group_label`, `group_calls`, `merge_adjacent`, `count_by_kind`, `dominant_kind`,
`error_count`, `activity_headline`, `percent`, `bar_width`, `bucket_day`, `days_between`,
`day_label`, `daily_counts`, `window_start` y `window_span`. Todos tienen tests y todos son
llamados por `activity_view` en el endpoint `botInsights` — no hay `dead_code` nuevo.

El endpoint existing `botInsights` incorpora un campo `activity` con resumen, grupos de pasos,
tira diaria y hasta 12 pasos. La sección «Activity» se renderiza dentro de la pantalla de
Insights que ya existe en Desktop, iOS, Android y TUI, reutilizando sus componentes: no se
añadió ninguna pantalla ni método de host nuevo.

## Pantalla de insights

Los helpers puros ya tienen una superficie real: el método de solo lectura `botInsights {botId}`
(`host/src/api/bot_insights.rs`) devuelve los horarios descritos con `describe_cron`, el modelo y su
proveedor con `provider_of`, el uso diario con `compact_count` y los skills. La pantalla se añadió
a las cuatro clients: pestaña **Insights** en el inspector de Desktop, en los detalles de iPhone y
de Android, y página **Insights** en el TUI (`shift+←→`). Cada cliente solo renderiza lo que el host
calcula; el método no se reporta a analítica porque es una lectura.

## Verificación

- Desktop: `npm run typecheck` limpio; `npm test` → 834 tests, 806 pasan, 4 fallan, 24 omitidos.
  Los 4 fallos son de idioma del sistema (cadenas en español frente a las esperadas en inglés:
  `En cola`/`Queued`, `En marcha`/`Running`, `Escrito`/`Messaged` y un mensaje de timeout), no del
  código cambiado: se ejecutó con el locale español de esta máquina.
- Android: `:design:test :core:test` → BUILD SUCCESSFUL; `TabPillGeometryTest` 2/2.
- Host: `cargo fmt --check` limpio. `cargo test` no pudo completarse en este equipo: `aws-lc-sys`
  necesita NASM (se usó `AWS_LC_SYS_PREBUILT_NASM=1`) y el equipo tenía 0,45 GB libres por builds
  simultáneos de otros agentes, así que la compilación se interrumpió sin mensaje de error. Queda
  pendiente ejecutar `cargo test` en un entorno con memoria suficiente.
- iOS: `xcodebuild` no está disponible en Windows; los tests de CodyncKit no se ejecutaron aquí.

La rama está pusheada como `feat/bdots-50-mejoras` y el PR es
[Thndrr00/Codync#8](https://github.com/Thndrr00/Codync/pull/8) contra `main` (el fork no tiene rama `dev`).
El primer merge con `main` produjo un árbol híbrido inconsistente (el typecheck de Desktop fallaba
porque `main` y esta rama venían de linajes distintos). Se descartó ese merge y se rehízo la rama
como `main` + los commits de esta rama aplicados uno a uno: el PR quedó limpio, sin conflictos, y
`npm run typecheck` vuelve a pasar. En `mcp.rs`, `call` conserva sus cinco argumentos para el CLI y
`call_with_pruner` sirve al puente MCP. La tarjeta de `ask_user` lleva `askUserTool` para no
confundirse con las tarjetas `question` que `main` ya usa en `external/question.rs`. El PR sigue en
`UNSTABLE` (sin conflictos; checks pendientes).

Sobre más adiciones: el nodo de aprobación humana en flujos y el correo entrante por bot son
demasiado grandes para escribirlos sin poder compilar el host aquí; los skills de diseño son solo
documentación y no aportan comportamiento. Se dejan fuera a propósito, no por olvido.

## Puente iOS

`HostClient+Bdots.swift` reutiliza el único `HostClient.call` que ya usan las demás pantallas —no
crea un segundo transporte— para `listBotApps`, `createAppLink`, `revokeAppLink`, `deleteBotApp`,
`listOpenItems`, `listBookmarks`, `deleteBookmark` y `appRequest`. Android ya tenía el mismo puente
en `AppStoreBots.kt`/`MiniAppBridge.kt`; el de iOS usa los modelos de `BdotsModels.swift` y conserva
la CSP que devuelve el host para la vista web. Tests de decodificación en `BdotsBridgeTests.swift`
(sin ejecutar aquí: no hay `xcodebuild` en Windows).