# FASE 1 — Plan: Secretos y configuración

## 1. Objetivo
Implementar almacenamiento seguro de secretos en el llavero del sistema (`keyring`) y ampliar `config.rs` con todos los parámetros operativos de PushBot, exponiendo comandos IPC que nunca envíen secretos al frontend.

## 2. Alcance
- `crates/pushbot-core/src/secrets.rs`: trait `SecretStore` + implementación `KeyringSecretStore` y `MemorySecretStore` (para tests) gestionando `github_token` y `freellmapi_key`.
- `crates/pushbot-core/src/config.rs`: `base_url`, `model`, `github_user`, `github_email`, `min_pushes_per_day` (1..=3), `max_pushes_per_day` (1..=3), `allowed_start_hour`, `allowed_end_hour`, `confirmation_mode`, `dry_run`, `autostart`, `max_commit_bytes`, con validación estricta.
- `src-tauri/src/commands.rs`: comandos IPC `get_config`, `save_config`, `set_secret`, `delete_secret`, `get_secrets_status` devolviendo únicamente banderas booleanas de presencia.

## 3. Archivos a crear o modificar
- `Cargo.toml`, `crates/pushbot-core/Cargo.toml`
- `crates/pushbot-core/src/secrets.rs`, `crates/pushbot-core/src/config.rs`, `crates/pushbot-core/src/error.rs`, `crates/pushbot-core/src/lib.rs`
- `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`

## 4. Criterios de aceptación
- Los secretos no aparecen en `config.toml`, en logs ni en respuestas IPC.
- Se validan rangos de pushes (`1..=3`) y horarios (`0..=23`, `start < end`).
- Pruebas unitarias de `config` y `secrets` pasando.

## 5. Riesgos y mitigaciones
- El llavero del SO puede variar en entornos headless/CI: se abstrae detrás del trait `SecretStore` para aislar pruebas unitarias sin tocar el llavero real.
