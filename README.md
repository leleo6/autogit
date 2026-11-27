# PushBot

Aplicación de escritorio hecha con **Tauri v2** y **Rust** que planifica proyectos pequeños por fases mediante IA (API compatible con chat completions / FreeLLMAPI) y ejecuta entre 1 y 3 fases diarias con validación real, commits convencionales y `push` a GitHub desde segundo plano.

> **Estado actual**: Fase 0 completada (base del workspace, `pushbot-core`, `src-tauri`, ventana mínima con IPC `ping`, `config.toml` y `tracing`).

## Estado de fases

| Fase | Descripción | Estado | Documentación |
|------|-------------|--------|---------------|
| Fase 0 | Base del workspace, `pushbot-core`, ventana Tauri mínima e IPC `ping` | Completada | [Plan](docs/fases/FASE_0_plan.md) · [Acta](docs/fases/FASE_0_acta.md) |
| Fase 1 | Secretos (`keyring`) y configuración extendida | Pendiente | — |
| Fase 2 | Cliente LLM (`LlmProvider` y `FreeLlmApi`) | Pendiente | — |
| Fase 3 | Estado persistente en SQLite (`rusqlite`) | Pendiente | — |
| Fase 4 | Planificador de proyectos por fases | Pendiente | — |
| Fase 5 | Ejecutor de fases y escritura segura en workspace | Pendiente | — |
| Fase 6 | Validador con lista permitida, timeout y escaneo de secretos | Pendiente | — |
| Fase 7 | Integración Git CLI y API de GitHub | Pendiente | — |
| Fase 8 | Programador diario en segundo plano, bandeja y notificaciones | Pendiente | — |
| Fase 9 | Interfaz gráfica vanilla completa (Panel, Proyectos, Historial, Config) | Pendiente | — |
| Fase 10 | Pruebas de integración, permisos mínimos, CSP final y empaquetado | Pendiente | — |

## Estructura del proyecto

```text
.
├── Cargo.toml                  # Workspace Cargo raíz
├── crates/
│   └── pushbot-core/           # Lógica de negocio e infraestructura (sin Tauri)
│       ├── src/
│       │   ├── lib.rs
│       │   ├── config.rs       # Lectura/creación de config.toml en app data dir
│       │   └── error.rs        # Errores tipados con thiserror
│       └── tests/
│           └── smoke.rs        # Test de humo
├── src-tauri/                  # Host Tauri v2 (IPC, ventana, capabilities)
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json
│   ├── icons/
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       └── commands.rs         # Comando IPC ping
├── ui/                         # Frontend HTML5 + CSS3 + JS vanilla (sin bundler)
│   ├── index.html
│   ├── styles.css
│   └── app.js
└── docs/
    └── fases/                  # Planes y actas por fase
```

## Requisitos

- **Rust estable** (`rustup`, `cargo`, `rustc`, `clippy`, `rustfmt`). Probado con `rustc 1.100.0` (`stable-x86_64-pc-windows-gnu`).
- **Compilador C / utilidades binutils en Windows**:
  - Opción recomendada oficial: Visual Studio 2022 Build Tools (carga de trabajo C++) con `x86_64-pc-windows-msvc`.
  - Alternativa sin elevación UAC (usada en este entorno): `WinLibs` (MinGW-w64 UCRT, con `gcc.exe`, `dlltool.exe`, `windres.exe`) junto a `stable-x86_64-pc-windows-gnu`.
- **Microsoft Edge WebView2 Runtime** (preinstalado en Windows 10/11).
- **Git** (`git` en el `PATH`).

## Cómo compilar, validar y ejecutar

> **Nota para Windows con rutas que contienen espacios**: si el directorio del repositorio tiene espacios en su ruta (por ejemplo `Nueva carpeta`) y compilas con MinGW (`windres`), define `CARGO_TARGET_DIR` en una ruta sin espacios antes de ejecutar `cargo`.

```powershell
# Opcional en Windows MinGW si la ruta del repo contiene espacios
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\pushbot-target"

# Formato, linter y pruebas del workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Ejecutar la aplicación Tauri en desarrollo
cargo run -p pushbot
```

## Plantilla de ingeniería del repositorio

El repositorio conserva además los bancos de contexto y habilidades originales (`AGENTS.md`, `context-bank/`, `skills-bank/`, `scripts/validate.py`). Para validar su integridad:

```powershell
python scripts/validate.py
```
