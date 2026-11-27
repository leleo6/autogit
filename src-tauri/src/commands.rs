use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use chrono::Local;
use pushbot_core::config::{save_config as persist_config, AppConfig};
use pushbot_core::llm::FreeLlmApi;
use pushbot_core::planner::{plan_and_create_project, CreateProjectInput};
use pushbot_core::scheduler::{CycleOutcome, PushBotEngine, SchedulerStatusSnapshot};
use pushbot_core::secrets::{secrets_status, SecretKey, SecretsStatus};
use pushbot_core::state::{ActivityRecord, PhaseRecord, PhaseStatus, ProjectRecord, RunRecord};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_notification::NotificationExt;

/// Shared application state managed by Tauri.
pub struct AppRuntimeState {
    pub data_dir: PathBuf,
    pub config_path: PathBuf,
    pub engine: Arc<PushBotEngine>,
}

/// Response returned by the `ping` smoke-test IPC command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingResponse {
    pub status: String,
    pub app_name: String,
    pub version: String,
    pub config_path: String,
}

/// Public configuration payload returned to the frontend (never includes secret strings).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSnapshot {
    pub config: AppConfig,
    pub secrets: SecretsStatus,
    pub config_path: String,
}

/// Project summary enriched with phase counts for the Proyectos UI view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub project: ProjectRecord,
    pub total_phases: usize,
    pub completed_phases: usize,
    pub failed_phases: usize,
}

/// Response returned after creating a new project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedProjectResponse {
    pub project: ProjectRecord,
    pub phases: Vec<PhaseRecord>,
}

/// Combined history payload for the Historial UI view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistorySnapshot {
    pub runs: Vec<RunRecord>,
    pub activity: Vec<ActivityRecord>,
}

/// Summary returned after triggering or approving a phase cycle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CycleActionResponse {
    pub kind: String,
    pub message: String,
    pub status: SchedulerStatusSnapshot,
}

/// Builds a deterministic [`PingResponse`] from runtime metadata.
pub fn build_ping_response(app_name: &str, config_path: &Path) -> PingResponse {
    PingResponse {
        status: "pong".to_string(),
        app_name: app_name.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        config_path: config_path.display().to_string(),
    }
}

/// Sends an OS notification and notifies the frontend listeners to refresh state.
pub fn notify_outcome(app: &AppHandle, outcome: &CycleOutcome) {
    let (title, body) = match outcome {
        CycleOutcome::NoPendingWork => return,
        CycleOutcome::AwaitingApproval(pending) => (
            "PushBot: confirmación requerida",
            format!(
                "Fase #{} de '{}' lista para revisar diff.",
                pending.phase_order, pending.project_name
            ),
        ),
        CycleOutcome::Committed {
            project_name,
            phase_title,
            commit_sha,
            push_outcome,
            ..
        } => {
            let short = &commit_sha[..commit_sha.len().min(7)];
            (
                "PushBot: fase completada",
                format!("{project_name} · {phase_title} ({short}, {push_outcome:?})"),
            )
        }
        CycleOutcome::PhaseFailed {
            phase_title, error, ..
        } => ("PushBot: fase fallida", format!("{phase_title}: {error}")),
    };

    let _ = app.notification().builder().title(title).body(&body).show();
    let _ = app.emit("pushbot:state-changed", ());
}

fn outcome_to_response(
    outcome: &CycleOutcome,
    status: SchedulerStatusSnapshot,
) -> CycleActionResponse {
    match outcome {
        CycleOutcome::NoPendingWork => CycleActionResponse {
            kind: "no_work".to_string(),
            message: "No hay fases pendientes en proyectos activos.".to_string(),
            status,
        },
        CycleOutcome::AwaitingApproval(p) => CycleActionResponse {
            kind: "awaiting_approval".to_string(),
            message: format!(
                "Fase #{} ({}) lista para aprobar o rechazar.",
                p.phase_order, p.phase_title
            ),
            status,
        },
        CycleOutcome::Committed {
            phase_title,
            commit_sha,
            push_outcome,
            ..
        } => {
            let short = &commit_sha[..commit_sha.len().min(7)];
            CycleActionResponse {
                kind: "committed".to_string(),
                message: format!("Commit {short} creado ({push_outcome:?}) para '{phase_title}'."),
                status,
            }
        }
        CycleOutcome::PhaseFailed {
            phase_title, error, ..
        } => CycleActionResponse {
            kind: "failed".to_string(),
            message: format!("Fase '{phase_title}' falló: {error}"),
            status,
        },
    }
}

/// Minimal IPC command to verify frontend-to-Rust communication.
#[tauri::command]
pub fn ping(state: State<'_, AppRuntimeState>) -> Result<PingResponse, String> {
    let cfg = state.engine.get_config().map_err(|e| e.to_string())?;
    Ok(build_ping_response(&cfg.app_name, &state.config_path))
}

/// Returns current configuration and secret presence booleans without exposing any secret values.
#[tauri::command]
pub fn get_config(state: State<'_, AppRuntimeState>) -> Result<ConfigSnapshot, String> {
    let config = state.engine.get_config().map_err(|e| e.to_string())?;
    let secrets = secrets_status(state.engine.secrets.as_ref()).map_err(|e| e.to_string())?;
    Ok(ConfigSnapshot {
        config,
        secrets,
        config_path: state.config_path.display().to_string(),
    })
}

/// Validates and persists configuration to `config.toml`, updating autostart and runtime config.
#[tauri::command]
pub fn save_config(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    config: AppConfig,
) -> Result<ConfigSnapshot, String> {
    persist_config(&state.data_dir, &config).map_err(|e| e.to_string())?;
    state
        .engine
        .set_config(config.clone())
        .map_err(|e| e.to_string())?;

    let autostart = app.autolaunch();
    if config.autostart {
        let _ = autostart.enable();
    } else {
        let _ = autostart.disable();
    }

    let secrets = secrets_status(state.engine.secrets.as_ref()).map_err(|e| e.to_string())?;
    let _ = app.emit("pushbot:state-changed", ());
    Ok(ConfigSnapshot {
        config,
        secrets,
        config_path: state.config_path.display().to_string(),
    })
}

/// Stores a secret in the OS keyring and returns only presence booleans.
#[tauri::command]
pub fn set_secret(
    state: State<'_, AppRuntimeState>,
    key: SecretKey,
    value: String,
) -> Result<SecretsStatus, String> {
    state
        .engine
        .secrets
        .set_secret(key, &value)
        .map_err(|e| e.to_string())?;
    secrets_status(state.engine.secrets.as_ref()).map_err(|e| e.to_string())
}

/// Deletes a secret from the OS keyring and returns updated presence booleans.
#[tauri::command]
pub fn delete_secret(
    state: State<'_, AppRuntimeState>,
    key: SecretKey,
) -> Result<SecretsStatus, String> {
    state
        .engine
        .secrets
        .delete_secret(key)
        .map_err(|e| e.to_string())?;
    secrets_status(state.engine.secrets.as_ref()).map_err(|e| e.to_string())
}

/// Returns current secret presence booleans.
#[tauri::command]
pub fn get_secrets_status(state: State<'_, AppRuntimeState>) -> Result<SecretsStatus, String> {
    secrets_status(state.engine.secrets.as_ref()).map_err(|e| e.to_string())
}

/// Returns today's scheduler status, slots, and pending confirmation diff if any.
#[tauri::command]
pub fn get_dashboard_state(
    state: State<'_, AppRuntimeState>,
) -> Result<SchedulerStatusSnapshot, String> {
    state
        .engine
        .status_snapshot(Local::now())
        .map_err(|e| e.to_string())
}

/// Pauses or resumes the background scheduler.
#[tauri::command]
pub fn toggle_pause(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    paused: Option<bool>,
) -> Result<SchedulerStatusSnapshot, String> {
    let current = state
        .engine
        .status_snapshot(Local::now())
        .map_err(|e| e.to_string())?;
    let target = paused.unwrap_or(!current.paused);
    state.engine.set_paused(target).map_err(|e| e.to_string())?;
    let _ = app.emit("pushbot:state-changed", ());
    state
        .engine
        .status_snapshot(Local::now())
        .map_err(|e| e.to_string())
}

/// Manually triggers execution of the next pending phase.
#[tauri::command]
pub async fn run_now(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
) -> Result<CycleActionResponse, String> {
    let outcome = state
        .engine
        .run_next_phase(None)
        .await
        .map_err(|e| e.to_string())?;
    notify_outcome(&app, &outcome);
    let status = state
        .engine
        .status_snapshot(Local::now())
        .map_err(|e| e.to_string())?;
    Ok(outcome_to_response(&outcome, status))
}

/// Approves the staged Confirmation Mode diff, committing and pushing it.
#[tauri::command]
pub async fn approve_pending_push(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
) -> Result<CycleActionResponse, String> {
    let outcome = state
        .engine
        .approve_pending()
        .await
        .map_err(|e| e.to_string())?;
    notify_outcome(&app, &outcome);
    let status = state
        .engine
        .status_snapshot(Local::now())
        .map_err(|e| e.to_string())?;
    Ok(outcome_to_response(&outcome, status))
}

/// Rejects the staged Confirmation Mode diff and rolls back uncommitted changes.
#[tauri::command]
pub fn reject_pending_push(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
) -> Result<SchedulerStatusSnapshot, String> {
    state.engine.reject_pending().map_err(|e| e.to_string())?;
    let _ = app.emit("pushbot:state-changed", ());
    state
        .engine
        .status_snapshot(Local::now())
        .map_err(|e| e.to_string())
}

/// Plans a new project into 15-40 incremental phases via the LLM and saves it to SQLite.
#[tauri::command]
pub async fn crear_proyecto(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    nombre: String,
    idea: String,
    stack: String,
    repo_url: Option<String>,
) -> Result<CreatedProjectResponse, String> {
    let cfg = state.engine.get_config().map_err(|e| e.to_string())?;
    let api_key = state
        .engine
        .secrets
        .get_secret(SecretKey::FreeLlmApiKey)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Configura primero la clave de FreeLLMAPI en Configuración.".to_string())?;

    let llm = FreeLlmApi::new(
        &cfg.base_url,
        &cfg.model,
        api_key.expose(),
        Duration::from_secs(90),
    )
    .map_err(|e| e.to_string())?;

    let projects_root = cfg.resolved_projects_dir(&state.data_dir);
    let (project, phases) = plan_and_create_project(
        &state.engine.state,
        &llm,
        &projects_root,
        CreateProjectInput {
            nombre,
            idea,
            stack,
            repo_url: repo_url.filter(|u| !u.trim().is_empty()),
        },
        &cfg.github_user,
        &cfg.github_email,
    )
    .await
    .map_err(|e| e.to_string())?;

    let _ = app.emit("pushbot:state-changed", ());
    Ok(CreatedProjectResponse { project, phases })
}

/// Lists all projects along with phase completion counts.
#[tauri::command]
pub fn listar_proyectos(state: State<'_, AppRuntimeState>) -> Result<Vec<ProjectSummary>, String> {
    let projects = state
        .engine
        .state
        .list_projects()
        .map_err(|e| e.to_string())?;

    let mut summaries = Vec::with_capacity(projects.len());
    for project in projects {
        let phases = state
            .engine
            .state
            .list_phases_for_project(project.id)
            .map_err(|e| e.to_string())?;
        let total_phases = phases.len();
        let completed_phases = phases
            .iter()
            .filter(|p| p.estado == PhaseStatus::Completada)
            .count();
        let failed_phases = phases
            .iter()
            .filter(|p| p.estado == PhaseStatus::Fallida)
            .count();
        summaries.push(ProjectSummary {
            project,
            total_phases,
            completed_phases,
            failed_phases,
        });
    }

    Ok(summaries)
}

/// Lists all phases belonging to `project_id`.
#[tauri::command]
pub fn obtener_fases_proyecto(
    state: State<'_, AppRuntimeState>,
    project_id: i64,
) -> Result<Vec<PhaseRecord>, String> {
    state
        .engine
        .state
        .list_phases_for_project(project_id)
        .map_err(|e| e.to_string())
}

/// Returns recent daily runs and activity/commit logs.
#[tauri::command]
pub fn obtener_historial(state: State<'_, AppRuntimeState>) -> Result<HistorySnapshot, String> {
    let runs = state
        .engine
        .state
        .list_runs(30)
        .map_err(|e| e.to_string())?;
    let activity = state
        .engine
        .state
        .list_activity(100)
        .map_err(|e| e.to_string())?;
    Ok(HistorySnapshot { runs, activity })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn build_ping_response_returns_pong_and_metadata() {
        let path = PathBuf::from("/tmp/pushbot/config.toml");
        let resp = build_ping_response("PushBot", &path);

        assert_eq!(resp.status, "pong");
        assert_eq!(resp.app_name, "PushBot");
        assert_eq!(resp.version, env!("CARGO_PKG_VERSION"));
        assert!(resp.config_path.contains("config.toml"));
    }
}
