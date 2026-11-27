# FASE 5 — Plan: Ejecutor

## 1. Objetivo
Implementar `executor.rs` para tomar una fase pendiente, construir contexto controlado del workspace (árbol y archivos relevantes), solicitar código en JSON estricto al LLM y escribir los archivos validando rutas seguras.

## 2. Alcance
- `crates/pushbot-core/src/executor.rs`:
  - Construcción de árbol de archivos y extracto acotado de archivos relevantes (ignorando `.git`, `target`, `node_modules`, `.venv`).
  - Esquema JSON `{"archivos":[{"ruta","contenido"}],"mensaje_commit"}`.
  - Validación de rutas: sin path traversal (`..`), sin rutas absolutas ni prefijos de unidad, sin salir del workspace, prohibido escribir en `.git/`, y límite de tamaño por commit.

## 3. Archivos a crear o modificar
- `crates/pushbot-core/src/executor.rs`, `crates/pushbot-core/src/lib.rs`, `crates/pushbot-core/src/error.rs`

## 4. Criterios de aceptación
- Bloquea intentos de path traversal, rutas absolutas y escritura en `.git/`.
- Escribe correctamente archivos válidos dentro del workspace en pruebas unitarias.

## 5. Riesgos y mitigaciones
- Proyectos grandes pueden exceder el contexto del LLM: se impone un presupuesto de bytes por archivo y total al construir el prompt.
