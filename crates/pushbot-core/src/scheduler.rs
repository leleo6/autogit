use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, Local};
use rand::Rng;
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

use crate::config::AppConfig;
use crate::error::{PushBotError, Result};
use crate::git::{self, DiffPreview, PushOutcome};
use crate::github::{GitHubClient, DEFAULT_GITHUB_API_URL};
use crate::llm::{FreeLlmApi, LlmProvider};
use crate::planner::slugify_project_name;
use crate::secrets::{SecretKey, SecretStore};
use crate::state::{PhaseStatus, ProjectStatus, RunRecord, StateStore};
use crate::validator;

const CO_AUTHOR_TRAILER: &str = "PushBot AI <pushbot@users.noreply.github.com>";
const VALIDATION_TIMEOUT_SECS: u64 = 120;
const LLM_TIMEOUT_SECS: u64 = 90;

/// Pending phase diff awaiting user approval when `confirmation_mode` is enabled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingApproval {
    pub project_id: i64,
    pub project_name: String,
    pub phase_id: i64,
    pub phase_order: i64,
    pub phase_title: String,
    pub commit_message: String,
    pub validation_summary: String,
    pub diff: DiffPreview,
    pub attempts_used: i64,
    pub scheduled_slot: Option<String>,
}

/// Snapshot of scheduler status exposed to the UI Panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerStatusSnapshot {
    pub fecha: String,
    pub pushes_planeados: i64,
    pub pushes_hechos: i64,
    pub scheduled_slots: Vec<String>,
    pub executed_slots: Vec<String>,
    pub next_slot: Option<String>,
    pub paused: bool,
    pub running: bool,
    pub confirmation_mode: bool,
    pub dry_run: bool,
    pub pending_approval: Option<PendingApproval>,
}

/// Result of executing one phase cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CycleOutcome {
    NoPendingWork,
    AwaitingApproval(PendingApproval),
    Committed {
        project_id: i64,
        project_name: String,
        phase_id: i64,
        phase_title: String,
        commit_sha: String,
        push_outcome: PushOutcome,
    },
    PhaseFailed {
        project_id: i64,
        phase_id: i64,
        phase_title: String,
        error: String,
    },
}

/// Generates between `min_pushes` and `max_pushes` sorted, distributed `HH:MM` slots inside `[start_hour, end_hour)`.
pub fn generate_daily_slots<R: Rng + ?Sized>(
    min_pushes: u8,
    max_pushes: u8,
    start_hour: u8,
    end_hour: u8,
    rng: &mut R,
) -> Result<(u8, Vec<String>)> {
    if min_pushes == 0 || max_pushes > 3 || min_pushes > max_pushes {
        return Err(PushBotError::ConfigValidation(
            "daily pushes must be within 1..=3".to_string(),
        ));
    }
    if start_hour >= end_hour || end_hour > 23 {
        return Err(PushBotError::ConfigValidation(
            "invalid scheduling hour window".to_string(),
        ));
    }

    let count = rng.gen_range(min_pushes..=max_pushes);
    let window_start = u32::from(start_hour) * 60;
    let window_end = u32::from(end_hour) * 60;
    let total_minutes = window_end - window_start;
    let bucket_size = (total_minutes / u32::from(count)).max(1);

    let mut minutes_list = Vec::with_capacity(usize::from(count));
    for idx in 0..u32::from(count) {
        let bucket_start = window_start + idx * bucket_size;
        let bucket_end = if idx + 1 == u32::from(count) {
            window_end
        } else {
            (bucket_start + bucket_size).min(window_end)
        };
        let mut chosen = if bucket_end > bucket_start {
            rng.gen_range(bucket_start..bucket_end)
        } else {
            bucket_start
        };
        while minutes_list.contains(&chosen) && chosen + 1 < window_end {
            chosen += 1;
        }
        minutes_list.push(chosen);
    }

    minutes_list.sort_unstable();
    let slots = minutes_list
        .into_iter()
        .map(|mins| format!("{:02}:{:02}", mins / 60, mins % 60))
        .collect();

    Ok((count, slots))
}

/// Recovers today's existing `runs` record or creates a newly randomized schedule for `now`.
pub fn ensure_today_run(
    state: &StateStore,
    config: &AppConfig,
    now: DateTime<Local>,
) -> Result<RunRecord> {
    let fecha = now.format("%Y-%m-%d").to_string();
    let mut rng = rand::thread_rng();
    let (target, slots) = generate_daily_slots(
        config.min_pushes_per_day,
        config.max_pushes_per_day,
        config.allowed_start_hour,
        config.allowed_end_hour,
        &mut rng,
    )?;
    state.get_or_create_run(&fecha, i64::from(target), &slots)
}

/// Returns the earliest unexecuted scheduled slot whose `HH:MM` has already arrived.
pub fn next_due_slot(run: &RunRecord, now_hhmm: &str) -> Option<String> {
    if run.pushes_hechos >= run.pushes_planeados {
        return None;
    }
    run.scheduled_slots
        .iter()
        .find(|slot| {
            slot.as_str() <= now_hhmm && !run.executed_slots.iter().any(|done| done == *slot)
        })
        .cloned()
}

/// Returns the next unexecuted slot for display in the Panel UI.
pub fn next_upcoming_slot(run: &RunRecord) -> Option<String> {
    if run.pushes_hechos >= run.pushes_planeados {
        return None;
    }
    run.scheduled_slots
        .iter()
        .find(|slot| !run.executed_slots.iter().any(|done| done == *slot))
        .cloned()
}

/// Shared runtime coordination state for manual runs, pause control, and Confirmation Mode.
#[derive(Debug, Default)]
pub struct SchedulerRuntime {
    pub paused: bool,
    pub running: bool,
    pub pending_approval: Option<PendingApproval>,
}

/// High-level PushBot engine executing phases, GitHub sync, commits, pushes, and approval workflows.
pub struct PushBotEngine {
    pub state: Arc<StateStore>,
    pub secrets: Arc<dyn SecretStore>,
    pub config: Mutex<AppConfig>,
    pub runtime: Mutex<SchedulerRuntime>,
    pub github_api_base: String,
    pub llm_override: Option<Arc<dyn LlmProvider>>,
}

impl PushBotEngine {
    /// Creates a new engine wired to production `FreeLlmApi` and `DEFAULT_GITHUB_API_URL`.
    pub fn new(state: Arc<StateStore>, secrets: Arc<dyn SecretStore>, config: AppConfig) -> Self {
        Self {
            state,
            secrets,
            config: Mutex::new(config),
            runtime: Mutex::new(SchedulerRuntime::default()),
            github_api_base: DEFAULT_GITHUB_API_URL.to_string(),
            llm_override: None,
        }
    }

    /// Overrides GitHub API base URL and LLM provider (used in E2E integration tests).
    pub fn with_test_backends(
        mut self,
        github_api_base: impl Into<String>,
        llm: Arc<dyn LlmProvider>,
    ) -> Self {
        self.github_api_base = github_api_base.into();
        self.llm_override = Some(llm);
        self
    }

    /// Replaces the active in-memory config after saving to disk.
    pub fn set_config(&self, new_cfg: AppConfig) -> Result<()> {
        let mut guard = self
            .config
            .lock()
            .map_err(|_| PushBotError::Scheduler("config mutex poisoned".to_string()))?;
        *guard = new_cfg;
        Ok(())
    }

    /// Returns a cloned copy of the active config.
    pub fn get_config(&self) -> Result<AppConfig> {
        let guard = self
            .config
            .lock()
            .map_err(|_| PushBotError::Scheduler("config mutex poisoned".to_string()))?;
        Ok(guard.clone())
    }

    /// Toggles or sets paused state and returns the new `paused` value.
    pub fn set_paused(&self, paused: bool) -> Result<bool> {
        let mut rt = self
            .runtime
            .lock()
            .map_err(|_| PushBotError::Scheduler("runtime mutex poisoned".to_string()))?;
        rt.paused = paused;
        Ok(rt.paused)
    }

    /// Returns a UI-ready snapshot of today's schedule, progress, and any pending approval.
    pub fn status_snapshot(&self, now: DateTime<Local>) -> Result<SchedulerStatusSnapshot> {
        let cfg = self.get_config()?;
        let run = ensure_today_run(&self.state, &cfg, now)?;
        let rt = self
            .runtime
            .lock()
            .map_err(|_| PushBotError::Scheduler("runtime mutex poisoned".to_string()))?;
        Ok(SchedulerStatusSnapshot {
            fecha: run.fecha.clone(),
            pushes_planeados: run.pushes_planeados,
            pushes_hechos: run.pushes_hechos,
            scheduled_slots: run.scheduled_slots.clone(),
            executed_slots: run.executed_slots.clone(),
            next_slot: next_upcoming_slot(&run),
            paused: rt.paused,
            running: rt.running,
            confirmation_mode: cfg.confirmation_mode,
            dry_run: cfg.dry_run,
            pending_approval: rt.pending_approval.clone(),
        })
    }

    fn build_llm(&self, cfg: &AppConfig) -> Result<Arc<dyn LlmProvider>> {
        if let Some(custom) = &self.llm_override {
            return Ok(Arc::clone(custom));
        }
        let key = self
            .secrets
            .get_secret(SecretKey::FreeLlmApiKey)?
            .ok_or_else(|| {
                PushBotError::MissingSecret(
                    "FreeLLMAPI key is not configured in the keyring".to_string(),
                )
            })?;
        let client = FreeLlmApi::new(
            &cfg.base_url,
            &cfg.model,
            key.expose(),
            Duration::from_secs(LLM_TIMEOUT_SECS),
        )?;
        Ok(Arc::new(client))
    }

    /// Runs the next pending phase across active projects, validating and committing/pushing (or staging approval).
    pub async fn run_next_phase(&self, scheduled_slot: Option<String>) -> Result<CycleOutcome> {
        {
            let mut rt = self
                .runtime
                .lock()
                .map_err(|_| PushBotError::Scheduler("runtime mutex poisoned".to_string()))?;
            if rt.running {
                return Err(PushBotError::Scheduler(
                    "a phase execution is already in progress".to_string(),
                ));
            }
            if rt.pending_approval.is_some() {
                return Err(PushBotError::Scheduler(
                    "an executed phase is awaiting manual confirmation".to_string(),
                ));
            }
            rt.running = true;
        }

        let res = self.execute_cycle_inner(scheduled_slot).await;

        if let Ok(mut rt) = self.runtime.lock() {
            rt.running = false;
        }
        res
    }

    async fn execute_cycle_inner(&self, scheduled_slot: Option<String>) -> Result<CycleOutcome> {
        let cfg = self.get_config()?;
        let Some((project, phase)) = self.state.next_pending_phase()? else {
            return Ok(CycleOutcome::NoPendingWork);
        };

        let llm = self.build_llm(&cfg)?;
        self.state
            .update_phase_state(phase.id, PhaseStatus::EnProgreso, 0, None, None)?;

        let validation_res = validator::execute_and_validate_phase(
            llm.as_ref(),
            &project,
            &phase,
            Duration::from_secs(VALIDATION_TIMEOUT_SECS),
            cfg.max_commit_bytes,
        )
        .await;

        match validation_res {
            Err(err) => {
                let err_msg = err.to_string();
                warn!(
                    project_id = project.id,
                    phase_id = phase.id,
                    error = %err_msg,
                    "Phase failed after repair retries"
                );
                self.state.update_phase_state(
                    phase.id,
                    PhaseStatus::Fallida,
                    3,
                    None,
                    Some(&err_msg),
                )?;
                let _ = self.state.record_activity(
                    Some(project.id),
                    Some(phase.id),
                    "error",
                    None,
                    None,
                    Some(&err_msg),
                );
                if let Some(slot) = scheduled_slot.as_deref() {
                    let today = Local::now().format("%Y-%m-%d").to_string();
                    let _ = self.state.record_run_slot(
                        &today,
                        slot,
                        false,
                        &format!("Phase #{} failed: {}", phase.orden, phase.titulo),
                    );
                }
                Ok(CycleOutcome::PhaseFailed {
                    project_id: project.id,
                    phase_id: phase.id,
                    phase_title: phase.titulo,
                    error: err_msg,
                })
            }
            Ok(validated) => {
                let workspace = Path::new(&project.workspace_path);
                let formatted_msg = git::format_conventional_commit(
                    &validated.output.mensaje_commit,
                    phase.orden,
                    CO_AUTHOR_TRAILER,
                );
                let diff = git::diff_preview(workspace)?;

                if cfg.confirmation_mode {
                    let pending = PendingApproval {
                        project_id: project.id,
                        project_name: project.nombre.clone(),
                        phase_id: phase.id,
                        phase_order: phase.orden,
                        phase_title: phase.titulo.clone(),
                        commit_message: formatted_msg,
                        validation_summary: validated.validation_summary,
                        diff,
                        attempts_used: validated.attempts_used,
                        scheduled_slot,
                    };
                    self.state.update_phase_state(
                        phase.id,
                        PhaseStatus::EsperandoAprobacion,
                        validated.attempts_used,
                        None,
                        None,
                    )?;
                    let mut rt = self.runtime.lock().map_err(|_| {
                        PushBotError::Scheduler("runtime mutex poisoned".to_string())
                    })?;
                    rt.pending_approval = Some(pending.clone());
                    info!(phase_id = phase.id, "Phase awaiting manual confirmation");
                    return Ok(CycleOutcome::AwaitingApproval(pending));
                }

                self.commit_and_push_phase(
                    &cfg,
                    &project,
                    phase.id,
                    &phase.titulo,
                    &formatted_msg,
                    validated.attempts_used,
                    scheduled_slot.as_deref(),
                )
                .await
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn commit_and_push_phase(
        &self,
        cfg: &AppConfig,
        project: &crate::state::ProjectRecord,
        phase_id: i64,
        phase_title: &str,
        commit_message: &str,
        attempts_used: i64,
        scheduled_slot: Option<&str>,
    ) -> Result<CycleOutcome> {
        let workspace = Path::new(&project.workspace_path);
        git::init_repo(workspace, &cfg.github_user, &cfg.github_email)?;

        let sha = git::commit_changes(workspace, commit_message, cfg.max_commit_bytes)?;

        let github_token = self
            .secrets
            .get_secret(SecretKey::GitHubToken)?
            .map(|s| s.expose().to_string());

        let remote_url = if let Some(existing) = &project.repo_url {
            existing.clone()
        } else if cfg.dry_run {
            format!(
                "https://github.com/{}/{}.git",
                if cfg.github_user.is_empty() {
                    "dry-run"
                } else {
                    cfg.github_user.as_str()
                },
                slugify_project_name(&project.nombre)
            )
        } else {
            let token = github_token.as_deref().ok_or_else(|| {
                PushBotError::MissingSecret(
                    "GITHUB_TOKEN is required to create/push remote repositories".to_string(),
                )
            })?;
            if cfg.github_user.trim().is_empty() {
                return Err(PushBotError::ConfigValidation(
                    "github_user must be configured before pushing".to_string(),
                ));
            }
            let gh = GitHubClient::new(&self.github_api_base, token, Duration::from_secs(30))?;
            let slug = slugify_project_name(&project.nombre);
            let info = gh
                .ensure_repo_exists(&cfg.github_user, &slug, &project.idea, false)
                .await?;
            self.state.update_project_repo_and_status(
                project.id,
                Some(&info.clone_url),
                ProjectStatus::Activo,
            )?;
            info.clone_url
        };

        let push_outcome =
            git::push_changes(workspace, &remote_url, github_token.as_deref(), cfg.dry_run)?;

        self.state.update_phase_state(
            phase_id,
            PhaseStatus::Completada,
            attempts_used,
            Some(&sha),
            None,
        )?;
        let _ = self.state.refresh_project_completion(project.id)?;
        let _ = self.state.record_activity(
            Some(project.id),
            Some(phase_id),
            "info",
            Some(&sha),
            Some(commit_message),
            None,
        );

        let today = Local::now().format("%Y-%m-%d").to_string();
        let slot_label = scheduled_slot.unwrap_or("manual");
        let _ = self.state.record_run_slot(
            &today,
            slot_label,
            true,
            &format!("{} ({})", phase_title, &sha[..sha.len().min(7)]),
        );

        Ok(CycleOutcome::Committed {
            project_id: project.id,
            project_name: project.nombre.clone(),
            phase_id,
            phase_title: phase_title.to_string(),
            commit_sha: sha,
            push_outcome,
        })
    }

    /// Approves the currently staged Confirmation Mode diff, committing and pushing it.
    pub async fn approve_pending(&self) -> Result<CycleOutcome> {
        let pending = {
            let mut rt = self
                .runtime
                .lock()
                .map_err(|_| PushBotError::Scheduler("runtime mutex poisoned".to_string()))?;
            rt.pending_approval.take().ok_or_else(|| {
                PushBotError::Scheduler("no pending approval to approve".to_string())
            })?
        };

        let cfg = self.get_config()?;
        let project = self
            .state
            .get_project(pending.project_id)?
            .ok_or_else(|| PushBotError::Scheduler("pending project missing".to_string()))?;

        match self
            .commit_and_push_phase(
                &cfg,
                &project,
                pending.phase_id,
                &pending.phase_title,
                &pending.commit_message,
                0,
                pending.scheduled_slot.as_deref(),
            )
            .await
        {
            Ok(outcome) => Ok(outcome),
            Err(err) => {
                error!(error = %err, "Failed to finalize approved phase");
                let _ = self.state.update_phase_state(
                    pending.phase_id,
                    PhaseStatus::Fallida,
                    0,
                    None,
                    Some(&err.to_string()),
                );
                let _ = self.state.record_activity(
                    Some(pending.project_id),
                    Some(pending.phase_id),
                    "error",
                    None,
                    None,
                    Some(&err.to_string()),
                );
                Err(err)
            }
        }
    }

    /// Rejects the pending Confirmation Mode diff, rolling back workspace edits without committing.
    pub fn reject_pending(&self) -> Result<()> {
        let pending = {
            let mut rt = self
                .runtime
                .lock()
                .map_err(|_| PushBotError::Scheduler("runtime mutex poisoned".to_string()))?;
            rt.pending_approval.take().ok_or_else(|| {
                PushBotError::Scheduler("no pending approval to reject".to_string())
            })?
        };

        let project = self
            .state
            .get_project(pending.project_id)?
            .ok_or_else(|| PushBotError::Scheduler("pending project missing".to_string()))?;
        git::reset_uncommitted(Path::new(&project.workspace_path))?;

        let msg = "Rejected by user during confirmation mode";
        self.state.update_phase_state(
            pending.phase_id,
            PhaseStatus::Fallida,
            0,
            None,
            Some(msg),
        )?;
        self.state.record_activity(
            Some(pending.project_id),
            Some(pending.phase_id),
            "warn",
            None,
            None,
            Some(msg),
        )?;
        if let Some(slot) = pending.scheduled_slot.as_deref() {
            let today = Local::now().format("%Y-%m-%d").to_string();
            let _ = self
                .state
                .record_run_slot(&today, slot, false, "Rejected by user");
        }
        Ok(())
    }

    /// Checks today's schedule and runs one due slot if unpaused and not awaiting confirmation.
    pub async fn tick(&self, now: DateTime<Local>) -> Result<Option<CycleOutcome>> {
        let cfg = self.get_config()?;
        {
            let rt = self
                .runtime
                .lock()
                .map_err(|_| PushBotError::Scheduler("runtime mutex poisoned".to_string()))?;
            if rt.paused || rt.running || rt.pending_approval.is_some() {
                return Ok(None);
            }
        }

        let run = ensure_today_run(&self.state, &cfg, now)?;
        let now_hhmm = now.format("%H:%M").to_string();
        let Some(due_slot) = next_due_slot(&run, &now_hhmm) else {
            return Ok(None);
        };

        info!(slot = %due_slot, "Executing due scheduled PushBot slot");
        let outcome = self.run_next_phase(Some(due_slot.clone())).await?;
        if matches!(outcome, CycleOutcome::NoPendingWork) {
            let _ = self.state.record_run_slot(
                &run.fecha,
                &due_slot,
                false,
                "No pending phases available",
            );
        }
        Ok(Some(outcome))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn generates_distributed_slots_within_window() {
        let mut rng = StdRng::seed_from_u64(42);
        let (count, slots) = generate_daily_slots(1, 3, 9, 21, &mut rng).expect("slots");
        assert!((1..=3).contains(&count));
        assert_eq!(slots.len(), usize::from(count));

        for pair in slots.windows(2) {
            assert!(pair[0] < pair[1], "slots must be strictly increasing");
        }
        for slot in &slots {
            let hour: u8 = slot[..2].parse().expect("hh");
            assert!((9..21).contains(&hour));
        }
    }

    #[test]
    fn recovers_today_run_and_never_repeats_executed_slots() {
        let store = StateStore::open_in_memory().expect("db");
        let cfg = AppConfig::default();
        let morning = Local
            .with_ymd_and_hms(2026, 11, 27, 9, 30, 0)
            .single()
            .expect("valid time");

        let run1 = ensure_today_run(&store, &cfg, morning).expect("create run");
        let run2 = ensure_today_run(&store, &cfg, morning).expect("recover existing run");
        assert_eq!(run1.scheduled_slots, run2.scheduled_slots);
        assert_eq!(run1.pushes_planeados, run2.pushes_planeados);

        // Simulate executing slot 0; next_due_slot must never return slot 0 again.
        let first_slot = run1.scheduled_slots[0].clone();
        let after = store
            .record_run_slot(&run1.fecha, &first_slot, true, "done")
            .expect("record");
        assert_ne!(next_due_slot(&after, "23:59"), Some(first_slot));
    }
}
