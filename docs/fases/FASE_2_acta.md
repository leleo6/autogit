# FASE 2 — Acta de cierre: Cliente LLM

## 1. Qué se hizo
- Se implementó `crates/pushbot-core/src/llm.rs` con el trait `LlmProvider` (`Send + Sync`) y `FreeLlmApi` usando `reqwest` con `rustls-tls`.
- Se incorporó timeout configurable, reintentos con backoff exponencial, manejo de `429 Too Many Requests` (respetando `Retry-After`) y errores `5xx`/red.
- Se implementó `generate_json<T>` con limpieza de cercos Markdown (```` ```json ````), deserialización con `serde_json` y reintento enviando el error de formato al modelo.

## 2. Archivos tocados
- `crates/pushbot-core/src/llm.rs`, `crates/pushbot-core/src/error.rs`, `crates/pushbot-core/src/lib.rs`

## 3. Resultado de las pruebas
- `llm::tests::retries_on_429_and_parses_json_response`: PASS (servidor HTTP local simulado).
- `llm::tests::generate_json_retries_when_llm_outputs_invalid_json`: PASS.
- `llm::tests::fails_after_exhausting_retries_on_500`: PASS.

## 4. Decisiones tomadas
- Se utilizó `rustls-tls` para evitar dependencias de OpenSSL en Windows MinGW.

## 5. Pendientes
- Ninguno.
