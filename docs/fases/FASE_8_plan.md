# FASE 8 — Plan: Programador en segundo plano y bandeja

## 1. Objetivo
Implementar `scheduler.rs` para sortear entre 1 y 3 ranuras diarias dentro del horario permitido, ejecutar fases pendientes sin repetir ranuras ni rellenar días fallidos, recuperarse tras cierres de la app, e integrar bandeja del sistema (`TrayIcon`), cierre minimizado, `autostart` y notificaciones en Tauri v2.

## 2. Alcance
- `crates/pushbot-core/src/scheduler.rs`:
  - Sorteo diario (`1..=3` dentro de `[min, max]`) distribuido en `[allowed_start_hour, allowed_end_hour]`.
  - Persistencia en `runs` (`scheduled_slots`, `executed_slots`) para evitar duplicados y recuperarse si la app estuvo cerrada.
  - Orquestador de ejecución de fase (`run_next_phase_cycle`) con soporte de pausa, ejecución manual (`run_now`), `dry_run` y modo confirmación (pausa antes de commit/push con diff listo para aprobar/rechazar).
- `src-tauri`:
  - `TrayIconBuilder` con menú: Ejecutar ahora, Pausar/Reanudar, Abrir panel, Salir.
  - Cierre de ventana interceptado (`CloseRequested` -> `hide()`).
  - Plugins `tauri-plugin-notification` y `tauri-plugin-autostart`.

## 3. Archivos a crear o modificar
- `crates/pushbot-core/src/scheduler.rs`, `crates/pushbot-core/src/lib.rs`
- `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/capabilities/default.json`

## 4. Criterios de aceptación
- Tests unitarios del algoritmo de sorteo diario, no repetición de ranuras y recuperación tras reinicio.
- Compilación completa de bandeja, cierre minimizado, autostart y notificaciones.

## 5. Riesgos y mitigaciones
- Múltiples hilos accediendo al planificador y estado: proteger el estado compartido con `Arc<Mutex<...>>` / canales `tokio::sync` y evitar bloqueos prolongados en el hilo principal de UI.
