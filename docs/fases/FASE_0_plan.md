# FASE 0 — Plan: Base del workspace

## 1. Objetivo
Establecer la estructura base del workspace Cargo de **PushBot** con `pushbot-core` y `src-tauri`, una ventana Tauri v2 mínima con comando IPC `ping`, carga/creación de `config.toml` en el directorio de datos de la aplicación, inicialización de logs con `tracing`, `.gitignore` actualizado, `README.md` inicial y prueba de humo ejecutada con éxito.

## 2. Alcance
- **Incluido en Fase 0**:
  - Workspace Cargo en la raíz (`Cargo.toml`) con los miembros `crates/pushbot-core` y `src-tauri`.
  - Crate `crates/pushbot-core` sin dependencias de Tauri, con:
    - `error.rs`: errores tipados base con `thiserror` (`PushBotError`).
    - `config.rs`: estructura `AppConfig` mínima serializable en TOML y funciones para resolver la ruta de datos de la app y cargar/crear `config.toml` por defecto.
    - `lib.rs`: exportación pública de módulos y función `init_tracing` con `tracing` + `tracing-subscriber`.
    - Tests unitarios y test de humo (`tests/smoke.rs`).
  - Crate `src-tauri` con Tauri v2 (`tauri.conf.json`, `capabilities/default.json`, `build.rs`, `src/main.rs`, `src/lib.rs`, `src/commands.rs`) exponiendo el comando IPC `ping` y arrancando una ventana mínima.
  - Frontend mínimo en `ui/` (`index.html`, `styles.css`, `app.js`) sin bundler que invoque `ping` via IPC de Tauri y muestre la respuesta.
  - `.gitignore` ampliado para ignorar `target/`, `projects/`, artefactos de Tauri, bases de datos locales y secretos.
  - Actualización de `git remote origin` a `https://github.com/leleo6/autogit.git` (sin push).
- **Fuera de alcance en Fase 0**:
  - Llavero del sistema (`keyring`), cliente LLM, SQLite, planificador, ejecutor, validador, Git/GitHub, scheduler/bandeja y UI completa (corresponden a las Fases 1 a 10).

## 3. Archivos a crear o modificar
- `Cargo.toml` (nuevo, workspace raíz)
- `.gitignore` (modificar para añadir `target/`, `projects/`, `*.db`, `pushbot.zip`, etc.)
- `crates/pushbot-core/Cargo.toml` (nuevo)
- `crates/pushbot-core/src/lib.rs` (nuevo)
- `crates/pushbot-core/src/error.rs` (nuevo)
- `crates/pushbot-core/src/config.rs` (nuevo)
- `crates/pushbot-core/tests/smoke.rs` (nuevo)
- `src-tauri/Cargo.toml` (nuevo)
- `src-tauri/build.rs` (nuevo)
- `src-tauri/tauri.conf.json` (nuevo)
- `src-tauri/capabilities/default.json` (nuevo)
- `src-tauri/icons/` (íconos mínimos válidos para que `tauri::generate_context!()` compile)
- `src-tauri/src/main.rs` (nuevo)
- `src-tauri/src/lib.rs` (nuevo)
- `src-tauri/src/commands.rs` (nuevo)
- `ui/index.html`, `ui/styles.css`, `ui/app.js` (nuevos)
- `README.md` (actualizar tras pasar las pruebas)
- `docs/fases/FASE_0_acta.md` (nuevo, al cierre de la fase)

## 4. Criterios de aceptación
1. `cargo fmt --all -- --check` pasa sin diferencias.
2. `cargo clippy --workspace --all-targets -- -D warnings` pasa sin warnings ni errores.
3. `cargo test --workspace` pasa incluyendo el test de humo de `pushbot-core` y el test de `ping` en `src-tauri`.
4. `config.rs` crea y lee correctamente `config.toml` dentro de un directorio de datos sin `unwrap()` en código de producción.
5. `pushbot-core` no depende de `tauri`.
6. `README.md` y `docs/fases/FASE_0_acta.md` reflejan fielmente el estado de la Fase 0.

## 5. Riesgos y mitigaciones
- **Entorno sin Rust/MSVC preinstalado**: se instalará `Rustlang.Rustup` y `Microsoft.VisualStudio.2022.BuildTools` (C++ workload) vía `winget`; si Build Tools requiere UAC o reinicio, se reportará de inmediato.
- **Íconos requeridos por `tauri-build`**: `tauri.conf.json` y `tauri::generate_context!()` exigen íconos válidos (ej. `icon.png` / `icon.ico`). Se generará un PNG/ICO RGBA válido desde script reproducible para no fallar en compilación.
- **Convivencia con la plantilla (`context-bank/`, `skills-bank/`, `scripts/validate.py`)**: se conservarán intactos los archivos de la plantilla y se verificará que `scripts/validate.py` siga pasando.
