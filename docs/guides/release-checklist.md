# Checklist de release

Usar en el merge de una rama de trabajo a `dev` y de `dev` a `main`.

## Antes de mergear

1. La rama parte de `dev` actualizado y no toca hunks ajenos.
2. `cargo fmt --check` pasa en `host/`.
3. Tests escritos para cada cambio de lógica; los no ejecutados quedan anotados en el resumen.
4. Cualquier cambio visible en iPhone o Android tiene sus notas en `apps/ios/WhatsNew.md` y
   `apps/android/WhatsNew.md`, en `zh-Hant` y `en-US`.
5. La documentación afectada (`docs/features/`, `docs/reference/`, `web/content/docs/`) está al día.
6. `docs/plans/api-coverage.md` regenerado si se añadieron o quitaron métodos del host.

## Compatibilidad

- `host/src/compat.rs`: `MIN_APP` (versión mínima del iPhone/Android que habla con este host).
- `apps/ios/Kit/Sources/CodyncKit/Models/Compatibility.swift`: `minHost`.
- `apps/android/core/src/main/kotlin/com/codync/android/core/Compatibility.kt`: `MIN_HOST`.
- Un cambio aditivo no los toca. Renombrar o quitar un método sube `MIN_APP` en el mismo release y
  retrasa el release hasta que la App Store tenga la app.
- El escritorio y la TUI viajan con el host; no tienen `minHost` propio.

## Versión

- `MARKETING_VERSION` en `apps/project.yml`, `version` en `host/Cargo.toml` (y `Cargo.lock`) y
  `apps/desktop/package.json` (y `package-lock.json`) con el mismo valor.
- `xcodegen generate --spec apps/project.yml` en un Mac después de tocar `project.yml`.
- Nunca tocar `CURRENT_PROJECT_VERSION`.
- Un bump por merge a `main`; si ya está por delante del último tag `v*`, no se repite.

## Verificación por plataforma

```sh
cd host && cargo test && cargo clippy --all-targets -- -D warnings
cd apps/desktop && npm run typecheck && npm test
cd apps/ios/Kit && xcodebuild test -scheme CodyncKit-Package -destination 'platform=iOS Simulator,name=<iPhone>'
cd apps/android && ./gradlew :core:test :app:testDebugUnitTest :app:assembleDebug :app:lintDebug
cd cloud && npm test && npm run typecheck
cd relay && npm test && npm run typecheck
```

Después: e2e en macOS, Linux (Lima `codync-linux`) y Windows (UTM); iPhone en simulador y Android en
emulador para cada pantalla nueva. Matar la build anterior antes de instalar la nueva.

## Cloud

- `cloud/` se despliega a mano: `npm run deploy:dev`, probar en dev, y justo después del merge
  `npm run deploy:main`, incluidos buckets y migraciones nuevas.

## Cierre

- Parte de estado actualizado (`docs/plans/proposals-50-status.md`, `verification-findings.md`).
- Si la demo web se publica, `cd apps/desktop && npm run build:demo` y commit del bundle.
