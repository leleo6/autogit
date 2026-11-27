# FASE 1 — Acta de cierre: Secretos y configuración

## 1. Qué se hizo
- Se implementó `crates/pushbot-core/src/secrets.rs` con el trait `SecretStore`, `KeyringSecretStore` (basado en `keyring` v3), `MemorySecretStore` para pruebas, `SecretKey` (`GitHubToken`, `FreeLlmApiKey`), `SecretValue` (con `Debug` redactado) y `SecretsStatus`.
- Se amplió `crates/pushbot-core/src/config.rs` con `base_url`, `model`, `github_user`, `github_email`, `min_pushes_per_day`, `max_pushes_per_day`, `allowed_start_hour`, `allowed_end_hour`, `confirmation_mode`, `dry_run`, `autostart`, `projects_dir` y `max_commit_bytes`, junto a `AppConfig::validate()`.
- Se añadieron los comandos IPC `get_config`, `save_config`, `set_secret`, `delete_secret` y `get_secrets_status` en `src-tauri/src/commands.rs`, sin exponer nunca valores de secretos al frontend.

## 2. Archivos tocados
- `Cargo.toml`, `crates/pushbot-core/Cargo.toml`
- `crates/pushbot-core/src/secrets.rs`, `crates/pushbot-core/src/config.rs`, `crates/pushbot-core/src/error.rs`
- `src-tauri/src/commands.rs`, `src-tauri/src/app.rs`

## 3. Resultado de las pruebas
- `secrets::tests::memory_secret_store_lifecycle_and_redaction`: PASS.
- `secrets::tests::rejects_empty_secret_values`: PASS.
- `config::tests::creates_default_config_when_missing_and_reloads_it`, `saves_and_reads_custom_config_values`, `rejects_invalid_push_ranges_and_hours`: PASS.

## 4. Decisiones tomadas
- Se definió el trait `SecretStore` para desacoplar el llavero real del sistema operativo en pruebas automatizadas.

## 5. Pendientes
- Ninguno; cubierto en las fases siguientes.
