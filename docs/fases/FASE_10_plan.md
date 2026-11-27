# FASE 10 — Plan: Cierre, seguridad y empaquetado

## 1. Objetivo
Consolidar pruebas de integración end-to-end (con LLM y GitHub simulados + Git real), reforzar el límite de tamaño por commit, auditar permisos en `capabilities/` y CSP estricta, completar la documentación final, compilar con `cargo tauri build` y generar `pushbot.zip` en la raíz.

## 2. Alcance
- Límite de tamaño por commit validado en ejecutor y git (`max_commit_bytes`).
- `crates/pushbot-core/tests/integration_e2e.rs`: prueba integral desde planificación hasta push a repo `bare` local con reintento de reparación y verificación de secretos.
- Auditoría de `src-tauri/capabilities/default.json` (permisos mínimos) y `src-tauri/tauri.conf.json` (CSP estricta).
- `README.md` final con requisitos, `cargo tauri build`, uso, límites, seguridad y nota de transparencia sobre el uso de IA.
- Compilación `cargo tauri build` y empaquetado `pushbot.zip` (sin `target/`, `node_modules/`, `projects/`, `.git/` ni secretos).

## 3. Archivos a crear o modificar
- `crates/pushbot-core/tests/integration_e2e.rs`
- `src-tauri/capabilities/default.json`, `src-tauri/tauri.conf.json`
- `README.md`, `docs/fases/FASE_10_acta.md`, `pushbot.zip`

## 4. Criterios de aceptación
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` y `cargo tauri build` exitosos.
- `pushbot.zip` limpio y verificado.

## 5. Riesgos y mitigaciones
- Generación de instaladores NSIS/WiX en `cargo tauri build` si faltan herramientas externas: en Windows se compilará con `--no-bundle` si NSIS/WiX no están instalados o se instalará/verificará el soporte disponible reportando con exactitud lo generado.
