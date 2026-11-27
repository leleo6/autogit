# FASE 3 — Plan: Estado (SQLite)

## 1. Objetivo
Implementar la capa de persistencia local en SQLite (`rusqlite` con feature `bundled`) con migraciones idempotentes y operaciones CRUD para proyectos, fases, ejecuciones diarias y bitácora de actividad.

## 2. Alcance
- `crates/pushbot-core/src/state.rs`:
  - Migraciones SQL para `projects(id, nombre, idea, repo_url, estado, ...)` , `phases(id, project_id, orden, titulo, descripcion, estado, intentos, commit_sha, ...)`, `runs(id, fecha, pushes_planeados, pushes_hechos, notas, ...)` y `activity_logs`.
  - `StateStore` seguro para concurrencia (`Mutex<Connection>`), métodos para crear proyecto, insertar fases, obtener siguiente fase pendiente, actualizar estados/intentos/`commit_sha`, gestionar `runs` y consultar historial.

## 3. Archivos a crear o modificar
- `Cargo.toml`, `crates/pushbot-core/Cargo.toml`
- `crates/pushbot-core/src/state.rs`, `crates/pushbot-core/src/error.rs`, `crates/pushbot-core/src/lib.rs`

## 4. Criterios de aceptación
- Migraciones idempotentes ejecutables en memoria y en disco.
- Consultas parametrizadas al 100% y pruebas unitarias cubriendo ciclo de vida completo.

## 5. Riesgos y mitigaciones
- Compilación de C (`sqlite3`) con MinGW en Windows: usar `rusqlite` `bundled` y verificar enlazado temprano.
