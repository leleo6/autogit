# FASE 2 — Plan: Cliente LLM

## 1. Objetivo
Desacoplar el acceso a modelos de lenguaje detrás del trait `LlmProvider` e implementar `FreeLlmApi` sobre `reqwest` (`rustls`) con timeout, reintentos con backoff exponencial, manejo de HTTP 429/red y `generate_json<T>`.

## 2. Alcance
- `crates/pushbot-core/src/llm.rs`:
  - `ChatMessage`, `LlmRequest`, `LlmProvider` (`Send + Sync`).
  - `FreeLlmApi` apuntando a `{base_url}/chat/completions` con autenticación Bearer, timeout configurable y backoff exponencial ante `429`, `5xx` y errores de transporte.
  - Método `generate_json<T: DeserializeOwned>` que extrae/valida JSON estricto, deserializa con `serde_json` y reintenta si la respuesta no es JSON válido.
- Pruebas contra un servidor HTTP local simulado (`tokio::net::TcpListener`).

## 3. Archivos a crear o modificar
- `Cargo.toml`, `crates/pushbot-core/Cargo.toml`
- `crates/pushbot-core/src/llm.rs`, `crates/pushbot-core/src/error.rs`, `crates/pushbot-core/src/lib.rs`

## 4. Criterios de aceptación
- `FreeLlmApi` maneja 200 OK, 429 con reintento, JSON envuelto/inválido con reintento y errores de red sin `unwrap()`.
- Todas las pruebas corren offline contra servidor simulado.

## 5. Riesgos y mitigaciones
- Respuestas LLM con bloques Markdown ```` ```json ````: se limpia el envoltorio de forma segura antes de deserializar y se reintenta si sigue siendo inválido.
