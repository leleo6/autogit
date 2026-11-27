use std::path::Path;
use std::sync::Mutex;

use chrono::{Local, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{PushBotError, Result};

/// Lifecycle status of a PushBot-managed project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Activo,
    Pausado,
    Completado,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Activo => "activo",
            Self::Pausado => "pausado",
            Self::Completado => "completado",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "pausado" => Self::Pausado,
            "completado" => Self::Completado,
            _ => Self::Activo,
        }
    }
}

/// Lifecycle status of a single project phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhaseStatus {
    Pendiente,
    EnProgreso,
    EsperandoAprobacion,
    Completada,
    Fallida,
}

impl PhaseStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pendiente => "pendiente",
            Self::EnProgreso => "en_progreso",
            Self::EsperandoAprobacion => "esperando_aprobacion",
            Self::Completada => "completada",
            Self::Fallida => "fallida",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "en_progreso" => Self::EnProgreso,
            "esperando_aprobacion" => Self::EsperandoAprobacion,
            "completada" => Self::Completada,
            "fallida" => Self::Fallida,
            _ => Self::Pendiente,
        }
    }
}

/// Persisted project entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRecord {
    pub id: i64,
    pub nombre: String,
    pub idea: String,
    pub stack: String,
    pub validation_commands: Vec<String>,
    pub workspace_path: String,
    pub repo_url: Option<String>,
    pub estado: ProjectStatus,
    pub created_at: String,
}

/// Persisted project phase entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseRecord {
    pub id: i64,
    pub project_id: i64,
    pub orden: i64,
    pub titulo: String,
    pub descripcion: String,
    pub estado: PhaseStatus,
    pub intentos: i64,
    pub commit_sha: Option<String>,
    pub last_error: Option<String>,
}

/// Daily scheduler execution record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: i64,
    pub fecha: String,
    pub pushes_planeados: i64,
    pub pushes_hechos: i64,
    pub scheduled_slots: Vec<String>,
    pub executed_slots: Vec<String>,
    pub notas: String,
}

/// Persisted commit or error log entry for the Historial view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityRecord {
    pub id: i64,
    pub project_id: Option<i64>,
    pub phase_id: Option<i64>,
    pub timestamp: String,
    pub level: String,
    pub commit_sha: Option<String>,
    pub commit_message: Option<String>,
    pub error_message: Option<String>,
}

/// Input specification for inserting a new project into SQLite.
#[derive(Debug, Clone)]
pub struct NewProjectParams<'a> {
    pub nombre: &'a str,
    pub idea: &'a str,
    pub stack: &'a str,
    pub validation_commands: &'a [String],
    pub workspace_path: &'a Path,
    pub repo_url: Option<&'a str>,
}

/// Input specification for inserting a planned phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPhaseInput {
    pub orden: i64,
    pub titulo: String,
    pub descripcion: String,
}

/// SQLite-backed state store with schema migrations.
pub struct StateStore {
    conn: Mutex<Connection>,
}

impl StateStore {
    /// Opens (or creates) a SQLite state database at `path` and applies pending migrations.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| PushBotError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let conn = Connection::open(path)?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.migrate()?;
        Ok(store)
    }

    /// Opens an ephemeral in-memory SQLite database for tests.
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.migrate()?;
        Ok(store)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| PushBotError::Scheduler("state mutex poisoned".to_string()))
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.lock()?;
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );
            ",
        )?;

        let current_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if current_version < 1 {
            conn.execute_batch(
                "
                BEGIN;
                CREATE TABLE IF NOT EXISTS projects (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    nombre TEXT NOT NULL,
                    idea TEXT NOT NULL,
                    stack TEXT NOT NULL DEFAULT '',
                    validation_commands TEXT NOT NULL DEFAULT '[]',
                    workspace_path TEXT NOT NULL DEFAULT '',
                    repo_url TEXT,
                    estado TEXT NOT NULL DEFAULT 'activo',
                    created_at TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS phases (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    orden INTEGER NOT NULL,
                    titulo TEXT NOT NULL,
                    descripcion TEXT NOT NULL,
                    estado TEXT NOT NULL DEFAULT 'pendiente',
                    intentos INTEGER NOT NULL DEFAULT 0,
                    commit_sha TEXT,
                    last_error TEXT,
                    updated_at TEXT NOT NULL,
                    UNIQUE(project_id, orden)
                );
                CREATE TABLE IF NOT EXISTS runs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    fecha TEXT NOT NULL UNIQUE,
                    pushes_planeados INTEGER NOT NULL,
                    pushes_hechos INTEGER NOT NULL DEFAULT 0,
                    scheduled_slots TEXT NOT NULL DEFAULT '[]',
                    executed_slots TEXT NOT NULL DEFAULT '[]',
                    notas TEXT NOT NULL DEFAULT ''
                );
                CREATE TABLE IF NOT EXISTS activity_logs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL,
                    phase_id INTEGER REFERENCES phases(id) ON DELETE SET NULL,
                    timestamp TEXT NOT NULL,
                    level TEXT NOT NULL,
                    commit_sha TEXT,
                    commit_message TEXT,
                    error_message TEXT
                );
                INSERT INTO schema_migrations (version, applied_at) VALUES (1, datetime('now'));
                COMMIT;
                ",
            )?;
            debug!("Applied SQLite migration v1");
        }

        Ok(())
    }

    /// Creates a new project and inserts all of its planned phases atomically.
    pub fn create_project(
        &self,
        project_input: NewProjectParams<'_>,
        phases: &[NewPhaseInput],
    ) -> Result<(ProjectRecord, Vec<PhaseRecord>)> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        let now = Utc::now().to_rfc3339();
        let commands_json = serde_json::to_string(project_input.validation_commands)?;
        let workspace_str = project_input.workspace_path.display().to_string();

        tx.execute(
            "INSERT INTO projects (nombre, idea, stack, validation_commands, workspace_path, repo_url, estado, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                project_input.nombre,
                project_input.idea,
                project_input.stack,
                commands_json,
                workspace_str,
                project_input.repo_url,
                ProjectStatus::Activo.as_str(),
                now
            ],
        )?;
        let project_id = tx.last_insert_rowid();

        for phase in phases {
            tx.execute(
                "INSERT INTO phases (project_id, orden, titulo, descripcion, estado, intentos, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                params![
                    project_id,
                    phase.orden,
                    phase.titulo,
                    phase.descripcion,
                    PhaseStatus::Pendiente.as_str(),
                    now
                ],
            )?;
        }

        tx.commit()?;
        drop(conn);

        let project = self
            .get_project(project_id)?
            .ok_or_else(|| PushBotError::Scheduler("inserted project missing".to_string()))?;
        let created_phases = self.list_phases_for_project(project_id)?;
        Ok((project, created_phases))
    }

    /// Fetches a project by ID.
    pub fn get_project(&self, project_id: i64) -> Result<Option<ProjectRecord>> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT id, nombre, idea, stack, validation_commands, workspace_path, repo_url, estado, created_at
             FROM projects WHERE id = ?1",
            params![project_id],
            map_project_row,
        )
        .optional()
        .map_err(Into::into)
    }

    /// Lists all projects ordered by newest first.
    pub fn list_projects(&self) -> Result<Vec<ProjectRecord>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, nombre, idea, stack, validation_commands, workspace_path, repo_url, estado, created_at
             FROM projects ORDER BY id DESC",
        )?;
        let rows = stmt.query_map([], map_project_row)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    /// Updates a project's remote repository URL and status.
    pub fn update_project_repo_and_status(
        &self,
        project_id: i64,
        repo_url: Option<&str>,
        estado: ProjectStatus,
    ) -> Result<()> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE projects SET repo_url = COALESCE(?1, repo_url), estado = ?2 WHERE id = ?3",
            params![repo_url, estado.as_str(), project_id],
        )?;
        Ok(())
    }

    /// Lists all phases of a project ordered by `orden`.
    pub fn list_phases_for_project(&self, project_id: i64) -> Result<Vec<PhaseRecord>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, orden, titulo, descripcion, estado, intentos, commit_sha, last_error
             FROM phases WHERE project_id = ?1 ORDER BY orden ASC",
        )?;
        let rows = stmt.query_map(params![project_id], map_phase_row)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    /// Returns the next pending phase across active projects (oldest active project, lowest `orden`).
    pub fn next_pending_phase(&self) -> Result<Option<(ProjectRecord, PhaseRecord)>> {
        let conn = self.lock()?;
        let phase: Option<PhaseRecord> = conn
            .query_row(
                "SELECT ph.id, ph.project_id, ph.orden, ph.titulo, ph.descripcion, ph.estado, ph.intentos, ph.commit_sha, ph.last_error
                 FROM phases ph
                 INNER JOIN projects p ON p.id = ph.project_id
                 WHERE p.estado = 'activo' AND ph.estado = 'pendiente'
                 ORDER BY p.id ASC, ph.orden ASC
                 LIMIT 1",
                [],
                map_phase_row,
            )
            .optional()?;

        let Some(phase) = phase else {
            return Ok(None);
        };
        drop(conn);

        let project = self.get_project(phase.project_id)?.ok_or_else(|| {
            PushBotError::Scheduler("phase references missing project".to_string())
        })?;
        Ok(Some((project, phase)))
    }

    /// Marks a phase status and optionally stores a commit SHA or error message.
    pub fn update_phase_state(
        &self,
        phase_id: i64,
        estado: PhaseStatus,
        intentos_delta: i64,
        commit_sha: Option<&str>,
        last_error: Option<&str>,
    ) -> Result<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE phases
             SET estado = ?1,
                 intentos = intentos + ?2,
                 commit_sha = COALESCE(?3, commit_sha),
                 last_error = ?4,
                 updated_at = ?5
             WHERE id = ?6",
            params![
                estado.as_str(),
                intentos_delta,
                commit_sha,
                last_error,
                now,
                phase_id
            ],
        )?;
        Ok(())
    }

    /// Checks whether a project still has non-completed phases and marks it completed if all are done.
    pub fn refresh_project_completion(&self, project_id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let remaining: i64 = conn.query_row(
            "SELECT COUNT(*) FROM phases WHERE project_id = ?1 AND estado NOT IN ('completada')",
            params![project_id],
            |row| row.get(0),
        )?;
        if remaining == 0 {
            conn.execute(
                "UPDATE projects SET estado = 'completado' WHERE id = ?1",
                params![project_id],
            )?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Gets today's `runs` entry or inserts a newly planned schedule for `fecha`.
    pub fn get_or_create_run(
        &self,
        fecha: &str,
        pushes_planeados: i64,
        scheduled_slots: &[String],
    ) -> Result<RunRecord> {
        let conn = self.lock()?;
        if let Some(existing) = conn
            .query_row(
                "SELECT id, fecha, pushes_planeados, pushes_hechos, scheduled_slots, executed_slots, notas
                 FROM runs WHERE fecha = ?1",
                params![fecha],
                map_run_row,
            )
            .optional()?
        {
            return Ok(existing);
        }

        let slots_json = serde_json::to_string(scheduled_slots)?;
        conn.execute(
            "INSERT INTO runs (fecha, pushes_planeados, pushes_hechos, scheduled_slots, executed_slots, notas)
             VALUES (?1, ?2, 0, ?3, '[]', '')",
            params![fecha, pushes_planeados, slots_json],
        )?;

        conn.query_row(
            "SELECT id, fecha, pushes_planeados, pushes_hechos, scheduled_slots, executed_slots, notas
             FROM runs WHERE fecha = ?1",
            params![fecha],
            map_run_row,
        )
        .map_err(Into::into)
    }

    /// Marks a slot as executed for `fecha` without repeating duplicates.
    pub fn record_run_slot(
        &self,
        fecha: &str,
        slot: &str,
        increment_pushes: bool,
        nota: &str,
    ) -> Result<RunRecord> {
        let conn = self.lock()?;
        let mut run = conn
            .query_row(
                "SELECT id, fecha, pushes_planeados, pushes_hechos, scheduled_slots, executed_slots, notas
                 FROM runs WHERE fecha = ?1",
                params![fecha],
                map_run_row,
            )
            .optional()?
            .ok_or_else(|| PushBotError::Scheduler(format!("missing run row for {fecha}")))?;

        if !run.executed_slots.iter().any(|s| s == slot) {
            run.executed_slots.push(slot.to_string());
        }
        if increment_pushes {
            run.pushes_hechos += 1;
        }
        if !nota.trim().is_empty() {
            if !run.notas.is_empty() {
                run.notas.push_str(" | ");
            }
            run.notas.push_str(nota.trim());
        }

        let executed_json = serde_json::to_string(&run.executed_slots)?;
        conn.execute(
            "UPDATE runs SET pushes_hechos = ?1, executed_slots = ?2, notas = ?3 WHERE id = ?4",
            params![run.pushes_hechos, executed_json, run.notas, run.id],
        )?;

        Ok(run)
    }

    /// Lists recent daily run records.
    pub fn list_runs(&self, limit: usize) -> Result<Vec<RunRecord>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, fecha, pushes_planeados, pushes_hechos, scheduled_slots, executed_slots, notas
             FROM runs ORDER BY fecha DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], map_run_row)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    /// Appends a commit or error record to `activity_logs`.
    pub fn record_activity(
        &self,
        project_id: Option<i64>,
        phase_id: Option<i64>,
        level: &str,
        commit_sha: Option<&str>,
        commit_message: Option<&str>,
        error_message: Option<&str>,
    ) -> Result<()> {
        let conn = self.lock()?;
        let timestamp = Local::now().to_rfc3339();
        conn.execute(
            "INSERT INTO activity_logs (project_id, phase_id, timestamp, level, commit_sha, commit_message, error_message)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                project_id,
                phase_id,
                timestamp,
                level,
                commit_sha,
                commit_message,
                error_message
            ],
        )?;
        Ok(())
    }

    /// Lists recent activity log records for the Historial UI view.
    pub fn list_activity(&self, limit: usize) -> Result<Vec<ActivityRecord>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, phase_id, timestamp, level, commit_sha, commit_message, error_message
             FROM activity_logs ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(ActivityRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                phase_id: row.get(2)?,
                timestamp: row.get(3)?,
                level: row.get(4)?,
                commit_sha: row.get(5)?,
                commit_message: row.get(6)?,
                error_message: row.get(7)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }
}

fn map_project_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectRecord> {
    let raw_cmds: String = row.get(4)?;
    let validation_commands: Vec<String> = serde_json::from_str(&raw_cmds).unwrap_or_default();
    let estado_str: String = row.get(7)?;
    Ok(ProjectRecord {
        id: row.get(0)?,
        nombre: row.get(1)?,
        idea: row.get(2)?,
        stack: row.get(3)?,
        validation_commands,
        workspace_path: row.get(5)?,
        repo_url: row.get(6)?,
        estado: ProjectStatus::from_db(&estado_str),
        created_at: row.get(8)?,
    })
}

fn map_phase_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PhaseRecord> {
    let estado_str: String = row.get(5)?;
    Ok(PhaseRecord {
        id: row.get(0)?,
        project_id: row.get(1)?,
        orden: row.get(2)?,
        titulo: row.get(3)?,
        descripcion: row.get(4)?,
        estado: PhaseStatus::from_db(&estado_str),
        intentos: row.get(6)?,
        commit_sha: row.get(7)?,
        last_error: row.get(8)?,
    })
}

fn map_run_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RunRecord> {
    let scheduled_raw: String = row.get(4)?;
    let executed_raw: String = row.get(5)?;
    Ok(RunRecord {
        id: row.get(0)?,
        fecha: row.get(1)?,
        pushes_planeados: row.get(2)?,
        pushes_hechos: row.get(3)?,
        scheduled_slots: serde_json::from_str(&scheduled_raw).unwrap_or_default(),
        executed_slots: serde_json::from_str(&executed_raw).unwrap_or_default(),
        notas: row.get(6)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn creates_project_lists_pending_phase_and_updates_states() {
        let store = StateStore::open_in_memory().expect("open in-memory db");
        let phases = vec![
            NewPhaseInput {
                orden: 1,
                titulo: "Init crate".to_string(),
                descripcion: "Initialize Cargo.toml".to_string(),
            },
            NewPhaseInput {
                orden: 2,
                titulo: "Add CLI".to_string(),
                descripcion: "Add main entry point".to_string(),
            },
        ];

        let ws_path = PathBuf::from("/tmp/mini-cli");
        let validation_cmds = vec!["cargo test".to_string()];
        let (project, created_phases) = store
            .create_project(
                NewProjectParams {
                    nombre: "mini-cli",
                    idea: "CLI tool",
                    stack: "Rust",
                    validation_commands: &validation_cmds,
                    workspace_path: &ws_path,
                    repo_url: None,
                },
                &phases,
            )
            .expect("create project");
        assert_eq!(created_phases.len(), 2);

        let (next_proj, next_phase) = store
            .next_pending_phase()
            .expect("query next")
            .expect("phase 1 pending");
        assert_eq!(next_proj.id, project.id);
        assert_eq!(next_phase.orden, 1);

        store
            .update_phase_state(
                next_phase.id,
                PhaseStatus::Completada,
                1,
                Some("abc123"),
                None,
            )
            .expect("mark phase 1 completed");

        assert!(!store
            .refresh_project_completion(project.id)
            .expect("refresh completion"));

        let (_, second) = store
            .next_pending_phase()
            .expect("query next")
            .expect("phase 2 pending");
        assert_eq!(second.orden, 2);

        store
            .update_phase_state(second.id, PhaseStatus::Completada, 1, Some("def456"), None)
            .expect("mark phase 2 completed");
        assert!(store
            .refresh_project_completion(project.id)
            .expect("project should now be completed"));

        let updated = store
            .get_project(project.id)
            .expect("get project")
            .expect("exists");
        assert_eq!(updated.estado, ProjectStatus::Completado);
    }

    #[test]
    fn tracks_daily_runs_without_duplicate_slots() {
        let store = StateStore::open_in_memory().expect("open db");
        let slots = vec!["10:15".to_string(), "16:40".to_string()];
        let run1 = store
            .get_or_create_run("2026-11-27", 2, &slots)
            .expect("create run");
        assert_eq!(run1.pushes_planeados, 2);
        assert_eq!(run1.scheduled_slots, slots);

        // Calling get_or_create_run again for same date must return existing row unchanged.
        let run_same = store
            .get_or_create_run("2026-11-27", 3, &["09:00".to_string()])
            .expect("get existing run");
        assert_eq!(run_same.pushes_planeados, 2);
        assert_eq!(run_same.scheduled_slots, slots);

        let updated = store
            .record_run_slot("2026-11-27", "10:15", true, "commit abc")
            .expect("record slot");
        assert_eq!(updated.pushes_hechos, 1);
        assert_eq!(updated.executed_slots, vec!["10:15".to_string()]);
    }
}
