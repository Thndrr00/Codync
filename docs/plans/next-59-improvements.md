# Las próximas 60 mejoras

Estado: **en ejecución**, 2026-12-01. Rama base: `57204e5a1` (`feat/opendesign-integration`).

Regla: no compilar ni lanzar apps; reutilizar APIs, modelos y componentes existentes; cada mejora deja
tests escritos (sin ejecutar), docs y notas de phone cuando cambia algo visible.

## A. Localización y accesibilidad (1-5)

1. Sustituir los valores con `?` de las cadenas nuevas de reporte/turno en de/es/fr/ja/ko/pt-BR/ru/zh-Hans/zh-Hant por traducción real o inglés fuente; test que rechace `?` en valores no fuente.
2. Completar el catálogo árabe de las pantallas nuevas (brand kits, extensions health, report, team, routine tools, saved replies, subscription) con cadenas seguras para RTL.
3. Añadir etiquetas e hints de accesibilidad a cada botón/toggle nuevo de reporte, suscripción, brand kits y equipo (SwiftUI, Compose, React).
4. Soportar Dynamic Type en las hojas nuevas (reporte, suscripción, brand kits) y probar el layout a XXL.
5. Añadir recorrido solo con teclado y foco atrapado en los diálogos nuevos de escritorio, con test estático.

## B. Paridad TUI (6-10)

6. Añadir asignación de rol y creación/edición de tarjetas al equipo en TUI (hoy es solo lectura).
7. Añadir envío y cierre de handoff desde la pantalla de equipo de TUI.
8. Añadir acciones de suscripción en TUI (reintentar provisión, preparar migración) con confirmación.
9. Registrar Report, Notifications, Subscription y Brand kits en la paleta/ayuda y el footer de TUI.
10. Tests de routing de teclas, estados vacío/error y refresco de las pantallas TUI nuevas.

## C. Cloud y backups (11-15)

11. Añadir `lastError` a `backupStatus` y mostrarlo en los cuatro clientes; registrar y reintentar fallos programados.
12. Exponer `deleteBackup` en escritorio, iPhone, Android y TUI con confirmación.
13. Añadir el paso de recuperación de clave al asistente de restore y su test de cliente.
14. Añadir `0010_backups_owner` con backfill e índice; documentar `0008`/`0009`/`0010`.
15. Añadir sweep testeado de objetos R2 huérfanos y un comando dry-run.

## D. SDK, API y webhooks (16-20)

16. Añadir `tsconfig`, `npm run typecheck`, `npm test` y CI para `sdk/javascript`.
17. Permitir varias suscripciones de webhook por host y su gestión en los clientes.
18. Añadir eventos de rutina, aprobación y reporte a los webhooks, con tests.
19. Probar entrega real contra un receptor HTTP local: firma, reintento y backoff.
20. Generar el OpenAPI completo desde `METHODS` y test que cada método tenga fila.

## E. Equipos (21-25)

21. Añadir vista de auditoría del equipo (quién cambió roles/tarjetas) con filtros.
22. Añadir plantillas de rol (owner/editor/operator/reader) y aplicación en lote.
23. Añadir auto-selección de handoff entre computadoras con señal de carga remota o documentar el límite.
24. Añadir filtros, orden y vistas guardadas al tablero de equipo.
25. Tests de escalada de rol, cierre de handoff y recuperación del tablero.

## F. Atención y chat (26-30)

26. Añadir posponer/snooze en lote con selector de fecha a la bandeja de atención.
27. Añadir aprobar/rechazar con nota en las tarjetas de revisión de artifacts del móvil.
28. Añadir búsqueda y salto a turno en el outline de TUI y móvil.
29. Añadir variables/expansión y vista previa a las respuestas guardadas.
30. Test de sincronización multi-computadora de vistas guardadas (IDs y borrado).

## G. Rutinas (31-35)

31. Añadir diff "qué cambia" y deshacer al aplicar el planificador.
32. Permitir reordenar pasos de pipeline en escritorio y TUI.
33. Añadir diff de respuesta en replay de webhook y test de redacción.
34. Añadir categorías/búsqueda de plantillas y enlace al marketplace.
35. Añadir exportación CSV/JSON del comparador y confirmación al restaurar salida.

## H. Archivos y workspace (36-40)

36. Añadir vista previa de imagen en TUI y paginación del historial de archivos.
37. Añadir reanudación/reintento de subida y barra de progreso en los cuatro clientes.
38. Añadir política de retención de snapshots y acción de limpieza.
39. Añadir creación de PR desde el panel Git de escritorio/TUI reutilizando conectores.
40. Añadir reconexión de pestañas de terminal y tests de copiar/buscar.

## I. Servicios (41-45)

41. Añadir bootstrap/descarga de ComfyUI con checksum y asistente de primera ejecución.
42. Añadir reintento/backoff y "probar todo" a la salud de conectores.
43. Añadir recordatorios y metadatos de caducidad a la bóveda de credenciales.
44. Añadir diff lado a lado y badge de riesgo de permisos a la cola de plugins.
45. Añadir enlaces de issues upstream y refresco a los adaptadores ACP.

## J. Diseño (46-50)

46. Añadir historial de versiones y restauración de brand kits.
47. Añadir vista previa del diff de tokens antes de aplicar un brand kit a bots.
48. Añadir anotaciones inline en la sala de revisión de diseño en móvil.
49. Añadir vista previa y conteo de reglas antes de guardar una colección inteligente.
50. Añadir búsqueda de archivos y breadcrumbs al navegador del estudio.

## K. Multi-dispositivo y push (51-55)

51. Añadir overrides de reglas de notificación por dispositivo y su sincronización.
52. Añadir selector de zona horaria para horas tranquilas en los cuatro clientes.
53. Añadir vista previa del resumen diario (qué se enviará) y su test.
54. Añadir test de progreso por paso de Live Activity y acción de pausar/cancelar.
55. Añadir UI de conflicto de cola offline para rutinas y borradores en TUI.

## L. Documentación, tests y release (56-60)

56. Actualizar `next-50-proposals.md` con estado shipped/partial y enlazar este backlog.
57. Añadir `docs/reference/api-coverage.md` con cada método del host, clientes y tests.
58. Añadir checklist de release y auditoría `minApp`/`minHost`; documentar `xcodegen generate`.
59. Añadir un registro de correcciones de `verification-findings.md` con commits.
60. Revisar `WhatsNew` 2.56.0 y dejar documentado el rebuild del bundle de demo.

## Reparto

Cada frente se trabaja en su worktree, en OpenCode `openkodo/deepseek-v4.1-flash-1017` `high`.
Los paneles de auditoría usan Claude Code Sonnet 5.5 medium. Nada se compila.
