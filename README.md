# PushBot

Aplicación de escritorio construida con **Tauri v2** y **Rust** que planifica proyectos pequeños por fases mediante una API compatible con chat completions (**FreeLLMAPI**) y ejecuta entre **1 y 3 fases diarias** con código real, validación controlada, commits convencionales y `push` automático a GitHub en segundo plano.

> **Estado del proyecto**: Fases 0 a 10 completadas.

## Estado de fases

| Fase | Descripción | Estado | Plan | Acta |
|------|-------------|--------|------|------|
| Fase 0 | Base del workspace, `pushbot-core`, ventana Tauri e IPC `ping` | Completada | [Plan](docs/fases/FASE_0_plan.md) | [Acta](docs/fases/FASE_0_acta.md) |
| Fase 1 | Secretos en llavero (`keyring`) y configuración extendida | Completada | [Plan](docs/fases/FASE_1_plan.md) | [Acta](docs/fases/FASE_1_acta.md) |
| Fase 2 | Cliente LLM (`LlmProvider`, `FreeLlmApi`, backoff, `generate_json`) | Completada | [Plan](docs/fases/FASE_2_plan.md) | [Acta](docs/fases/FASE_2_acta.md) |
| Fase 3 | Persistencia SQLite (`rusqlite` bundled) y migraciones | Completada | [Plan](docs/fases/FASE_3_plan.md) | [Acta](docs/fases/FASE_3_acta.md) |
| Fase 4 | Planificador de 15–40 fases y comando IPC `crear_proyecto` | Completada | [Plan](docs/fases/FASE_4_plan.md) | [Acta](docs/fases/FASE_4_acta.md) |
| Fase 5 | Ejecutor con contexto acotado y validación anti-traversal | Completada | [Plan](docs/fases/FASE_5_plan.md) | [Acta](docs/fases/FASE_5_acta.md) |
| Fase 6 | Validador con lista permitida, timeout, escáner de secretos y reintentos | Completada | [Plan](docs/fases/FASE_6_plan.md) | [Acta](docs/fases/FASE_6_acta.md) |
| Fase 7 | Git CLI (`std::process::Command`) y API REST de GitHub | Completada | [Plan](docs/fases/FASE_7_plan.md) | [Acta](docs/fases/FASE_7_acta.md) |
| Fase 8 | Programador diario, bandeja del sistema, cierre minimizado, autostart y notificaciones | Completada | [Plan](docs/fases/FASE_8_plan.md) | [Acta](docs/fases/FASE_8_acta.md) |
| Fase 9 | Interfaz gráfica vanilla (Panel, Proyectos, Historial, Configuración, tema claro/oscuro) | Completada | [Plan](docs/fases/FASE_9_plan.md) | [Acta](docs/fases/FASE_9_acta.md) |
| Fase 10 | Pruebas E2E, límite de tamaño por commit, permisos mínimos, CSP estricta y empaquetado | Completada | [Plan](docs/fases/FASE_10_plan.md) | [Acta](docs/fases/FASE_10_acta.md) |

## Arquitectura

```text
.
├── Cargo.toml                  # Workspace Cargo (pushbot-core + src-tauri)
├── crates/
│   └── pushbot-core/           # Lógica de negocio e infraestructura (sin dependencia de Tauri)
│       ├── src/
│       │   ├── lib.rs          # Logging con tracing
│       │   ├── error.rs        # Errores tipados con thiserror
│       │   ├── config.rs       # config.toml en app data dir + validaciones
│       │   ├── secrets.rs      # Llavero del sistema (keyring) + MemorySecretStore
│       │   ├── llm.rs          # Trait LlmProvider + FreeLlmApi (rustls, backoff, 429, JSON)
│       │   ├── state.rs        # SQLite (projects, phases, runs, activity_logs)
│       │   ├── planner.rs      # Planificación en 15–40 fases
│       │   ├── executor.rs     # Contexto y escritura segura de archivos
│       │   ├── validator.rs    # Lista permitida, timeout, escáner de secretos y reintentos
│       │   ├── git.rs          # Git CLI (Conventional Commits, Co-authored-by, dry-run)
│       │   ├── github.rs       # Verificación y creación de repos en GitHub
│       │   └── scheduler.rs    # Sorteo diario, recuperación, modo confirmación y motor
│       └── tests/
│           ├── smoke.rs
│           └── integration_e2e.rs
├── src-tauri/                  # Host Tauri v2 (IPC, TrayIcon, autostart, notification)
│   ├── Cargo.toml
│   ├── tauri.conf.json         # CSP estricta y ventana principal
│   ├── capabilities/
│   │   └── default.json        # Permisos mínimos requeridos
│   └── src/
│       ├── main.rs
│       ├── app.rs              # Bandeja del sistema, cierre a bandeja y loop scheduler
│       └── commands.rs         # Comandos IPC
├── ui/                         # HTML5 + CSS3 + JS vanilla (sin frameworks ni bundler)
│   ├── index.html
│   ├── styles.css
│   └── app.js
└── docs/fases/                 # Planes y actas de las Fases 0 a 10
```

## Requisitos

- **Rust estable** (`rustup`, `cargo`, `rustc`, `clippy`, `rustfmt`). Probado con `rustc 1.100.0` (`stable-x86_64-pc-windows-gnu`).
- **Tauri CLI v2**: `cargo install tauri-cli --version "^2" --locked`
- **Compilador C / binutils en Windows**:
  - Visual Studio 2022 Build Tools (carga de trabajo C++) con `x86_64-pc-windows-msvc`, o
  - `WinLibs` (MinGW-w64 UCRT con `gcc`, `dlltool`, `windres`) junto a `stable-x86_64-pc-windows-gnu`.
- **Microsoft Edge WebView2 Runtime** (preinstalado en Windows 10/11).
- **Git** (`git` disponible en el `PATH`).

## Compilación, validación y ejecución

> **Nota para Windows + MinGW con rutas con espacios**: si la ruta del repositorio contiene espacios (por ejemplo `Nueva carpeta`), exporta `CARGO_TARGET_DIR` hacia una ruta sin espacios antes de compilar con `windres`.

```powershell
# Opcional en Windows MinGW si la ruta del repo contiene espacios
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\pushbot-target"

# Formato, linter y pruebas unitarias + integración E2E
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Ejecutar en desarrollo
cargo run -p pushbot

# Compilar binario/paquete de producción con Tauri v2
cargo tauri build
```

## Uso rápido

1. Abre **Configuración** en PushBot y guarda:
   - `GITHUB_TOKEN` (con permiso `repo` si creará repositorios nuevos).
   - Clave de **FreeLLMAPI** (u otro proveedor compatible con `/chat/completions`).
   - `base_url`, `model`, `Usuario GitHub`, `Email Git`, rango diario (`1..=3` pushes) y horario permitido.
   - Opcionalmente activa **Modo confirmación manual**, **Modo dry-run** o **Autostart**.
2. Ve a **Proyectos** y crea un proyecto indicando nombre, stack e idea; PushBot generará entre 15 y 40 fases incrementales.
3. En **Panel**, supervisa los pushes de hoy (`hechos / planeados`), la próxima ranura horaria, pausa/reanuda o ejecuta manualmente con **Ejecutar ahora**.
4. Al cerrar la ventana, la aplicación continúa en segundo plano desde la **bandeja del sistema**; usa el menú contextual para ejecutar, pausar, abrir el panel o salir completamente.

## Límites y reglas operativas

- **Pushes diarios**: entre 1 y 3 por día dentro de la ventana horaria configurada; si no hay fases pendientes válidas o el LLM/validación falla, ese día se ejecutan menos pushes (nunca se crean commits vacíos ni de relleno).
- **Integridad de commits**: nunca se altera `GIT_AUTHOR_DATE` ni `GIT_COMMITTER_DATE`; nunca se ejecuta `git push --force`.
- **Límite por commit**: tamaño máximo configurable por commit (`max_commit_bytes`, por defecto `524288` bytes = 512 KiB).
- **Fases por proyecto**: el planificador exige entre 15 y 40 fases verificables por proyecto.

## Seguridad

- **Secretos aislados**: `GITHUB_TOKEN` y la clave LLM se guardan exclusivamente en el llavero del sistema operativo (`keyring`); jamás se escriben en `config.toml`, SQLite, URLs remotas de `.git/config` ni logs, y nunca se devuelven al frontend.
- **Código generado no confiable**:
  - Validación estricta de rutas (`sanitize_relative_path`: bloquea `..`, rutas absolutas, prefijos de unidad, symlinks externos y cualquier modificación bajo `.git/`).
  - Lista permitida estricta de comandos de validación (`cargo`, `npm`, `node`, `python`, `python3`, `pytest`, `ruff`) sin shell intermedio, rechazando operadores (`|`, `&`, `;`, `>`, `<`, `` ` ``, `$(`), con timeout y variables sensibles eliminadas del entorno.
  - Escáner de patrones de secretos antes de escribir o confirmar cambios.
- **Frontend endurecido**: CSP estricta (`default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; connect-src 'none'; object-src 'none'; base-uri 'self'; form-action 'self'`), manipulación segura del DOM con `textContent` y permisos mínimos en `src-tauri/capabilities/default.json`.

## Transparencia sobre el uso de IA

PushBot utiliza modelos de lenguaje externos configurados por el usuario para planificar fases y generar código en los repositorios gestionados. Todo commit generado incluye explícitamente el trailer `Co-authored-by: PushBot AI <pushbot@users.noreply.github.com>` y solo se registra tras superar las pruebas y validaciones configuradas en el proyecto (con revisión humana opcional mediante el **Modo confirmación manual**).

## Plantilla original del repositorio

Este repositorio conserva los recursos base de contexto y validación (`AGENTS.md`, `context-bank/`, `skills-bank/`, `scripts/validate.py`), verificables con `python scripts/validate.py`.
