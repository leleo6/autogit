pub mod commands;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::Local;
use commands::{notify_outcome, AppRuntimeState};
use pushbot_core::config::{config_file_path, default_app_data_dir, load_or_create_config};
use pushbot_core::init_tracing;
use pushbot_core::scheduler::PushBotEngine;
use pushbot_core::secrets::KeyringSecretStore;
use pushbot_core::state::StateStore;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tracing::{error, info, warn};

const SCHEDULER_POLL_INTERVAL_SECS: u64 = 30;

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

/// Starts the PushBot Tauri v2 desktop application with background scheduler and system tray.
pub fn run() {
    init_tracing("info");
    info!("Starting PushBot desktop application");

    let quitting = Arc::new(AtomicBool::new(false));
    let quitting_for_window = Arc::clone(&quitting);
    let quitting_for_menu = Arc::clone(&quitting);

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .setup(move |app| {
            let data_dir = match app.path().app_data_dir() {
                Ok(dir) => dir,
                Err(_) => default_app_data_dir()?,
            };

            let cfg = load_or_create_config(&data_dir)?;
            let cfg_path = config_file_path(&data_dir);
            let db_path = data_dir.join("pushbot.db");
            let state_store = Arc::new(StateStore::open(&db_path)?);
            let secret_store = Arc::new(KeyringSecretStore::default());
            let engine = Arc::new(PushBotEngine::new(state_store, secret_store, cfg.clone()));

            if cfg.autostart {
                let _ = app.autolaunch().enable();
            }

            info!(
                config_path = %cfg_path.display(),
                db_path = %db_path.display(),
                "PushBot runtime initialized"
            );

            app.manage(AppRuntimeState {
                data_dir,
                config_path: cfg_path,
                engine: Arc::clone(&engine),
            });

            // Configure system tray menu.
            let run_now_item =
                MenuItem::with_id(app, "run_now", "Ejecutar ahora", true, None::<&str>)?;
            let pause_item =
                MenuItem::with_id(app, "toggle_pause", "Pausar / Reanudar", true, None::<&str>)?;
            let open_item =
                MenuItem::with_id(app, "open_panel", "Abrir panel", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu =
                Menu::with_items(app, &[&run_now_item, &pause_item, &open_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("PushBot")
                .show_menu_on_left_click(false)
                .on_menu_event(move |app_handle, event| match event.id.as_ref() {
                    "open_panel" => show_main_window(app_handle),
                    "toggle_pause" => {
                        let state = app_handle.state::<AppRuntimeState>();
                        if let Ok(snap) = state.engine.status_snapshot(Local::now()) {
                            let _ = state.engine.set_paused(!snap.paused);
                            let _ = app_handle.emit("pushbot:state-changed", ());
                        }
                    }
                    "run_now" => {
                        let handle = app_handle.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = handle.state::<AppRuntimeState>();
                            match state.engine.run_next_phase(None).await {
                                Ok(outcome) => notify_outcome(&handle, &outcome),
                                Err(err) => warn!(error = %err, "Manual tray run failed"),
                            }
                        });
                    }
                    "quit" => {
                        quitting_for_menu.store(true, Ordering::SeqCst);
                        app_handle.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder.build(app)?;

            // Spawn background daily scheduler loop.
            let bg_handle = app.handle().clone();
            let bg_engine = Arc::clone(&engine);
            tauri::async_runtime::spawn(async move {
                let mut interval =
                    tokio::time::interval(Duration::from_secs(SCHEDULER_POLL_INTERVAL_SECS));
                loop {
                    interval.tick().await;
                    match bg_engine.tick(Local::now()).await {
                        Ok(Some(outcome)) => notify_outcome(&bg_handle, &outcome),
                        Ok(None) => {}
                        Err(err) => warn!(error = %err, "Background scheduler tick failed"),
                    }
                }
            });

            Ok(())
        })
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if !quitting_for_window.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::get_config,
            commands::save_config,
            commands::set_secret,
            commands::delete_secret,
            commands::get_secrets_status,
            commands::get_dashboard_state,
            commands::toggle_pause,
            commands::run_now,
            commands::approve_pending_push,
            commands::reject_pending_push,
            commands::crear_proyecto,
            commands::listar_proyectos,
            commands::obtener_fases_proyecto,
            commands::obtener_historial
        ]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        error!(error = %err, "PushBot Tauri runtime exited with error");
    }
}
