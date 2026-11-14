# OpenDesign → Codync: 67 mejoras y plan de integración

**Repositorio de origen:** [`nexu-io/open-design`](https://github.com/nexu-io/open-design) (OpenDesign 0.13.0, Apache-2.0)
**Destino en Codync:** `host/` (Rust), `apps/desktop/`, `apps/ios/`, `apps/android/`, `host/src/tui/`, `cloud/`
**Fecha:** 2026-11-13 · **Estado:** catálogo y plan, sin implementación
**Base de Codync:** 2.39.0

Este documento no es una dependencia ni un compromiso: es un catálogo para elegir. Cada idea lleva un ID (`A1`…`H8`) para que la confirmación sea una lista de IDs.

---

## Cómo leer el catálogo

| Columna | Significado |
| --- | --- |
| **Esf.** | `S` ≤ 1 día · `M` 2–4 días · `L` 1–2 semanas · `XL` > 2 semanas (un dev, con agentes) |
| **Clientes** | `H` host (sin UI) · `D` escritorio · `M` iPhone + Android · `T` terminal · `Todos` |
| **Estado** | `Nuevo` · `Parcial` (Codync ya tiene una pieza y se extiende) · `Base` (necesita un primitivo nuevo antes) |

Dos reglas de la casa que condicionan todo lo demás:

1. **El host manda.** Nada de lógica en un cliente; un método nuevo en el host y cuatro vistas.
2. **Paridad de clientes.** Todo lo que se ve en iPhone se ve en Android, escritorio y TUI. Los motores empaquetados son la excepción ya aceptada (n8n, ComfyUI y Penpot son solo escritorio), y el estudio de OpenDesign cae en esa misma excepción.

---

## Resumen ejecutivo

OpenDesign no es un editor de lienzo: es un **espacio de trabajo de diseño para agentes**. Cuatro planos portables (design systems, plantillas de render, skills funcionales y plugins) más un daemon local que lanza CLIs y renderiza artefactos. Su valor para Codync no está en su chat ni en sus 26 CLIs —Codync ya tiene ACP, bots, grupos y artefactos— sino en **el contenido y el contrato**: `DESIGN.md`, plantillas de deck, skills de diseño, lint de artefactos, export y generación de medios.

Por eso la recomendación no es "integrar OpenDesign entero", sino **traer sus cuatro planos al host y usar su daemon como estudio opcional**:

| Nivel | Qué es | Coste | Clientes | Depende de OpenDesign | Riesgo |
| --- | --- | --- | --- | --- | --- |
| **L0** | Su servidor MCP instalado como conector | 1–2 d | Todos | Sí (instalación aparte) | Bajo |
| **L1** | Catálogo nativo: design systems, plantillas y skills en el host | 2–3 sem | Todos | No | Bajo |
| **L2** | Artefactos enriquecidos: decks, export, medios, versiones | 3–4 sem | Todos | No | Medio |
| **L3** | Estudio empaquetado: su daemon + web dentro de la app | 4–6 sem | Escritorio | Sí (vendorizado y fijado) | Alto |
| **L4** | Colaboración: proyectos compartidos, comentarios, links públicos | 6–8 sem | Todos | No | Alto |

**Recomendación:** L0 esta semana, L1 + L2 como producto, L3 solo si se quiere el estudio completo, L4 al final. La Ola 1 (abajo) da el 80 % del valor visible en dos semanas y sin empaquetar nada.

**Por qué no solo L3:** mete un segundo runtime de agentes (credenciales y procesos duplicados), no llega a iPhone ni Android, y su UI no sigue las convenciones de Codync.
**Por qué no solo L1:** sin estudio, la edición libre (arrastrar, comentar, mover capas) sigue siendo trabajo de Penpot. Los dos planes no compiten: Penpot es el lienzo, OpenDesign es el brief → marca → artefacto.

---

## Parte I · Los cuatro planos que merece la pena copiar

| Plano de OpenDesign | Qué aporta | Dónde vive allí | Qué haría en Codync |
| --- | --- | --- | --- |
| **Design system** | El contrato de marca: `DESIGN.md`, `tokens.css`, componentes, procedencia | `design-systems/` | Marca por bot/workspace, inyectada como una línea en el perfil |
| **Plantilla de render** | El plano de la pieza: prototipo, deck, imagen, vídeo, audio, utilidad | `design-templates/` | Catálogo en Extensiones y plantillas de artefacto |
| **Skill funcional** | Comportamiento reutilizable del agente | `skills/` (mismo `SKILL.md` que Codync) | Directo al catálogo de Skills |
| **Plugin** | La unidad instalable de los tres anteriores + inputs | `plugins/_official/`, `open-design.json` | Formato de plugin de Codync y receta de bot/equipo |

Su daemon aporta además: **lint de artefactos + autocrítica de 5 dimensiones**, **export** (HTML/PDF/PPTX/ZIP/MD/MP4), **proxy BYOK con guardia SSRF**, **MCP de solo lectura** y **caché de composición** para vídeo.

---

## Parte II · Catálogo

### Bloque A · Base, catálogo y contrato de marca (A1–A10)

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **A1** | Conector `open-design` instalable desde Extensiones | Servidor MCP stdio de `od`; `od project list`, `files list/read`, `plugin list` | Catálogo de Apps (`host/src/market/`), conector custom que lanza el servidor MCP de `od`, solo lectura por defecto | S | Nuevo |
| **A2** | Proyectos OpenDesign como fuentes de contexto | `GET /api/projects`, `/api/projects/:id/files/...` | Método `designProjects` + panel "Diseño" en el editor de bot; el bot recibe el proyecto como carpeta de referencia | M | Base |
| **A3** | Leer archivos del proyecto sin exportar ZIP | `od files list` / `od files read` (MCP de solo lectura) | Herramienta `read_design_file` (paths normalizados, sin traversal, ≤ 256 KB) | S | Nuevo |
| **A4** | Servicio `design` propiedad del host | Daemon (`apps/daemon/src/`): estado, proyectos, catálogos, SSE | `host/src/design/`: estado, catálogo, resolución de marca, export, eventos | M | Base |
| **A5** | Catálogo propio de design systems | `design-systems/<marca>/DESIGN.md`, `manifest.json`, `tokens.css` | 6–10 sistemas propios empaquetados + "Importar carpeta"; tabla `design_system`; selector por bot | M | Nuevo |
| **A6** | Importar marca desde URL o captura | Flujo "drop a screenshot / URL → codifica `DESIGN.md`" | Herramienta `extract_brand` (captura del usuario o fetch con la política de egreso) → propone tokens y el usuario confirma | M | Nuevo |
| **A7** | Selector de 5 direcciones visuales | Picker de 5 direcciones | Cuando el bot no tiene marca: 5 tarjetas con miniatura en el chat; la elegida queda fija | S | Nuevo |
| **A8** | `DESIGN.md` por bot, workspace y grupo | "El render lee el `DESIGN.md` activo" | `bot.designSystem` y `workspace.designSystem`; una línea compacta en el perfil (como las skills); el grupo hereda la del workspace | M | Parcial |
| **A9** | Formulario de preguntas estructuradas | Question form del chat | Tarjeta de preguntas con opciones sobre el sistema de aprobaciones; responde al turno en curso | M | Parcial |
| **A10** | Biblioteca de referencias visuales por bot | Capturas, fuentes y paletas que se acumulan como defaults | Adjuntos marcados "referencia" en la Library; el bot los recibe como contexto de diseño, no como archivos sueltos | M | Parcial |

Notas:

- **A1 es el arranque barato.** No requiere código de clientes: el bot gana "leer un proyecto de OpenDesign". Si el usuario no tiene OpenDesign, no pasa nada.
- **A8 es el multiplicador.** Con la marca en el perfil, todas las plantillas y skills de los bloques B y C empiezan a producir piezas coherentes sin tocar los clientes.
- **A9 no es diseño:** es la pieza que hace que un agente no invente cuando hay una decisión de producto. OpenDesign la usa para las 5 direcciones; Codync la puede usar para cualquier turno.

### Bloque B · Artefactos y visor (B1–B12)

Codync ya tiene artefactos HTML, tarjeta, visor, Library, renombrar y "mensaje sobre el artefacto". Todo este bloque **extiende** eso; ninguno lo reemplaza.

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **B1** | Artefactos tipo deck (slides) | Modo `deck`, 15 plantillas, navegación horizontal | `publish_artifact {kind:"deck"}` con manifiesto de slides y validación; la tarjeta muestra la primera | L | Nuevo |
| **B2** | Modo deck en el visor | Miniaturas, notas del orador, swipe | `←/→` y miniaturas en escritorio, swipe en móvil, `n/p` en TUI | M | Nuevo |
| **B3** | Export PDF | Export PDF "deck-aware" por impresión del navegador | `artifactExport {format:"pdf"}` → adjunto al chat; escritorio por `printToPDF`, host con Chromium headless después | M | Parcial (escritorio) |
| **B4** | Export PPTX | Skill que conduce la exportación | Skill `pptx` + adjunto; el bot lo produce y lo publica | M | Nuevo |
| **B5** | Export PNG / captura | Screenshot del artefacto | `artifactExport {format:"png"}` a 1x/2x; sirve para chats y redes | S | Parcial (escritorio) |
| **B6** | Artefactos live con panel de tweaks | Manifiesto de tweaks y re-render sin recargar | Contrato `window.codyncTweaks` dentro del artefacto; el visor pinta sliders/selects y re-renderiza | M | Nuevo |
| **B7** | Marcos de dispositivo | iPhone 15 Pro, Pixel, escritorio | "Ver en" en el visor y miniatura acorde en la tarjeta | S | Nuevo |
| **B8** | Lint y autocrítica antes de publicar | `/api/artifacts/lint` + gate de 5 dimensiones | Validación en `publish_artifact`: HTML, tamaño, enlaces, contraste, foco y `prefers-reduced-motion`; informe que el bot corrige | M | Nuevo |
| **B9** | Edición quirúrgica por comentario | Comment-mode edits (parcial en OpenDesign) | Anotación anclada por selector; el bot recibe "cambia este nodo", no todo el HTML | L | Nuevo |
| **B10** | Fijar, borrar y colecciones | Hueco propio (en Codync figura como "not yet") | `pinArtifact`, `deleteArtifact` con papelera de 30 días, colecciones por bot | S | Nuevo |
| **B11** | Artefactos en chats de grupo | Tarjetas por proyecto | Tarjeta en el grupo con autor, Library del grupo y respuesta al card | M | Nuevo |
| **B12** | Historial de versiones con diff visual | Cada publish reemplaza el archivo; OpenDesign versiona proyectos | Tabla `artifact_version` (N revisiones), "ver esta" y diff lado a lado | M | Nuevo |

Notas:

- **B3 es el más pedido y el más barato de los exports**: Electron ya sabe imprimir. La versión host-side (para móvil y computadoras remotas) llega después y es la que cuesta.
- **B8 es lo que evita el "artefacto bonito pero roto"**: contraste, foco, enlaces muertos y tamaño. Es también donde encaja la skill de accesibilidad que ya existe en el repo.
- **B9 y B12 comparten el mismo modelo**: una revisión es un árbol de nodos con anclas. Si se hace uno, el otro sale casi gratis.

### Bloque C · Plantillas, skills y plugins (C1–C9)

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **C1** | Catálogo de plantillas de render | `design-templates/`, `GET /api/design-templates` (prototype/deck/image/video/audio/utility) | Pestaña "Diseño" en Extensiones; instalar una la deja disponible para el bot | M | Parcial |
| **C2** | 15 plantillas de deck × 36 temas | `html-ppt-*`, `guizang-ppt` | Adaptadas a artefactos deck; los temas como variantes | L | Nuevo |
| **C3** | Plantillas por escenario | `scenario`: design, marketing, operation, engineering, product, finance, hr, sale, personal | Filtros al pedir ("hazme el runbook", "el pitch", "el carrusel", "el onboarding") | S | Nuevo |
| **C4** | Skills de diseño empaquetadas | `skills/` (100+), `critique`, `tweaks`, handoff | 8–12 skills auditadas al catálogo; el formato `SKILL.md` ya es el mismo | S | Parcial |
| **C5** | Plugin compatible con `open-design.json` | `specVersion`, `od.kind`, `od.mode`, `od.capabilities`, `od.inputs` | Aceptar el manifiesto como formato de plugin de Codync (mapeado a skill, plantilla o receta) | M | Nuevo |
| **C6** | Instalar plugin desde carpeta, URL o registro | `od plugin install ./local`, `https://…`, registro | `pluginInstall {source}` con validación, cuarentena y vista previa | M | Nuevo |
| **C7** | Scaffold y validación de plugins | `od plugin scaffold`, `od plugin validate`, `plugins/spec/SPEC.md` | `pluginScaffold`, `pluginValidate`; el bot puede escribir y validar antes de instalar | M | Nuevo |
| **C8** | Registro comunitario propio | `plugins/community/`, `plugins/registry/`, skills.sh, ClawHub | Registro firmado de plugins y skills de Codync, con versiones y revocación (host o cloud) | L | Nuevo |
| **C9** | Plugin como receta de bot o equipo | `scenarios/` (`od-default`, `od-figma-migration`…) | Un plugin instala instrucciones + skills + rutinas + marca en un bot o equipo (ya existen `installAgent` / `installTeam`) | M | Parcial |

Notas:

- **C1 + C4 son la Ola 1.** Instalar plantillas y skills no necesita el daemon de OpenDesign ni un motor: es catálogo y perfiles, exactamente lo que el host ya sabe hacer.
- **C5–C8 no son "adoptar OpenDesign"**: es adoptar un manifiesto que ya existe y que conviene para el registro propio. Si el registro propio no se quiere, C5 y C7 igual sirven para plugins locales.
- **C9 es la jugada específica de Codync.** OpenDesign vende plugins; Codync vende bots y equipos. Un `scenario` convertido en equipo instalable es más valioso que un plugin suelto.

### Bloque D · Medios: imagen, vídeo y audio (D1–D7)

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **D1** | Herramienta de generación de imagen | `gpt-image-2`, ImageRouter, API propia | Servidor MCP `image` del host (`generate_image`) → archivo en el workspace + adjunto; proveedor por bot | M | Nuevo |
| **D2** | 93 prompts de imagen con preview | `prompt-templates/` (modelo, aspecto, atribución) | Galería que inserta el brief en el compositor | S | Nuevo |
| **D3** | Router de modelos de imagen (BYOK) | ImageRouter + presets OpenAI/Azure/Gemini/Ollama | Extender la configuración de proveedores con modelos de imagen y prueba de conexión | M | Parcial |
| **D4** | HyperFrames empaquetado | HTML + GSAP → MP4 con Chrome headless + FFmpeg, caché de composición | Motor en `host/src/tools/` (o herramienta del host) + FFmpeg; escritorio en la primera entrega | XL | Nuevo |
| **D5** | Plantillas de vídeo con preview | 11 HyperFrames + 39 Seedance | La misma galería que D2, categoría vídeo | S | Nuevo |
| **D6** | MP4 en el chat | "MP4-as-chip" | Adjunto reproducible con póster en escritorio y móvil; TUI abre con el reproductor del sistema | M | Nuevo |
| **D7** | Audio y TTS | Suno v5 / Lyria 2, proxy `senseaudio` | Pista de audio para vídeo y voz; enlaza con `voice-call` | M | Parcial |

Notas:

- **D1+D2 dan imagen sin abrir ComfyUI.** Es el caso de uso diario (una portada, un icono, una ilustración de deck) y no necesita GPU.
- **D4 es el único de este bloque que pide un binario grande.** Si ya se empaqueta Chromium para Penpot o ComfyUI, el coste marginal baja; si no, conviene dejarlo para la Ola 3.
- **D7 no duplica voz:** Codync ya tiene llamadas; lo que falta es audio *generado* para vídeo y para respuestas.

### Bloque E · Colaboración, revisión y publicación (E1–E7)

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **E1** | Proyectos de diseño compartidos | Workspace colaborativo: compartir, comentar, iterar | Proyecto = carpeta del workspace + artefactos + marca; se comparte con el equipo de la cuenta | L | Nuevo |
| **E2** | Comentarios anclados al artefacto | Comment mode | Hilos sobre un nodo o coordenada; el bot los lee y responde | L | Nuevo |
| **E3** | Aprobación antes de publicar | Ciclo iterar/confirmar | Estado `draft` → `in_review` → `approved`; el link público solo sale de `approved` | M | Nuevo |
| **E4** | Enlaces públicos firmados | "Anyone with the link" (Grok), ausente en Codync | URL con token HMAC, caducidad y revocación, servida por el relay o el cloud | M | Nuevo |
| **E5** | Feedback → turno del bot con contexto | Feedback del equipo al agente | Extender la respuesta al artefacto con anotaciones y captura del área; `replyTo` ya existe | S | Parcial |
| **E6** | Aprobación slide por slide | Revisión de decks | Estado por slide, comentarios y "pedir cambios en la 4" | M | Nuevo |
| **E7** | Bandeja de revisión | "All projects" + feedback | Vista "Revisión" con lo que espera al usuario (artefactos, aprobaciones, PRs) | M | Parcial |

Notas:

- **E4 es el que más cambia el producto**: convierte un artefacto en algo que se manda a alguien que no tiene Codync. Hoy figura explícitamente como "not yet".
- **E1–E2 dependen de B9/B12.** Sin anclas no hay comentario útil; sin versiones no hay "resuelto".
- **E7 no es una pantalla nueva de cero:** es un filtro sobre lo que ya emiten aprobaciones, artefactos y rutinas.

### Bloque F · Handoff a código (F1–F7)

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **F1** | "Implementar este diseño" → rama/PR | Handoff a Cursor/Codex | Acción que crea rama en el workspace y un turno con el artefacto como spec | M | Nuevo |
| **F2** | Export React / Next / Vue | `od-react-export`, `od-nextjs-export`, `od-vue-export` | Skill que escribe componentes en el workspace | M | Nuevo |
| **F3** | Migración Figma → código | `od-figma-migration`, `figma-plugin/` | Importar selección o archivo y generar componentes | L | Nuevo |
| **F4** | Refrescar un codebase a `DESIGN.md` | `od-code-migration` (repo + marca → PR) | Turno con repo + marca que propone un PR acotado | L | Nuevo |
| **F5** | Sincronizar tokens al repo | `tokens.css`, manifest | Escribir `tokens.css` / Tailwind en el workspace y abrir PR | S | Nuevo |
| **F6** | Handoff doc como artefacto | Spec de componentes y estados | Plantilla de handoff que el bot rellena con medidas, estados y notas | S | Nuevo |
| **F7** | Importar paquetes de diseño | `/api/import/claude-design` (ZIP), SVG, Penpot | Importar ZIP/SVG como referencias o artefacto base | M | Nuevo |

Notas:

- **F1 no necesita OpenDesign**: es el puente natural entre "artefacto aprobado" y el repo que el bot ya tiene abierto. Es de las ideas con mejor relación valor/esfuerzo de todo el documento.
- **F4 es el "refresh" que OpenDesign anuncia y todavía no tiene**: conviene esperar a que madure o hacerlo con una skill propia.

### Bloque G · Seguridad y operación (G1–G7)

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **G1** | Proxy BYOK con guardia SSRF | `/api/proxy/{anthropic,openai,…}/stream`, SSRF en el borde | Reutilizar la política de egreso; metadata y link-local siempre fuera | M | Parcial |
| **G2** | Presets de proveedor | OpenAI, Anthropic, Azure, Gemini, Ollama, LM Studio, vLLM, Atlas | Formulario único (URL + clave + modelo) con prueba de conexión | S | Parcial |
| **G3** | Allowlist de gateways internos | `OD_ALLOWED_INTERNAL_HOSTS` | Lista exacta por computadora, auditable, solo para endpoints configurados | S | Nuevo |
| **G4** | Solo lectura por defecto | MCP read-only y capabilities mínimas | Aplicar las políticas de herramientas existentes al conector de diseño y a los plugins | S | Parcial |
| **G5** | Cuarentena y firma de terceros | Flujo de publicación del registro | Instalar en cuarentena, revisar, aprobar el dueño; firma del registro | M | Nuevo |
| **G6** | Procedencia por artefacto | Paquetes con procedencia | Guardar marca, plantilla, plugin y commit con cada artefacto y mostrarlo en el visor | S | Nuevo |
| **G7** | Cuotas y límites | Artefacto ≤ 5 MiB, renders y generaciones | Límites por bot y por computadora para tamaño, exports, imágenes y minutos de vídeo; visibles en Usage | M | Parcial |

Notas:

- **G1–G3 no se escriben de cero.** `docs/reference/egress-policy.md` ya resuelve el 80 %; lo que falta es la superficie de configuración y los presets.
- **G5 es obligatorio antes de C8.** Un registro comunitario sin cuarentena es una vía de inyección de prompts hacia todos los bots.
- **G6 es barato y evita el problema legal**: saber qué marca y qué plantilla produjo cada pieza.

### Bloque H · Estudio empaquetado, estilo n8n/ComfyUI (H1–H8)

Este bloque es el "OpenDesign completo dentro de Codync". Sigue el patrón ya existente de `host/src/n8n.rs` + `apps/desktop/src/main/n8n.ts` + `views/n8n/N8nWindow.tsx` + tarjeta en el rail, y la regla de `docs/plans/bundled-tools-production.md`: **un proceso, un puerto, datos en la carpeta del usuario**.

| ID | Qué añade | Origen en OpenDesign | Dónde aterriza en Codync | Esf. | Estado |
| --- | --- | --- | --- | --- | --- |
| **H1** | Paquete `resources/opendesign` | Build del monorepo (Next.js + daemon) + Node embebido | `extraResources`, datos en `userData/opendesign`, puerto libre, salud por una ruta `/api/*` (p. ej. `/api/skills`) | XL | Nuevo |
| **H2** | Ventana embebida | Shell de escritorio + preview | Patrón `N8nWindow`: página de espera, origen local permitido, salto al editor, enlaces al navegador | M | Nuevo |
| **H3** | Auto-login local sin cuenta | `OD_API_TOKEN`, Basic Auth | Token en el vault e inyección por sesión; nunca se ve un login | S | Nuevo |
| **H4** | Tarjeta "Diseño" en rail y Extensiones | Home y proyectos del producto | Abrir, Parar, Log, Espacio, Actualizar (igual que n8n) | S | Nuevo |
| **H5** | Ciclo de vida y respaldos | Daemon + SQLite | Arranque con el host, parada ordenada, sin huérfanos, respaldo `.zip` antes de actualizar | M | Nuevo |
| **H6** | Puente MCP bidireccional | Servidor MCP + BYOK | Codync → OpenDesign (proyectos, archivos, plugins) y OpenDesign → Codync (chat, artefactos) como conectores | L | Nuevo |
| **H7** | Artefactos compartidos entre ambos | Bloque `<artifact>`, proyectos | Publicar desde el estudio a la Library y abrir artefactos de Codync en el estudio | M | Nuevo |
| **H8** | Actualización, rollback y matriz | Releases 0.x | Versión fijada, reemplazo versionado, rollback, matriz Windows/macOS/Linux y tamaño medido | M | Nuevo |

Notas:

- **El encaje técnico es bueno:** su daemon es Node + Express + SQLite y escucha en un puerto, exactamente lo que el runner ya soporta. Lo pesado es el build de Next.js y el módulo nativo de SQLite por plataforma.
- **El coste oculto es el segundo runtime de agentes.** OpenDesign lanza sus propios CLIs. Si se empaqueta, hay que decidir: (a) que use el mismo CLI que el usuario ya tiene, con sus credenciales, o (b) modo estudio de solo lectura/edición sin agente. La opción (a) duplica procesos; la (b) recorta la mitad del producto.
- **Solo escritorio.** iPhone, Android y TUI no embeben el estudio; siguen viendo artefactos y la Library. Es la misma excepción que n8n, ComfyUI y Penpot.
- **No empaquetar su app Electron.** Se empaqueta el daemon + web; su shell no aporta nada y suma tamaño.

---

## Parte III · Plan por olas

| Ola | Contenido | Días | Aceptación |
| --- | --- | --- | --- |
| **0 · Prueba** | A1 | 1–2 | Instalar el conector desde Extensiones; un bot lista un proyecto y lee un archivo |
| **1 · Marca y calidad** | A4, A5, A7, A8, B7, B8, B10, C4 | 10–12 | Un bot con marca propia produce un artefacto validado, con marcos de dispositivo, colecciones y 8 skills de diseño |
| **2 · Piezas y medios** | B1, B2, B3, B5, B12, C1, C2, C3, D1, D2 | 15–20 | Un deck navegable con PDF e imagen generada llega al chat como adjunto en los cuatro clientes |
| **3 · Estudio** | H1–H8, D4–D6 | 20–25 | En una máquina limpia se instala, abre el estudio, publica al chat y no deja huérfanos al cerrar |
| **4 · Equipo y handoff** | E1–E7, F1–F7, G1–G7 | continuo | Un artefacto aprobado se comparte por link, se comenta y se convierte en PR |

Total aproximado: **10–12 semanas** con un dev y agentes; 4–6 con dos. La Ola 1 sola son dos semanas y ya cambia cómo se ve todo lo que Codync produce.

**Orden recomendado si solo se confirman cinco cosas:** `A1`, `A5`, `A8`, `B8`, `B3`.

### Encaje en el runner de motores

La regla de `bundled-tools-production.md` es dura y conviene aplicarla antes de prometer nada: **un motor entra si arranca como un proceso, escucha en un puerto y guarda en su carpeta de usuario**.

| Motor | Procesos | Runtime | Puerto | Auth | Primera entrega | Veredicto |
| --- | --- | --- | --- | --- | --- | --- |
| **n8n** | 1 | Node | 5678, libre | Propietario sembrado + cookie | Todas | Dentro |
| **ComfyUI** | 1 | Python + torch | 8188, libre | Ninguna | Windows x64 | Dentro |
| **Penpot** | 4 (Postgres, Redis, backend, frontend) | JDK + binarios | Uno visible | Propietario sembrado | Windows | Planificado aparte |
| **OpenDesign** | 1 | Node 24 + SQLite nativo | Libre | `OD_API_TOKEN` local | Windows, luego macOS | Encaja; build de Next.js y módulo nativo por plataforma |

OpenDesign es, en forma, más simple que Penpot y parecido a n8n. Lo que lo hace caro no es el proceso: es el build del frontend y el hecho de que su daemon quiere lanzar sus propios agentes.

---

## Parte IV · Arquitectura de la integración recomendada (L1 + L2)

```mermaid
flowchart LR
    Bot[Bot / grupo] -->|perfil + DESIGN.md| Host
    Host[host/src/design/] --> Catalog[design_system + template]
    Host --> Brand[brand: resolver por bot]
    Host --> Artifacts[chat/artifacts.rs]
    Artifacts -->|publish validado| Client[Clientes]
    Host -->|export| Render[Render PDF/PNG]
    Host -->|eventos design/artifact| Client
    Plugin[Plugin open-design.json] --> Host
    OD[OpenDesign daemon opcional] -.->|MCP| Host
```

Módulos nuevos, uno por responsabilidad:

| Módulo | Responsabilidad |
| --- | --- |
| `host/src/design/mod.rs` | Servicio, estado, eventos |
| `host/src/design/catalog.rs` | Design systems y plantillas empaquetadas |
| `host/src/design/brand.rs` | Parsear y validar `DESIGN.md`; resolver la marca de un bot |
| `host/src/design/export.rs` | PDF/PNG; el render host-side queda detrás de una feature |
| `host/src/design/plugin.rs` | Manifiesto, validación y cuarentena |
| `host/src/design/bridge.rs` | Conector con el daemon de OpenDesign (solo si L3) |

API (Control, como el resto del chat): `designSystems`, `designSystemInstall`, `designSystemSet`, `designTemplates`, `designTemplateApply`, `artifactExport`, `artifactVersions`, `artifactRestore`, `artifactPin`, `artifactDelete`, `pluginList`, `pluginInstall`, `pluginValidate`, `designState`.
Eventos: `design`, `artifactExport`, `plugin`, todos con `rev`.
Tablas: `design_system`, `design_template`, `artifact_version`, `artifact_export`, `plugin`, `bot_brand`.

Clientes:

- **Todos:** catálogo, selector de marca, colecciones, versiones, export como adjunto, marcos de dispositivo, aviso de lint.
- **Escritorio:** además, el estudio embebido y el editor de comentarios.
- **TUI:** catálogo, marca, export por comando, abrir artefacto y versiones.

Compatibilidad: todo lo anterior es aditivo. Un host viejo no tiene `design` y los clientes lo ocultan con la misma comprobación de versión que ya usan para `library`. No hace falta subir `minApp` salvo que se renombre algo.

---

## Parte V · Licencias, marcas y límites

| Elemento | Licencia / riesgo | Qué hacer |
| --- | --- | --- |
| Código de OpenDesign | Apache-2.0 | Reutilizar con `NOTICE` y atribución; nunca copiar su marca al producto |
| 151 design systems de marcas | Marcas de terceros + assets | **No empaquetar.** Escribir 6–10 sistemas propios; los de marca solo si el usuario los importa |
| Fuentes de los design systems | Variables por paquete | No redistribuir fuentes; usar las del sistema o pedir al usuario |
| Skills | Cada una con su licencia (p. ej. `guizang-ppt`) | Auditar una por una; conservar `NOTICE` |
| 277 plugins + 183 ejemplos | Mayormente Apache-2.0, mixto | No empaquetar el catálogo entero; curaduría + cuarentena |
| HyperFrames | Apache-2.0; miniaturas © HeyGen | Empaquetar el framework, no las miniaturas del catálogo |
| Prompt templates (imagen/vídeo) | Atribución en el repo | Mantener la atribución visible |
| OpenDesign Cloud y su telemetría | Servicio de terceros | **No integrar.** Solo BYOK; nada de session replay ni analítica suya |

---

## Parte VI · Riesgos y decisiones abiertas

| Riesgo | Impacto | Mitigación |
| --- | --- | --- |
| Paridad de cuatro clientes | Cada idea de UI cuesta 4× | Host-only cuando se pueda; escritorio-only para el estudio (precedente n8n) |
| Segundo runtime de agentes en el estudio | Credenciales y procesos duplicados | Modo estudio sin agente, o mismo CLI con las credenciales del usuario |
| Tamaño del paquete (Node + Chromium + FFmpeg) | Instalador grande | Medir antes de H1; Chromium/FFmpeg solo si ya vienen por Penpot/ComfyUI |
| Módulo nativo de SQLite por plataforma | Builds frágiles | Fijar versión de Node y ABI; CI por plataforma |
| OpenDesign cambia rápido (0.13) | Rupturas | Fijar tag/commit; vendorizar solo lo que se copia; no seguir `main` |
| Límite de 5 MiB por artefacto | Decks con imágenes no caben | Subir el límite para decks, o assets por referencia a la Library |
| macOS y Linux | Primera entrega incompleta | Empezar por Windows, como ComfyUI y Penpot |
| Rutas largas de Windows | Fallos al descomprimir `resources` | Rutas cortas y fuera del asar, como el resto de motores |

Decisiones que necesitan confirmación antes de empezar:

1. ¿L1+L2 nativo, L3 empaquetado, o los dos?
2. ¿Se acepta un segundo runtime de agentes dentro del estudio?
3. ¿El registro de plugins es propio (C8) o se queda en local (C5–C7)?
4. ¿Los links públicos (E4) salen por el relay existente o por el cloud?
5. ¿Se sube el límite de artefactos para decks o se referencian assets?

---

## Parte VII · Lo que NO conviene traer

- **Sus 26 CLIs de agentes.** Codync ya tiene ACP, fallback y descubrimiento de modelos; duplicarlo no aporta.
- **Su chat, sus proyectos y su SQLite como fuente de verdad.** El host manda; OpenDesign es catálogo y estudio, no dueño del estado.
- **Su app Electron.** Se usa el daemon + web si se quiere L3.
- **Los 151 design systems de marcas.** Riesgo de marca y de licencia de fuentes.
- **El catálogo entero de 277 plugins.** Curaduría y cuarentena, no espejo.
- **OpenDesign Cloud y su telemetría.** Solo BYOK.
- **Su sistema de cuentas.** Codync ya tiene Clerk, dispositivos y permisos.

---

## Anexo · Cómo verificar el repo antes de copiar algo

```bash
git clone https://github.com/nexu-io/open-design
cd open-design
cat LICENSE                       # Apache-2.0
cat design-systems/README.md      # forma del paquete y procedencia
cat plugins/spec/SPEC.md          # contrato del manifiesto
cat docs/agent-adapters.md        # contrato de runtimes
cat docs/skills-protocol.md       # formato SKILL.md
ls skills | head                 # licencias por skill
ls design-templates             # plantillas y modos
```

Regla de oro: **copiar contratos y contenido curado, no productos completos**. Lo que se copie entra con licencia, procedencia y versión en `docs/reference/upstream-attribution.md`.
