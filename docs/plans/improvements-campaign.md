# Parte de la campaña de mejoras

Actualizado: 2026-12-07.

## Integrado en `feat/opendesign-integration`

| Bloque | Qué entró | Estado |
| --- | --- | --- |
| 50 propuestas | Host, escritorio, iPhone, Android y TUI, más correcciones de auditoría | Integrado |
| Texto corrupto | 16 archivos con mojibake reparados; escaneo final sin hallazgos | Integrado |
| 1-5 Localización y accesibilidad | Traducciones dañadas, árabe, etiquetas de accesibilidad, Dynamic Type, foco en diálogos | Integrado |
| 6-10 Terminal | Roles y tarjetas en TUI, cierre de handoff, acciones de suscripción, pantallas en la paleta, tests | Integrado |
| 11-15 Cloud y backups | `lastError` con reintento, `deleteBackup`, recuperación de clave, migración `0010`, sweep R2 | Integrado |
| 16-20 SDK y webhooks | Typecheck/CI del SDK, varias suscripciones, eventos nuevos, entrega firmada, OpenAPI desde `METHODS` | Integrado |
| 21-25 Equipos | Auditoría, presets de rol en lote, handoff entre computadoras, tablero con vistas, tests | Integrado |
| 26-30 Atención y chat | Snooze con fecha, aprobación con nota, búsqueda del outline, variables de respuestas, sync de vistas | Integrado |
| 31-35 Rutinas | Diff y deshacer del planificador, reordenar pasos, diff de replay, plantillas con búsqueda, export CSV/JSON | Integrado |
| 36-40 Archivos | Historial paginado, reanudar subidas, retención de snapshots, PR desde Git, reconexión de terminal | Integrado |
| 41-45 Servicios | Bootstrap de ComfyUI con checksum, `test all`, caducidad de credenciales, riesgo de plugins, upstream de ACP | Integrado |
| 46-50 Diseño | Historial de brand kits, diff de tokens, anotaciones móviles, vista previa de colecciones, búsqueda en el estudio | En curso |
| 51-55 Multi-dispositivo | Overrides por dispositivo, zona horaria, vista previa del resumen, progreso de Live Activity, conflictos offline en TUI | En curso |
| 56-60 Docs y release | Backlog de 60, estado de las 50, cobertura de API, checklist de release, registro de correcciones | Integrado |

Versión: **2.57.0** en `host/Cargo.toml`, `host/Cargo.lock`, `apps/desktop/package.json`,
`package-lock.json` y `apps/project.yml`.

## Arreglos propios durante la integración

- `host/src/tui/manage/team.rs`: paréntesis desbalanceados y filas tipadas como `(título, detalle)`.
- `host/src/tui/manage/mod.rs`: export de `TeamPage`.
- Conflictos de `WhatsNew` resueltos con unión, sin duplicar filas.
- `apps/android/.../ExtensionsHealthSheet.kt`: import partido que rompía la compilación.
- `apps/desktop/.../SlideShell.tsx`: rol del backdrop para el test de accesibilidad.
- OpenKodo recuperado: el `.jsonc` de OpenCode 2.4.3 ocultaba los modelos del proveedor.

## Pendiente

1. **Compilar y ejecutar tests** en host, escritorio, iOS, Android, cloud y relay (nada se ha compilado).
2. **`xcodegen generate --spec apps/project.yml`** en un Mac tras el bump.
3. **Pases reales** de VoiceOver/TalkBack/Dynamic Type y teclado.
4. **Localización**: literales de las tarjetas nuevas que aún no pasan por `tr()`.
5. **Despliegue cloud** (buckets, migraciones 0008-0010, `deploy:dev`/`deploy:main`).
6. **E2E** en macOS, Linux, Windows, iPhone y Android.
