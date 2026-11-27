# FASE 6 — Plan: Validador

## 1. Objetivo
Implementar `validator.rs` para ejecutar comandos de validación de forma segura (lista permitida y timeout), escanear secretos antes de aceptar código generado y orquestar hasta 2 reintentos de corrección con el LLM si falla la validación.

## 2. Alcance
- `crates/pushbot-core/src/validator.rs`:
  - Lista permitida estricta: `cargo`, `npm`, `node`, `python`, `python3`, `pytest`, `ruff` (sin shell intermedio y rechazando metacaracteres de inyección).
  - Ejecución dentro del workspace con timeout configurable y entorno saneado (sin tokens).
  - Escáner de secretos (`scan_for_secrets`) para detectar tokens de GitHub, claves OpenAI/LLM, claves AWS y llaves privadas PEM.
  - Ciclo de ejecución + validación con hasta 2 reintentos de reparación ante error; si persiste el fallo, marca la fase como `fallida` y no realiza commit.

## 3. Archivos a crear o modificar
- `crates/pushbot-core/src/validator.rs`, `crates/pushbot-core/src/lib.rs`, `crates/pushbot-core/src/error.rs`

## 4. Criterios de aceptación
- Rechaza comandos fuera de lista permitida o con operadores de shell.
- Timeout termina comandos lentos.
- Escáner detecta patrones reales de tokens/claves.
- El ciclo de reintentos repara en intento 2 o marca `fallida` tras agotar los 2 reintentos.

## 5. Riesgos y mitigaciones
- En Windows `npm` suele invocarse como `npm.cmd`: se resuelve de forma segura sin usar `cmd /C` sobre strings arbitrarios, validando cada argumento por separado.
