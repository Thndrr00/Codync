# Las próximas 50 propuestas de Codync

Estado: **implementadas en código, sin compilar**, 2026-12-01. Esta lista es el backlog cerrado: el
trabajo se hizo en `feat/opendesign-integration` y su estado real vive en
[estado de las 50 propuestas](proposals-50-status.md); las mejoras siguientes están en
[las próximas 60 mejoras](next-59-improvements.md).

Parte de implementación: [estado de las 50 propuestas](proposals-50-status.md).

## Cómo leerlas

Cada propuesta es una unidad de producto, no una pantalla suelta:

- el host es la fuente de verdad; los clientes solo renderizan estado y envían intenciones;
- todas las propuestas indican qué clientes cambian y cuáles quedan fuera, con su razón;
- se reutiliza lo que ya existe (APIs, modelos, componentes y tests) antes de crear nada nuevo;
- toda propuesta incluye tests de host, cliente y una comprobación e2e por plataforma;
- nada cambia `minApp`/`minHost` salvo que elimine o renombre algo ya publicado.

Prioridad: **P1** acerca el producto a lo que un usuario necesita ya; **P2** completa una superficie
existente; **P3** es una apuesta de producto. Tamaño: **S** días, **M** una o dos semanas, **L** un
trimestre o más.

## A. Atención y conversación

1. **Bandeja de atención unificada** — una sola vista con aprobaciones pendientes, preguntas,
   fallos, rutinas que necesitan decisión y artifacts en revisión, de todos los bots y computadoras.
   Filtros por tipo/bot/edad, acciones en lote (aprobar, rechazar, abrir, posponer) y un badge
   coherente en el roster. **Clientes:** los cuatro. **Reutiliza:** `chat/open_items`,
   `chat/takeover`, `reviewItems`, el flujo de notificaciones y las tarjetas de decisión.
   **Tamaño:** L · **P1**.

2. **Hilos y forks de conversación** — abrir una rama de una conversación sin perder el hilo
   principal, trabajar en paralelo y volver con un resumen o un artifact. Incluye nombres, color,
   estado y “traer cambios al hilo principal”. **Clientes:** los cuatro; el móvil puede mostrar la
   lista y el desktop el editor completo. **Reutiliza:** el plan archivado
   [threads-for-teams](../plans/threads-for-teams.md), el fork de sesión y el resumen de turnos.
   **Tamaño:** L · **P2**.

3. **Respuestas guardadas y snippets** — guardar un texto, un prompt o un bloque de código y
   insertarlo desde el compositor con `/`, por bot o global. **Clientes:** los cuatro.
   **Reutiliza:** el compositor, los comandos `/`, las plantillas de bot y la búsqueda.
   **Tamaño:** M · **P1**.

4. **Mapa de la conversación** — un outline lateral con turnos del usuario, herramientas, artifacts,
   aprobaciones y errores; permite saltar, plegar y ver dónde se gastó el tiempo o el presupuesto.
   **Clientes:** desktop y TUI completos; iPhone/Android con una versión compacta.
   **Reutiliza:** el trace, `usage` y los eventos ya emitidos por el turno. **Tamaño:** M · **P2**.

5. **Filtros y vistas guardadas del roster** — vistas por no leídos, atención, trabajando, modelo,
   sección o computadora, guardadas por dispositivo y con un badge. **Clientes:** los cuatro.
   **Reutiliza:** los filtros y secciones existentes y el orden del roster. **Tamaño:** M · **P2**.

## B. Equipos y control

6. **Roles y permisos por bot/equipo** — propietario, editor, operador y lector; permisos separados
   para conversar, aprobar, cambiar reglas, instalar extensiones y ver artifacts. Con auditoría y
   una pantalla de “quién puede qué”. **Clientes:** los cuatro. **Reutiliza:** el ACL de
   codync-network, `permit`, las reglas de aprobación y el audit log. **Tamaño:** L · **P1**.

7. **Tablero de tareas del equipo** — convertir un mensaje o una petición en una tarea con
   responsable, estado, bloqueo y enlaces a la conversación/rutina. El bot puede mover la tarjeta y
   dejar evidencia. **Clientes:** los cuatro. **Reutiliza:** grupos, `message_bot`, rutinas y las
   tarjetas de conversación. **Tamaño:** L · **P2**.

8. **Handoff y balanceo de carga entre bots/computadoras** — enviar una tarea con un paquete de
   contexto, elegir destino por salud/carga/modelo, seguir el progreso y devolver el resultado al
   origen. **Clientes:** los cuatro. **Reutiliza:** `message_bot`, la red de computadoras y el
   seguimiento de sesiones. **Tamaño:** L · **P2**.

9. **Sala de control del lead bot** — grafo vivo del equipo, trabajo actual, presupuestos, bloqueos y
   botones de intervención (pausar, reasignar, pedir resumen). **Clientes:** desktop completo;
   iPhone/Android/TUI con resumen y acciones seguras. **Reutiliza:** `manageTeam`, el grafo de
   colaboración y la telemetría de uso. **Tamaño:** L · **P3**.

10. **Cerrar la paridad Android pendiente** — editor de fallbacks de agente, hoja de perfil del bot
    nuevo, idiomas de interfaz y renovación de acceso, con las mismas pantallas que iOS.
    **Clientes:** Android; iPhone/TUI ya tienen la referencia. **Reutiliza:** las vistas iOS y los
    modelos ya compartidos. **Tamaño:** M · **P1**.

## C. Rutinas y automatización

11. **Planificador de carga de rutinas** — detectar ejecuciones solapadas, bots/modelos saturados y
    ventanas de uso, y proponer reprogramar o mover la rutina a otro bot; aplica el cambio en lote.
    **Clientes:** los cuatro. **Reutiliza:** `routineCalendar` (ya en los cuatro), `usage`, el
    editor de horarios y la salud del computador. **Tamaño:** L · **P1**.

12. **Pipelines entre rutinas** — una rutina produce un artifact o un resultado y dispara la
    siguiente; condiciones, reintentos, saltos y cancelación en cascada. **Clientes:** los cuatro.
    **Reutiliza:** Routine Flow, `runRoutine`, artifacts y notificaciones. **Tamaño:** L · **P2**.

13. **Inspector y replay de webhooks** — llamadas recientes con cabeceras, cuerpo, respuesta y
    duración; reintentar con el mismo idempotency key o uno nuevo. **Clientes:** los cuatro.
    **Reutiliza:** webhooks de rutinas, audit y el editor de flujos. **Tamaño:** M · **P2**.

14. **Plantillas de rutinas** — recetas con parámetros (hora, bot, carpeta, modelo), previsualización
    de la próxima ejecución e instalación en un bot. **Clientes:** los cuatro.
    **Reutiliza:** el marketplace, `routineFlows` y el editor de formularios. **Tamaño:** M · **P2**.

15. **Comparador de ejecuciones** — dos ejecuciones lado a lado: salida, artifacts, duración, tokens
    y coste; resalta lo que cambió y permite restaurar una salida. **Clientes:** los cuatro.
    **Reutiliza:** historial de rutinas, `usage`, versiones de artifact y el diff del desktop.
    **Tamaño:** M · **P2**.

## D. Memoria y conocimiento

16. **Grafo y editor de memoria** — visualizar `MEMORY.md` y notas como nodos enlazados, editar,
    fusionar y olvidar con confirmación. **Clientes:** los cuatro. **Reutiliza:** memory, beliefs,
    `codync-mem` y el editor de documentos. **Tamaño:** L · **P2**.

17. **Procedencia de creencias** — cada creencia muestra de qué mensaje/fecha salió, su confianza y
    qué la contradice; corregir o borrar deja rastro. **Clientes:** los cuatro.
    **Reutiliza:** `memory-beliefs`, el transcript y el audit. **Tamaño:** M · **P1**.

18. **Banco de pruebas de memoria** — un conjunto fijo de conversaciones y preguntas, con recall,
    precisión, tokens y latencia por bot; tabla histórica y comparación de estrategias.
    **Clientes:** desktop/TUI completos; iPhone/Android resumen. **Reutiliza:** el roadmap de
    `codync-mem` y `usage`. **Tamaño:** L · **P2**.

19. **Visualizador del contexto** — qué entra en el próximo turno, cuánto pesa cada bloque, qué se
    recortó y por qué; permite fijar/omitir una fuente. **Clientes:** desktop/TUI completos;
    iPhone/Android resumen. **Reutiliza:** `chat/context`, memory y trace. **Tamaño:** M · **P2**.

20. **Knowledge packs por proyecto** — adjuntar una carpeta o documentos como conocimiento de solo
    lectura, con citas y una política de actualización. **Clientes:** los cuatro.
    **Reutiliza:** design references, file attachments, `codync-mem` y la búsqueda. **Tamaño:** L ·
    **P2**.

## E. Diseño y contenido

21. **Sala de revisión de diseño** — comparar versiones de un artifact, anotar sobre la página,
    comentar, aprobar o pedir cambios, y cerrar el ciclo con una nueva revisión. **Clientes:** los
    cuatro. **Reutiliza:** `ArtifactVersions`, `ArtifactComments`, `reviewItems` y las anotaciones
    existentes. **Tamaño:** L · **P1**.

22. **Estados de aprobación de artifacts** — borrador, en revisión, aprobado y cambios pedidos;
    exportar o publicar un enlace queda bloqueado hasta la aprobación. **Clientes:** los cuatro.
    **Reutiliza:** `publishArtifactLink`, colecciones, versiones y audit. **Tamaño:** M · **P1**.

23. **Colecciones inteligentes** — reglas por bot, etiqueta, fecha, estado de aprobación y tipo;
    guardar filtros como colección viva. **Clientes:** los cuatro. **Reutiliza:** colecciones,
    búsqueda y el modelo de artifacts. **Tamaño:** M · **P2**.

24. **Navegador del estudio en móvil y TUI** — proyectos, archivos, versiones y comentarios del
    estudio en solo lectura, ampliando `studioOverview` con métodos seguros que no exponen rutas.
    **Clientes:** iPhone, Android y TUI; el desktop conserva las acciones. **Reutiliza:** la vista
    read-only del estudio, `designProjectFiles`, `designFileVersions` y comentarios. **Tamaño:** L ·
    **P2**.

25. **Brand kit workspace** — logos, fuentes, colores y reglas en un solo lugar; genera
    `tokens.css`/`DESIGN.md` y se aplica a bots. **Clientes:** los cuatro. **Reutiliza:**
    `extractBrandAssets`, `exportBrandKit`, design systems y el editor de tokens. **Tamaño:** L ·
    **P2**.

## F. Archivos y operaciones

26. **Administrador de archivos del workspace** — navegar, previsualizar, subir, descargar,
    renombrar y borrar con aprobación; historial de cambios por archivo. **Clientes:** los cuatro.
    **Reutiliza:** file attachments, workspace de bots y el visor de artifacts. **Tamaño:** L ·
    **P1**.

27. **Snapshots y restauración del workspace** — snapshot antes de una ejecución peligrosa, diff y
    restauración selectiva. **Clientes:** los cuatro. **Reutiliza:** backup de OpenDesign, git y
    el file manager. **Tamaño:** L · **P2**.

28. **Panel Git** — estado, diff, commit, ramas y PR desde el workspace del bot, con la aprobación
    ya existente para comandos. **Clientes:** los cuatro. **Reutiliza:** terminal sessions, el diff
    del desktop y los conectores GitHub. **Tamaño:** L · **P2**.

29. **Pestañas e historial de terminal** — varias PTY por bot, búsqueda, copiar, matar y reconectar;
    en el móvil solo lectura y aprobación. **Clientes:** desktop/TUI completos; iPhone/Android
    lectura. **Reutiliza:** terminal sessions y el panel de computadora. **Tiempo:** L · **P2**.

30. **Salud y limpieza del computador** — CPU/RAM/disco por servicio, archivos grandes, puertos en
    uso y limpieza segura con confirmación. **Clientes:** los cuatro; acciones peligrosas solo en el
    computador. **Reutiliza:** computer health, `space`, logs y el panel de computadora. **Tamaño:**
    M · **P1**.

## G. Servicios y extensiones

31. **ComfyUI como servicio gestionado** — instalación, arranque/parada, puerto, modelos, cola y
    actualización con backup, igual que n8n y OpenDesign; el móvil muestra estado y la cola.
    **Clientes:** desktop completo; iPhone/Android/TUI estado. **Reutiliza:** el patrón de n8n/OpenDesign,
    el gestor de servicios y los backups. **Tamaño:** L · **P2**.

32. **Centro de salud de MCP y conectores** — herramientas, último error, autenticación, probar,
    desactivar y reinstalar. **Clientes:** los cuatro. **Reutiliza:** `McpTools`, plugin manager y
    credential requests. **Tamaño:** M · **P1**.

33. **Bóveda de credenciales** — listar referencias (nunca valores), rotar, probar y auditar; enlace
    al servicio que la usa. **Clientes:** los cuatro. **Reutiliza:** vault, `connector-credentials`
    y el audit log. **Tamaño:** M · **P1**.

34. **Cola de revisión de plugins** — permisos, archivos que toca, diff de actualización y
    aprobar/revocar; el bot no puede saltarse la cola. **Clientes:** los cuatro.
    **Reutiliza:** `plugins`, `approvePlugin` y el file manager. **Tamaño:** M · **P2**.

35. **Panel de adaptadores ACP** — versión, salud, workarounds aplicados y issues upstream por
    adaptador; historial de fallos por agente. **Clientes:** desktop/TUI completos; móvil resumen.
    **Reutiliza:** la tabla de workarounds y `refreshBackends`. **Tamaño:** M · **P2**.

## H. Seguridad, privacidad y recuperación

36. **Centro de seguridad** — dispositivos/sesiones, claves, scopes, último acceso, revocar y
    actividad sospechosa. **Clientes:** los cuatro. **Reutiliza:** pairing, cloud devices, keychain
    y audit. **Tamaño:** M · **P1**.

37. **Backup cifrado en la nube** — programar, restaurar con asistente y recuperar la clave; el
    contenido sale cifrado y el host conserva la llave. **Clientes:** los cuatro.
    **Reutiliza:** Codync cloud, backup de OpenDesign y el modelo de vault. **Tamaño:** L · **P2**.

38. **Export/import completo de cuenta** — bots, ajustes, rutinas, memoria y metadatos de artifacts
    en un archivo portable, con previsualización y resolución de conflictos. **Clientes:** los
    cuatro. **Reutiliza:** import/export de bots y la API del host. **Tamaño:** L · **P2**.

39. **Mapa de datos y privacidad** — dónde vive cada dato, cuánto se conserva y qué sale del
    computador; enlaces a las políticas y a borrar/exportar. **Clientes:** los cuatro.
    **Reutiliza:** analytics, cloud, vault y audit. **Tamaño:** M · **P2**.

40. **Require sign-in, fases finales** — completar el plan de inicio de sesión obligatorio,
    migración de pairings y el gate en todos los clientes. **Clientes:** los cuatro.
    **Reutiliza:** [require-sign-in](../plans/require-sign-in.md), accounts y pairing. **Tamaño:**
    L · **P1**.

## I. Multi-dispositivo y plataforma

41. **Cola offline y reconciliación** — escribir mensajes, aprobar o crear una rutina sin conexión y
    resolver conflictos al reconectar. **Clientes:** los cuatro. **Reutiliza:** drafts, cola de
    eventos y el protocolo de reconexión. **Tamaño:** L · **P1**.

42. **Borradores y lectura sincronizados** — el mismo borrador, scroll y último mensaje leído en
    todos los dispositivos. **Clientes:** los cuatro. **Reutiliza:** drafts, read receipts y
    `BotStore`. **Tamaño:** M · **P1**.

43. **Command palette y búsqueda global** — buscar bots, mensajes, artifacts, archivos, rutinas y
    ajustes, y ejecutar acciones desde el resultado. **Clientes:** los cuatro.
    **Reutiliza:** `SearchPalette`, search history y la búsqueda de Library. **Tamaño:** M · **P1**.

44. **Reglas de notificación y horas tranquilas** — por bot, tipo de evento, canal y horario; resumen
    diario en vez de avisos sueltos. **Clientes:** los cuatro. **Reutiliza:** notificaciones,
    settings y push registrar. **Tamaño:** M · **P2**.

45. **Acciones push, Live Activities y widgets** — aprobar/rechazar/responder desde la notificación,
    progreso de rutinas/exportaciones en vivo y widgets de aprobaciones, rutinas y uso.
    **Clientes:** iPhone/Android; desktop usa notificaciones del sistema. **Reutiliza:** push,
    Live Activities, widgets y las tarjetas de decisión. **Tamaño:** L · **P2**.

## J. Producto, calidad y crecimiento

46. **Suscripción cloud gestionada** — provisionar un computador alojado, facturación, límites y
    migración desde local; la app sigue funcionando sin suscripción. **Clientes:** los cuatro más
    cloud. **Reutiliza:** el roadmap de cloud, accounts, relay y pairing. **Tamaño:** L · **P3**.

47. **Transcripciones de llamadas y notas** — transcripción por hablante, resumen, acciones y
    memoria, con la línea en el chat y búsqueda. **Clientes:** los cuatro.
    **Reutiliza:** [voice-call-transcripts](../plans/voice-call-transcripts.md), memory y chat.
    **Tamaño:** L · **P2**.

48. **Reporte de problemas y triage de crashes** — reporte con consentimiento, captura de pantalla,
    correlación con el turno y estado en la app; nunca mensajes o archivos sin permiso.
    **Clientes:** los cuatro. **Reutiliza:** error tracking, analytics y diagnostics.
    **Tamaño:** M · **P1**.

49. **Accesibilidad y localización** — VoiceOver/TalkBack, Dynamic Type, teclado, RTL y más idiomas,
    con auditoría por pantalla y pruebas automatizadas. **Clientes:** los cuatro.
    **Reutiliza:** Localization, componentes de diseño y las guías de accesibilidad. **Tamaño:** L ·
    **P1**.

50. **SDK/API y webhooks de eventos** — cliente tipado, suscripciones a eventos, OpenAPI completo y
    SDK para plugins/automatizaciones externas. **Clientes:** desarrolladores; todos los clientes
    consumen la misma API. **Reutiliza:** el servidor HTTP/SSE, OpenAPI y los eventos actuales.
    **Tamaño:** L · **P3**.

## Orden recomendado

1. Bandeja de atención, fijados, paridad Android, calendario de rutinas, salud/limpieza del
   computador y command palette.
2. Roles, aprobación de artifacts, sala de revisión, centro de seguridad y cola offline.
3. Hilos, pipelines, memoria gráfica, brand kit, file manager y backup cifrado.
4. El resto por valor de producto y dependencias.

## Lo que ya existe y no se propone repetir

- Artifacts con versiones, comentarios, colecciones, enlaces públicos, auditoría, PDF/PPTX/PNG.
- OpenDesign: proyecto, archivos, versiones, comentarios, exportación, backups, catálogo, render,
  overview read-only en iPhone/Android/TUI.
- Diseño: design systems, grupos, proyectos compartidos (lectura en móvil/TUI), brand assets.
- Rutinas, flujos, webhooks, recibos, Usage, memoria/beliefs, voz, pantalla remota, red de
  computadoras, cloud assistants, widgets, Live Activities, demo mode y analytics.
- Calendario de rutinas de los próximos siete días en desktop, iPhone, Android y terminal.
- Servicios (n8n y OpenDesign) en estado read-only desde iPhone, Android y terminal; el escritorio
  conserva el arranque, los puertos y la actualización.

## Regla de aceptación para las 50

Una propuesta se considera completa solo si: el host expone la operación y sus errores en una
frase; los cuatro clientes tienen el estado de carga/vacío/error; la operación es aditiva o eleva
`minApp`/`minHost` con su plan; hay tests de host, modelos de cliente y una comprobación e2e en
macOS, Linux y Windows, más iPhone/Android cuando cambie su UI; y la documentación de usuario y la
API se actualizan en el mismo cambio.
