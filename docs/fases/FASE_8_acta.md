# FASE 8 — Acta de cierre: Programador en segundo plano y bandeja

## 1. Qué se hizo
- Se implementó `crates/pushbot-core/src/scheduler.rs` con sorteo diario de 1 a 3 ranuras distribuidas en el horario permitido, persistencia y recuperación desde SQLite (`runs`), garantía de no repetir ranuras ejecutadas, sin relleno ante fallos o ausencia de fases, soporte de pausa, ejecución manual y flujo completo de modo confirmación.
- En `src-tauri/src/app.rs` se integró:
  - Bucle en segundo plano con `tokio::time::interval`.
  - Icono en bandeja del sistema (`TrayIconBuilder`) con menú (`Ejecutar ahora`, `Pausar / Reanudar`, `Abrir panel`, `Salir`).
  - Minimización a bandeja al cerrar la ventana (`WindowEvent::CloseRequested`).
  - Plugins `tauri-plugin-notification` y `tauri-plugin-autostart`.

## 2. Archivos tocados
- `crates/pushbot-core/src/scheduler.rs`, `crates/pushbot-core/src/lib.rs`
- `src-tauri/Cargo.toml`, `src-tauri/src/app.rs`, `src-tauri/src/main.rs`, `src-tauri/src/commands.rs`

## 3. Resultado de las pruebas
- `scheduler::tests::generates_distributed_slots_within_window`: PASS.
- `scheduler::tests::recovers_today_run_and_never_repeats_executed_slots`: PASS.

## 4. Decisiones tomadas
- Se consolidó `src-tauri` como crate binario único (`main.rs`, `app.rs`, `commands.rs`) para que en Windows MinGW el ejecutable de tests reciba el manifiesto de `ComCtl32` v6 de `tauri-build` requerido por `tray-icon` y `tauri-plugin-notification`.

## 5. Pendientes
- Ninguno.
