# FASE 0 — Acta de cierre: Base del workspace

## 1. Qué se hizo
- Se creó el workspace Cargo raíz (`Cargo.toml`) con los miembros `crates/pushbot-core` y `src-tauri`.
- Se implementó `pushbot-core` (sin dependencias de Tauri):
  - `error.rs`: enumeración `PushBotError` con `thiserror` y alias `Result<T>`.
  - `config.rs`: `AppConfig` (`app_name`, `log_level`) serializado en TOML, resolución multiplataforma del directorio de datos (`default_app_data_dir`), `config_file_path`, `load_or_create_config` y `save_config`, sin `unwrap()` en código de producción.
  - `lib.rs`: función idempotente `init_tracing` basada en `tracing` + `tracing-subscriber`.
  - `tests/smoke.rs`: prueba de humo que valida `init_tracing` y creación/lectura de `config.toml` en directorio temporal.
- Se implementó `src-tauri` con Tauri v2:
  - `tauri.conf.json` configurado con `frontendDist: "../ui"`, `withGlobalTauri: true` y CSP estricta (`default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:`).
  - `capabilities/default.json` con permiso mínimo `core:default` para la ventana `main`.
  - `commands.rs`: estado `AppRuntimeState`, estructura `PingResponse`, función pura `build_ping_response` y comando IPC `#[tauri::command] ping`.
  - `lib.rs` y `main.rs`: inicialización de `tracing`, carga/creación de `config.toml` en `app_data_dir` y registro del handler `ping`.
  - Íconos RGBA válidos (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`) generados en `src-tauri/icons/`.
- Se creó la interfaz mínima en `ui/` (`index.html`, `styles.css`, `app.js`) en HTML5 + CSS3 + JS vanilla sin bundler que invoca `ping` y muestra estado, nombre de app, versión y ruta de `config.toml`.
- Se actualizó `.gitignore` para excluir `target/`, `Cargo.lock`, `src-tauri/gen/`, `projects/`, `config.toml`, `*.db*` y `pushbot.zip`.
- Se actualizó el remoto `git origin` a `https://github.com/leleo6/autogit.git` (sin hacer `push`).

## 2. Archivos tocados
- Modificados: `.gitignore`, `README.md`
- Creados:
  - `Cargo.toml`
  - `docs/fases/FASE_0_plan.md`, `docs/fases/FASE_0_acta.md`
  - `crates/pushbot-core/Cargo.toml`, `crates/pushbot-core/src/lib.rs`, `crates/pushbot-core/src/error.rs`, `crates/pushbot-core/src/config.rs`, `crates/pushbot-core/tests/smoke.rs`
  - `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`
  - `src-tauri/icons/32x32.png`, `src-tauri/icons/128x128.png`, `src-tauri/icons/128x128@2x.png`, `src-tauri/icons/icon.ico`
  - `ui/index.html`, `ui/styles.css`, `ui/app.js`

## 3. Resultado de las pruebas
Ejecución tras el último cambio de código Rust (usando `$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\pushbot-target"` y `stable-x86_64-pc-windows-gnu` + WinLibs):
- `cargo fmt --all -- --check`: **PASS** (exit code 0, sin diferencias).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (exit code 0, 0 warnings de clippy).
- `cargo test --workspace`: **PASS** (exit code 0):
  - `pushbot_lib` unit tests: 1 passed, 0 failed (`commands::tests::build_ping_response_returns_pong_and_metadata`).
  - `pushbot-core` unit tests: 2 passed, 0 failed (`config::tests::creates_default_config_when_missing_and_reloads_it`, `config::tests::saves_and_reads_custom_config_values`).
  - `pushbot-core` integration (`tests/smoke.rs`): 1 passed, 0 failed (`smoke_initializes_tracing_and_config_file`).
- `python scripts/validate.py`: **PASS** (`OK: All JSON files, skills-bank index/frontmatter, and context-bank paths are valid.`).

## 4. Decisiones tomadas
- **Toolchain GNU + WinLibs en este entorno Windows**: la instalación automatizada de `Microsoft.VisualStudio.2022.BuildTools` falló con código `1602` (UAC interactivo). Se instaló `stable-x86_64-pc-windows-gnu` (`rustc 1.100.0`) y `WinLibs` (MinGW-w64 UCRT en `%LOCALAPPDATA%\Programs\WinLibs`) para contar con `gcc`, `dlltool` y `windres`. El código Rust sigue siendo compatible con `msvc` y `gnu`.
- **`crate-type = ["rlib"]` en `src-tauri/Cargo.toml`**: en Windows MinGW, generar `cdylib` (`pushbot_lib.dll`) excede el límite de 65,535 ordinales exportados de PE/COFF. Para escritorio Tauri v2 solo se requiere `rlib` enlazado por el binario `pushbot`.
- **`CARGO_TARGET_DIR` sin espacios durante compilación MinGW**: la ruta del repositorio contiene el espacio `Nueva carpeta`, lo que hace que `windres` (MinGW) falle al pasar `-I <OUT_DIR>` a `cc1.exe`. Se documentó en `README.md` el uso de `CARGO_TARGET_DIR` sin espacios en ese escenario.
- **UI vanilla sin bundler con CSP estricta**: `withGlobalTauri: true` en `tauri.conf.json` permite invocar `window.__TAURI__.core.invoke` desde `ui/app.js` sin scripts en línea.

## 5. Pendientes (para Fase 1)
- Implementar `crates/pushbot-core/src/secrets.rs` con `keyring` para guardar, leer y eliminar `GITHUB_TOKEN` y la clave de FreeLLMAPI en el llavero del sistema.
- Extender `config.rs` con `base_url`, `modelo`, usuario de GitHub, pushes mínimos/máximos (1 a 3), horario permitido y modo confirmación.
- Exponer comandos IPC en `src-tauri` para leer/guardar configuración y estado de secretos sin devolver nunca los secretos al frontend.
