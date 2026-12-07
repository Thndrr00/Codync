# Handoff: catálogo abierto y servicios

Para el agente que compila y prueba. Nada de esto se compiló en la sesión que lo escribió: el
`typecheck` y los tests Node del escritorio están en verde, y `cargo fmt --check` en las dos ramas,
pero el host, Android e iOS no se han compilado.

## Ramas

| Rama | Base | Commits | Contenido |
|---|---|---|---|
| `feat/services-panel` | 2.48 (`feat/openbot-marketplace`) | 30+ | Catálogo, Tools, 30 servicios con comprobación y actualización, Android/iOS Programs y Services, Linux (autostart, bandeja, detección) |
| `feat/open-toolbox` | 2.54 (`upstream/dev`) | 13 | Catálogo de 755 entradas, detección Nix/Linuxbrew/Guix, 10 motores arrancables, búsqueda por área |

Las dos tienen el mismo `catalog.toml` (hash idéntico) y árbol limpio. No se hizo push.

## Orden de prueba

1. **Host** (desde `feat/services-panel`):
   ```console
   cd host
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   Cubre: catálogo (ids/comandos, 10 motores), `setServiceUpdate`/`forget`, permisos de teléfono
   (`toolboxList`/`toolboxScan`/`servicesStatus`/`serviceCheck` permitidos a dispositivos; ejecutar y
   actualizar solo locales), nombre de cada servicio.
2. **Escritorio**:
   ```console
   cd apps/desktop
   npm run typecheck
   npm test
   ```
   Después, app en vivo: Tools (búsqueda por área, Show all, ruta al pasar el cursor), Services
   (Check all, Update command, Update, Update all), y Linux (arranque con la sesión, bandeja).
3. **Android** (JDK 21, SDK 37):
   ```console
   cd apps/android
   ./gradlew :core:test :app:testDebugUnitTest :app:assembleDebug :app:lintDebug
   ```
4. **iOS**:
   ```console
   cd apps/ios/Kit
   xcodebuild test -scheme CodyncKit-Package -destination 'platform=iOS Simulator,name=iPhone 16'
   ```
5. **E2E con un teléfono emparejado**: Extensions → Programs (escaneo inicial, búsqueda, Show all) y
   Services (Open, Check, Check all). El host debe ser el nuevo: uno antiguo responde Forbidden o
   “unknown method” y la app muestra el aviso de actualizar el computador.
6. **E2E de actualización**: en un servicio con release nueva, guardar un comando real (por ejemplo
   `cd /srv/app && docker compose pull && docker compose up -d`), pulsar Update, confirmar, revisar la
   salida y que la versión cambie. Repetir con Update all y dos servicios.

## Qué mirar

- **Services**: la cabecera cuenta direcciones (`n/31`); hay búsqueda por nombre, id, dirección o error y
  las filas urgentes van primero; Check all comprueba a la vez; el comando se guarda por instancia;
  Update solo aparece con release nueva y comando; la salida se abre en un diálogo; la versión se vuelve
  a preguntar. Copiar y Borrar la dirección están a un clic, y **Usar la predeterminada** repone la del
  gateway. Una dirección que solo es la predeterminada no se comprueba sola.
- **Tools**: búsqueda por área/nombre/nota/licencia/veredicto; cada área muestra `instaladas/total`;
  la primera visita escanea sola; el tooltip de la versión da la ruta; una tarjeta **Running engines**
  arriba lista los motores en marcha con **Open**.
- **Programs (teléfono)**: mismo catálogo y filtros, solo lectura.
- **Services (teléfono)**: lista con nombre, dirección (host:puerto), versión y hora del chequeo; Open abre la
  página dentro de Codync con la sesión de la app o la propia de la cuenta (en iPhone una sesión
  guardada aparte, en Android el navegador del teléfono), y el icono de safari la abre en el
  navegador; recargar y «en el computador» están en la misma hoja; Check/Check all. La lista se puede
  buscar y recuerda la sesión elegida por servicio. Sin editar dirección ni actualizar.
- **OmniRoute**: la tarjeta del bot abre su Dashboard en una ventana de Codync mientras el host
  confirme que el puerto es OmniRoute; si no está instalado muestra `npm install -g omniroute` con
  Copiar y Documentación; si se borró su dirección, el aviso manda a Ajustes → Servicios, donde
  **Usar la predeterminada** la repone. En el teléfono la entrada dice «en el computador».
- **Límite de 10 minutos de una actualización**: termina la línea y los procesos que arranca ella
  (su grupo en Unix, el árbol con `taskkill /T` en Windows); un stack de contenedores o una unidad de
  systemd que gestiona otro proceso sigue vivo.
- **Linux**: `~/.config/autostart/codync.desktop` (o `codync-dev.desktop`); en AppImage el `Exec` usa
  `APPIMAGE`; el icono de bandeja usa el icono de la app.

## Límites conocidos (no son fallos de la prueba)

- Los servicios **no** se ejecutan como contenedores de Codync: son ventanas a instancias tuyas. El
  comando de actualización es una línea de shell que escribe la persona y corre en el computador, con
  confirmación y límite de 10 minutos; no hay rollback, auditoría ni actualización programada.
- La actualización solo funciona si el servicio tiene comando guardado.
- En el teléfono, Services es de solo lectura; el comando y la actualización son locales.
- El TUI no tiene páginas de Tools/Services; usa `codync-host tools` y `codync-host services`.
- Un host anterior a estos cambios no conoce los métodos del catálogo; la app muestra el aviso.

## Al fusionar

- Resolver conflictos con `feat/linux-parity` (toca `apps/desktop/src/main/tray.ts`, `login-item.ts` y
  documentación de Linux) y con cualquier trabajo de servicios.
- Subir versión solo si el merge va a `main`; las notas 2.48 de `apps/ios/WhatsNew.md` y
  `apps/android/WhatsNew.md` ya describen Programs y Services. Si la versión cambia, mover o duplicar
  esas viñetas.
- No commitear `out/`, `target/`, `node_modules` ni los artefactos de build.

## Mapa rápido

| Qué | Dónde |
|---|---|
| Catálogo | `host/src/toolbox/catalog.toml`, `catalog.rs`, `detect.rs`, `engines.rs` |
| Servicios | `host/src/services.rs`, `host/src/api/host.rs`, `apps/desktop/src/shared/services.ts`, `views/settings/ServicesSettings.tsx` |
| Tools | `views/settings/ToolsSettings.tsx`, `host/src/toolbox_cli.rs` |
| Android | `ToolCatalog.kt`, `ServicesSection.kt`, `ServiceCatalog.kt`, `MarketplaceView.kt` |
| iOS | `ToolCatalog.swift`, `ServiceCatalog.swift`, `ToolsTab.swift`, `ServicesTab.swift` |
| Linux | `apps/desktop/src/main/autostart.ts`, `login-item.ts`, `tray.ts` |
