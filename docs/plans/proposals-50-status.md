# Estado de las 50 propuestas

Actualizado: 2026-11-30. Base: `257a8fd8a`, rama `feat/opendesign-integration`.

Esta página es el parte de integración de [las próximas 50 propuestas](next-50-proposals.md).
No sustituye al backlog: registra qué está commiteado, qué quedó a medias y dónde seguir.

## Integrado en esta rama

| Propuesta | Estado | Commit de origen |
| --- | --- | --- |
| 1 Bandeja de atención | Host y escritorio; faltan iPhone, Android y TUI | `fa8a48d5d` |
| 3 Respuestas guardadas | Los cuatro clientes | `38e6ecdfa` |
| 16 Grafo y editor de memoria | Los cuatro clientes | `cbe38c279` |
| 21 Sala de revisión de diseño | Los cuatro clientes | `58d207a60` |
| 22 Aprobación de artifacts | Exportar/publicar bloqueado hasta aprobar | `28a032d89` |
| 23 Colecciones inteligentes | Reglas vivas por estado, tipo, bot, etiqueta y fecha | `ff28bc048` |
| 24 Navegador del estudio | iPhone, Android y TUI en solo lectura | `1384250f8` |
| 36 Centro de seguridad | Host, escritorio, TUI y Android; falta iPhone | `558a977a9` |
| 39 Mapa de datos y privacidad | Host, escritorio, TUI y Android; falta iPhone | `558a977a9` |
| 47 Transcripciones de llamadas | Búsqueda de transcripciones y decisiones; faltan notas/acciones | `6b7494060` |
| 49 Accesibilidad y localización | Parcial: textos y pruebas estáticas; faltan auditorías y RTL | `f4cbbba50` |
| 50 SDK/API y webhooks | Webhooks firmados y OpenAPI; falta SDK tipado | `f51d8896d` |

Los merges `3eccf0619`, `bab93eaa1`, `d73b5f136`, `ca4e77bf9` y `086a56a2a`
integran esas ramas; `ca618c88f` ordena los módulos tras los merges.
`cargo fmt --check` pasa. No se compiló ni se ejecutaron tests, por la restricción de la tarea.

## Trabajo en curso, sin integrar

Cada grupo tiene su worktree y su rama, cortados de `257a8fd8a`:

- `C:\Users\Edwin Villeda\Documents\Codync-worktrees\proposals-attention`
  (`feat/proposals-attention`): 2 commits; la bandeja TUI quedó sin commit. Faltan
  hilos/forks (2), mapa de conversación (4) y vistas guardadas del roster (5).
- `...\proposals-product` (`feat/proposals-product`): 3 commits; accesibilidad sin
  commit. Faltan suscripción cloud (46), reporte de problemas (48), notas de llamada
  (47) y el SDK (50).
- `...\proposals-security` (`feat/proposals-security`): 1 commit; centro de seguridad
  iOS y export/import de cuenta sin commit. Faltan backup cifrado (37), export/import
  completo (38) y las fases finales de require sign-in (40).
- `...\proposals-routines` (`feat/proposals-routines`): sin commits; el planificador
  de carga (11) está a medias. Faltan pipelines (12), inspector/replay de webhooks
  (13), plantillas (14) y comparador de ejecuciones (15).
- `...\proposals-memory` (`feat/proposals-memory`): 1 commit; benchmark, contexto y
  knowledge packs sin commit. Faltan procedencia de creencias (17) y cerrar 18-20.
- `...\proposals-design` (`feat/proposals-design`): 4 commits integrados; falta el
  brand kit workspace (25). El worktree está limpio.

Los cuatro grupos que nunca arrancaron tienen rama vacía en `257a8fd8a`:
`feat/proposals-teams` (6-10), `feat/proposals-files` (26-30),
`feat/proposals-services` (31-35) y `feat/proposals-crossdevice` (41-45).

## Bloqueo actual

Los límites de los agentes se agotaron a mitad de los grupos:

- Claude Code: sesión al 100%; vuelve a las 20:20 (America/Mexico_City). Semana al 85%.
- Codex: sesión al 100%; vuelve sobre las 20:24. Semana al 73%.
- OpenCode no puede abrir sesiones hijas en este equipo (`POST /session` 405).
- Deska Harness devuelve 503.

Al volver el cupo, continuar cada worktree con un agente que lea `git status` y
`git diff`, conserve lo escrito, termine las propuestas que faltan y commitee por
rebanadas. No compilar ni lanzar apps; escribir tests sin ejecutarlos.

## Verificación pendiente

- `cargo fmt --check`: pasa en la rama integrada.
- Sin `cargo check`, tests de host, typecheck de escritorio, Gradle, Xcode ni e2e.
- Revisar conflictos semánticos de los merges (especialmente `host/src/api/mod.rs`,
  `host/src/api/host.rs`, `host/src/tui/manage/mod.rs` y los `WhatsNew.md`).
- Actualizar este parte y el backlog cuando cada grupo cierre.
