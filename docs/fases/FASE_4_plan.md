# FASE 4 — Plan: Planificador

## 1. Objetivo
Implementar `planner.rs` para transformar una idea y un stack en un plan de 15 a 40 fases pequeñas, independientes y validables vía `LlmProvider`, persistiendo el resultado en `StateStore` y exponiendo el comando IPC `crear_proyecto`.

## 2. Alcance
- `crates/pushbot-core/src/planner.rs`:
  - Estructuras `CreateProjectInput`, `PlannedPhase`, `ProjectPlan`.
  - Validación estricta: `15..=40` fases, títulos/descripciones no vacías, comandos de validación permitidos.
  - Creación del proyecto y sus fases en SQLite e inicialización de la carpeta del workspace.
- `src-tauri/src/commands.rs`: comando IPC `crear_proyecto` y consulta `listar_proyectos` / `obtener_fases_proyecto`.

## 3. Archivos a crear o modificar
- `crates/pushbot-core/src/planner.rs`, `crates/pushbot-core/src/lib.rs`, `crates/pushbot-core/src/error.rs`
- `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`

## 4. Criterios de aceptación
- Rechaza planes fuera de rango (`<15` o `>40`) o con comandos fuera de la lista permitida.
- Tests con `LlmProvider` simulado.

## 5. Riesgos y mitigaciones
- La IA puede sugerir comandos de shell prohibidos en `comandos_validacion`: se validan desde el planificador contra la política del validador.
