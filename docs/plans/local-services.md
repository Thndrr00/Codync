# Plan: services the host runs (Gitea first)

Fecha: 2026-11-29 · Rama: `feat/services-panel`

Hoy los servicios son **Solo URL**: Codync guarda su dirección, su modo de sesión y sus
comprobaciones de versión, pero el servidor lo ejecuta y lo actualiza la persona. Eso deja tres cosas
fuera de alcance: crear la cuenta local sola, arrancar el servicio desde Codync y aplicarle la
actualización desde la carpeta local. Gitea es el primero que puede cambiar eso: **un binario, SQLite
y una carpeta**, sin Postgres ni Redis.

## Qué se reutiliza

| Pieza | Dónde | Para qué |
|---|---|---|
| Runner de motores | `host/src/toolbox/engines.rs` | Arrancar un proceso, esperar su puerto, carpeta de datos, log y parada. Se generaliza a un `Program { command, args, port, env }` en vez de depender del catálogo. |
| Detección | `host/src/toolbox/detect.rs` | Encontrar el binario en `~/.codync/services/<id>/` o en `PATH`. |
| Comprobación de versión | `host/src/services.rs` | `check` ya pregunta la versión y la última release; se añade la del binario local (`gitea --version`). |
| Aprobación | `chat::manage::approve` | La primera instalación y la actualización piden tarjeta. |
| Bóveda | `market::vault` | La contraseña del administrador local, generada y guardada cifrada. |
| Ventana | `apps/desktop/src/main/services.ts` | Ya abre el servicio en su partición; con `mode: local` apunta a `http://127.0.0.1:<puerto>`. |

## Modelo

`service.<id>` gana dos campos: `mode` (`url` | `local`) y, en local, `path`, `port` y `version`.
La UI de Services muestra, según el modo:

- **URL**: lo de hoy.
- **Local**: **Instalar** (elige o descarga el binario), **Iniciar**, **Parar**, **Abrir**, la versión
  y **Actualizar**.

## Gitea, paso a paso

1. **Instalar**: descargar la release del binario para la plataforma (o usar uno que la persona
   indique) a `~/.codync/services/gitea/gitea(.exe)`; datos en `~/.codync/services/gitea/data`.
2. **Primer arranque**: `gitea web` con `GITEA_WORK_DIR` y `GITEA_CUSTOM` en esa carpeta, puerto
   libre desde 3000, config `app.ini` con SQLite y sin registro abierto.
3. **Cuenta local**: `gitea admin user create --admin --username codync --password <aleatoria>
   --email codync@local`, la contraseña a la bóveda. La ventana abre en `/user/login` y el host
   rellena usuario y contraseña con `executeJavaScript` una vez por sesión; a partir de ahí la
   cookie de la partición mantiene la sesión (eso es el "login automático local"). El modo
   **Su cuenta** sigue disponible y no crea nada.
4. **Actualizar**: `gitea --version` contra la última release; si hay una nueva, descargar a
   `gitea.new`, parar, respaldar `data/`, renombrar y arrancar; si no arranca, volver al binario
   anterior. **Buscar actualización** y el interruptor automático son los de `services.rs`, con la
   fuente local cuando existe.
5. **Desinstalar**: parar y ofrecer conservar `data/`.

## Lo que NO se promete

- Penpot, Outline, Immich, Vaultwarden, Karakeep y Uptime Kuma siguen siendo URL: necesitan
  Postgres/Redis o varios procesos. Entran cuando exista un runner con base de datos empaquetada.
- No se descargan binarios sin que la persona lo pida: instalar y actualizar son acciones con tarjeta.

## Fases

| Fase | Qué | Aceptación |
|---|---|---|
| 1 | `Program` genérico extraído de `engines.rs`, con tests | Un motor del catálogo y un Gitea de prueba arrancan y paran igual |
| 2 | `mode: local` en `services.rs`, instalar y arrancar Gitea | En una máquina sin Gitea, Instalar y Abrir deja el panel de Gitea en la ventana |
| 3 | Cuenta local automática | La ventana abre con sesión de administrador; "Su cuenta" no crea nada |
| 4 | Actualización con respaldo y vuelta atrás | Una versión anterior se actualiza y, si el binario nuevo falla, vuelve |
| 5 | Pruebas y límites | Instalar sin red, puerto ocupado, datos de una versión anterior, desinstalar conservando datos |
