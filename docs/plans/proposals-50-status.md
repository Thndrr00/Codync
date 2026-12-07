# Estado de las 50 propuestas

Actualizado: 2026-12-01. Base: `257a8fd8a`. Rama: `feat/opendesign-integration`, HEAD `68a494771`.

Esta página es el parte de integración de [las próximas 50 propuestas](next-50-proposals.md).
No sustituye al backlog: registra qué está integrado, qué límites quedan y qué falta verificar.

## Integrado por grupos

| Propuestas | Estado | Merge / commits |
| --- | --- | --- |
| 1-5 Atención y conversación | Inbox con revisión de artifacts, hilos/forks, respuestas guardadas, outline (incluido TUI) y vistas guardadas compartidas | `ae5d26639` |
| 6-10 Equipos y control | Roles/permisos, tablero, handoff con cierre de tarjeta, sala de control y paridad Android | `76fd8bf15`, `477b91ded` |
| 11-15 Rutinas | Planificador, pipelines, inspector/replay de webhooks, plantillas y comparador, con pruebas de atomicidad y replay | `51f72d8db`, `84f504fa8` |
| 16-20 Memoria | Grafo/editor, procedencia de creencias, benchmark, contexto y knowledge packs | `eadb4cc0f` |
| 21-25 Diseño | Sala de revisión, aprobación de artifacts, colecciones, navegador de estudio y brand kits | `82d68ad12` |
| 26-30 Archivos | File manager, snapshots, panel Git, terminales y salud/limpieza, con límites de 100 MiB y SHA-256 | `b27dbe59c`, `a5365dab7` |
| 31-35 Servicios | ComfyUI gestionado, salud de conectores, bóveda, cola de plugins y panel ACP | `db442d662` |
| 36-40 Seguridad | Centro de seguridad, backup cifrado, export/import de cuenta, mapa de privacidad y require sign-in | `575a148cc`, `f3d2873b2` |
| 41-45 Multi-dispositivo | Cola offline, borradores/lectura sincronizados, command palette, reglas de notificación (incluida TUI), push/Live Activities/widgets | `d4d11030f`, `6baaac8f4` |
| 46-50 Producto | Suscripción cloud, llamadas, reporte de problemas, accesibilidad y SDK/webhooks | `5ca9172ac`, `ee540e111` |

La versión del proyecto es **2.56.0** en `host/Cargo.toml`, `apps/desktop/package.json` y
`apps/project.yml` (con sus lockfiles).

## Correcciones de auditoría

- **P0 compilación:** `host/src/teams/roles.rs` envolvía un `Result` en `Ok` (`ff916729f`).
- **P0 compilación TUI:** `analytics.rs` no cubría `Subscription`, `Report` y `Notifications`
  (`68a494771`).
- **P1 permisos:** comandos/terminal/archivos/snapshots del panel de computadora, `deleteEntry`,
  proxies y `markRead` ahora comprueban el rol; `lead()` y `tasks::owner()` fallan cerrado.
- **P1 notificaciones:** Android solo ofrece `allow_once`/`reject_once` en línea; iOS separa la
  categoría `paused`.
- **Cloud:** `deleteBackup` respeta la fila D1; `0009` conserva los backups sin dueño para el sweep.
- **Idiomas:** las diez catalanas se unieron sin perder claves; el árabe sigue siendo parcial.
- **Test Android:** `PushDigestTest` usa los kinds de un solo uso y cubre `allow_always`.

## Límites conocidos

- **46 Suscripción cloud:** el host y los cuatro clientes tienen plan, estados, límites, uso y alta de
  migración, con un adaptador local y una interfaz de provisión. El adaptador de un proveedor real,
  la facturación y la tabla D1 con su webhook siguen pendientes de elegir backend/proveedor.
- **47 Llamadas:** transcripción, resumen, acciones, notas y búsqueda; la atribución de artifacts
  por turno y el coste solo aparecen si el agente los reporta.
- **48 Reporte de problemas:** host, escritorio, iPhone, Android y hoja TUI con consentimiento,
  captura y correlación; la captura automática de crashes locales de móvil sigue sin ejercitarse.
- **49 Accesibilidad/localización:** auditoría, RTL y catálogos; las cadenas nuevas del reporte/turno
  llegaron con `?` en varias lenguas y el árabe es parcial. Faltan las pasadas reales de
  VoiceOver/TalkBack/Dynamic Type.
- **50 SDK/API:** OpenAPI enumera los métodos reales y el SDK ya no es privado; tiene `tsconfig`,
  `npm run typecheck`, `npm test` y CI propio, y los webhooks de eventos prueban la entrega real
  (firma, reintento y backoff) contra un receptor HTTP local. Cada host admite varias suscripciones
  y los seis tipos de evento (bot, entry, artifact, routine, approval, report) desde escritorio y TUI.
- **37/38/40 Seguridad:** código corregido; el despliegue cloud (R2, `0008`/`0009`, `deploy:dev` y
  `deploy:main`) sigue siendo manual y los fallos de backup programado solo van al log del host.
- Los teléfonos son de solo lectura en brand kits y en la edición del estudio; el escritorio conserva
  las acciones.

## Mejoras posteriores (31-50)

- **Servicios 41-45** ya en esta rama: bootstrap de ComfyUI con checksum, `test all` con reintentos,
  caducidad y metadatos de credenciales, riesgo y diff lado a lado de plugins, y enlaces upstream de
  adaptadores ACP.
- **Diseño 46-50** en curso: historial de brand kits, diff de tokens, anotaciones móviles, vista
  previa de colecciones y búsqueda en el estudio.

Checklist de release y compatibilidad: [guía de release](../guides/release-checklist.md).

## Verificación hecha

- `cargo fmt --check` pasa en `host/`.
- `ACTIONS` 42/42 y el documento OpenAPI se parsea como JSON válido, sin métodos duplicados y con
  una fila por método.
- No quedan marcadores de conflicto.
- No se compiló, ni se ejecutaron tests, typecheck, Xcode, Gradle, simuladores ni apps.

## Verificación pendiente

1. `cd host && cargo test && cargo clippy --all-targets -- -D warnings`.
2. `cd apps/desktop && npm run typecheck && npm test`.
3. `cd apps/ios/Kit && xcodebuild test -scheme CodyncKit-Package -destination 'platform=iOS Simulator,name=<iPhone>'`.
4. `cd apps/android && ./gradlew :core:test :app:testDebugUnitTest :app:assembleDebug :app:lintDebug`.
5. `cd cloud && npm test && npm run typecheck`; migraciones `0008`/`0009` y `deploy:dev`/`deploy:main`.
6. E2E en macOS, Linux y Windows; iPhone/Android en simulador para las pantallas nuevas.
7. Regenerar el bundle de demo del escritorio (`npm run build:demo`) si se publica la demo.
