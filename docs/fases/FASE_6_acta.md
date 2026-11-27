# FASE 6 — Acta de cierre: Validador

## 1. Qué se hizo
- Se implementó `crates/pushbot-core/src/validator.rs` con:
  - `parse_and_validate_command`: lista permitida estricta (`cargo`, `npm`, `node`, `python`, `python3`, `pytest`, `ruff`), sin invocación de shell y rechazando operadores (`|`, `&`, `;`, `>`, `<`, `` ` ``, `$(`).
  - `run_validation_commands`: ejecución acotada al workspace con timeout (`tokio::time::timeout` + `kill_on_drop(true)`) y variables de entorno saneadas sin tokens.
  - `scan_for_secrets`: detección de tokens GitHub, claves LLM/OpenAI, AWS, Slack y llaves privadas PEM.
  - `execute_and_validate_phase`: hasta 2 reintentos de reparación con la IA; si persiste el error, revierte el workspace y deja la fase en estado `fallida` sin commit.

## 2. Archivos tocados
- `crates/pushbot-core/src/validator.rs`, `crates/pushbot-core/src/lib.rs`

## 3. Resultado de las pruebas
- `validator::tests::allowlist_blocks_disallowed_commands_and_shell_injection`: PASS.
- `validator::tests::detects_secret_patterns_without_false_positives_on_clean_code`: PASS.
- `validator::tests::validation_timeout_terminates_slow_command`: PASS.
- `validator::tests::retries_and_recovers_on_second_attempt_or_fails_cleanly`: PASS.

## 4. Decisiones tomadas
- En Windows `npm` se resuelve directamente a `npm.cmd` sin pasar por `cmd /C`.

## 5. Pendientes
- Ninguno.
