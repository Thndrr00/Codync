# Estado de las 50 propuestas

Actualizado: 2026-11-30. Base: `257a8fd8a`. Rama: `feat/opendesign-integration`.

Esta página es el parte de integración de [las próximas 50 propuestas](next-50-proposals.md).
No sustituye al backlog: registra qué está integrado, qué límites quedan y qué falta verificar.

## Integrado por grupos

| Propuestas | Estado | Merge |
| --- | --- | --- |
| 1-5 Atención y conversación | Inbox con revisión de artifacts, hilos/forks, respuestas guardadas, outline (incluido TUI) y vistas guardadas compartidas | `ae5d26639` |
| 6-10 Equipos y control | Roles/permisos, tablero, handoff con cierre de tarjeta, sala de control y paridad Android | `76fd8bf15`, `477b91ded` |
| 11-15 Rutinas | Planificador, pipelines, inspector/replay de webhooks, plantillas y comparador | `51f72d8db` |
| 16-20 Memoria | Grafo/editor, procedencia de creencias, benchmark, contexto y knowledge packs | `eadb4cc0f` |
| 21-25 Diseño | Sala de revisión, aprobación de artifacts, colecciones, navegador de estudio y brand kits | `82d68ad12` |
| 26-30 Archivos | File manager, snapshots, panel Git, terminales y salud/limpieza | `b27dbe59c`, `a5365dab7` |
| 31-35 Servicios | ComfyUI gestionado, salud de conectores, bóveda, cola de plugins y panel ACP | `db442d662` |
| 36-40 Seguridad | Centro de seguridad, backup cifrado, export/import de cuenta, mapa de privacidad y require sign-in | `575a148cc`, `f3d2873b2` |
| 41-45 Multi-dispositivo | Cola offline, borradores/lectura sincronizados, command palette, reglas de notificación y push/Live Activities/widgets | `d4d11030f` |
| 46-50 Producto | Suscripción cloud (host, clientes y migración; backend/facturación pendientes), llamadas, reporte de problemas, accesibilidad y SDK/webhooks | `11e36efd3` |

## Límites conocidos

- **46 Suscripción cloud:** el host y los cuatro clientes ya tienen plan, estados, límites, uso, alta de migración
  y el adaptador local; el adaptador de un proveedor real y la fila D1 con su webhook de facturación siguen
  pendientes de elegir backend/proveedor. Ver [Codync Cloud](../features/managed-cloud.md).
- **47 Llamadas:** transcripción, resumen, acciones, notas y búsqueda; la atribución de artifacts
  por turno y el coste solo aparecen si el agente los reporta.
- **48 Reporte de problemas:** host, escritorio, iPhone y Android con consentimiento y correlación;
  falta la hoja de reporte en TUI y la correlación de crashes locales de móvil.
- **49 Accesibilidad/localización:** auditoría, RTL árabe y catálogos ampliados; las pasadas reales
  de VoiceOver/TalkBack/Dynamic Type no se ejecutaron.
- **50 SDK/API:** webhooks firmados, OpenAPI ampliado y SDK JS tipado; el OpenAPI no enumera todos
  los métodos del host y el SDK sigue siendo privado para plugins externos.
- **37/38/40 Seguridad:** los flujos de backup, el primer import en iPhone/escritorio y la migración
  de pairing están corregidos e integrados; queda verificarlos compilando y ejecutando. El despliegue
  de cloud (buckets R2, migración `0008_backups.sql`, `deploy:dev`/`deploy:main`) sigue siendo manual.
  Los fallos de un backup programado se escriben solo en el log del host.
- **11/13/15 Rutinas:** el planificador, el replay de webhooks y la comparación tienen la funcionalidad
  principal; faltan casos límite y pruebas de integración.
- **45 Multi-dispositivo:** el terminal no tiene editor de reglas de notificación; el widget de
  rutinas de Android se refresca en segundo plano y no tiene galería de configuración.
- Los teléfonos son de solo lectura en brand kits y en la edición del estudio; el escritorio conserva
  las acciones.

## Verificación hecha

- `cargo fmt --check` pasa en `host/` sobre la rama integrada.
- El documento OpenAPI se extrajo y se parseó como JSON válido; la tabla de métodos quedó sin
  duplicados.
- Cada merge se revisó para no perder ninguno de los dos lados; los conflictos de WhatsApps, TUI y
  registros se resolvieron conservando ambas intenciones.
- No se compiló, ni se ejecutaron tests, typecheck, Xcode, Gradle, simuladores ni apps, por la
  restricción de la tarea.

## Verificación pendiente

1. `cd host && cargo test && cargo clippy --all-targets -- -D warnings`.
2. `cd apps/desktop && npm run typecheck && npm test`.
3. `cd apps/ios/Kit && xcodebuild test -scheme CodyncKit-Package -destination 'platform=iOS Simulator,name=<iPhone>'`.
4. `cd apps/android && ./gradlew :core:test :app:testDebugUnitTest :app:assembleDebug :app:lintDebug`.
5. E2E en macOS, Linux y Windows; iPhone/Android en simulador para las pantallas nuevas.
6. Regenerar el bundle de demo del escritorio (`npm run build:demo`) si se publica la demo.

## Worktrees de los grupos

Cada grupo conserva su worktree y su rama en `C:\Users\Edwin Villeda\Documents\Codync-worktrees\`:
`proposals-attention`, `proposals-product`, `proposals-security`, `proposals-routines`,
`proposals-memory`, `proposals-design`, `proposals-teams`, `proposals-files`,
`proposals-services`, `proposals-crossdevice`.
