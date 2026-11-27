use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::{debug, info};

use crate::error::{PushBotError, Result};

const APP_DIR_NAME: &str = "pushbot";
const CONFIG_FILE_NAME: &str = "config.toml";
const DEFAULT_MAX_COMMIT_BYTES: usize = 512 * 1024;
const MIN_COMMIT_BYTES_LIMIT: usize = 1024;
const MAX_COMMIT_BYTES_LIMIT: usize = 10 * 1024 * 1024;

/// Application configuration persisted as `config.toml` inside the app data directory.
///
/// Secrets such as `GITHUB_TOKEN` and the FreeLLMAPI key are never stored here;
/// they live exclusively in the OS keyring (`secrets` module).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Human-readable application name.
    pub app_name: String,
    /// Default tracing log level filter (e.g., `info`, `debug`).
    pub log_level: String,
    /// Base URL for the OpenAI-compatible chat completions API (FreeLLMAPI).
    pub base_url: String,
    /// Model identifier sent to the LLM endpoint.
    pub model: String,
    /// GitHub username used for repository creation and commits.
    pub github_user: String,
    /// Git author/committer email used for commits.
    pub github_email: String,
    /// Minimum daily commits/pushes (1..=3).
    pub min_pushes_per_day: u8,
    /// Maximum daily commits/pushes (1..=3).
    pub max_pushes_per_day: u8,
    /// Start hour (0..=23) of the permitted daily scheduling window.
    pub allowed_start_hour: u8,
    /// Exclusive end hour (1..=23) of the permitted daily scheduling window.
    pub allowed_end_hour: u8,
    /// When true, pauses before commit/push so the user can review the diff and approve/reject.
    pub confirmation_mode: bool,
    /// When true, executes generation, validation, and local commit without pushing to GitHub.
    pub dry_run: bool,
    /// Whether PushBot should start automatically with the OS session.
    pub autostart: bool,
    /// Optional custom directory where generated project workspaces are stored.
    pub projects_dir: Option<PathBuf>,
    /// Maximum allowed byte size across generated/staged files per commit.
    pub max_commit_bytes: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_name: "PushBot".to_string(),
            log_level: "info".to_string(),
            base_url: "https://apifreellm.com/api/v1".to_string(),
            model: "apifreellm".to_string(),
            github_user: String::new(),
            github_email: String::new(),
            min_pushes_per_day: 1,
            max_pushes_per_day: 3,
            allowed_start_hour: 9,
            allowed_end_hour: 21,
            confirmation_mode: false,
            dry_run: false,
            autostart: false,
            projects_dir: None,
            max_commit_bytes: DEFAULT_MAX_COMMIT_BYTES,
        }
    }
}

impl AppConfig {
    /// Validates operational invariants for push counts, hours, URLs, and commit limits.
    pub fn validate(&self) -> Result<()> {
        if !(1..=3).contains(&self.min_pushes_per_day) {
            return Err(PushBotError::ConfigValidation(
                "min_pushes_per_day must be between 1 and 3".to_string(),
            ));
        }
        if !(1..=3).contains(&self.max_pushes_per_day) {
            return Err(PushBotError::ConfigValidation(
                "max_pushes_per_day must be between 1 and 3".to_string(),
            ));
        }
        if self.min_pushes_per_day > self.max_pushes_per_day {
            return Err(PushBotError::ConfigValidation(
                "min_pushes_per_day cannot exceed max_pushes_per_day".to_string(),
            ));
        }
        if self.allowed_start_hour >= self.allowed_end_hour || self.allowed_end_hour > 23 {
            return Err(PushBotError::ConfigValidation(
                "allowed hours must satisfy 0 <= allowed_start_hour < allowed_end_hour <= 23"
                    .to_string(),
            ));
        }
        let trimmed_url = self.base_url.trim();
        if !(trimmed_url.starts_with("https://") || trimmed_url.starts_with("http://")) {
            return Err(PushBotError::ConfigValidation(
                "base_url must start with http:// or https://".to_string(),
            ));
        }
        if self.model.trim().is_empty() {
            return Err(PushBotError::ConfigValidation(
                "model cannot be empty".to_string(),
            ));
        }
        if self.max_commit_bytes < MIN_COMMIT_BYTES_LIMIT
            || self.max_commit_bytes > MAX_COMMIT_BYTES_LIMIT
        {
            return Err(PushBotError::ConfigValidation(format!(
                "max_commit_bytes must be between {MIN_COMMIT_BYTES_LIMIT} and {MAX_COMMIT_BYTES_LIMIT}"
            )));
        }
        Ok(())
    }

    /// Returns the effective directory where generated project workspaces live.
    pub fn resolved_projects_dir(&self, data_dir: &Path) -> PathBuf {
        self.projects_dir
            .clone()
            .unwrap_or_else(|| data_dir.join("projects"))
    }
}

/// Resolves the platform-specific default application data directory for PushBot.
pub fn default_app_data_dir() -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return Ok(PathBuf::from(appdata).join(APP_DIR_NAME));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return Ok(PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(APP_DIR_NAME));
        }
    }

    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        return Ok(PathBuf::from(xdg).join(APP_DIR_NAME));
    }

    if let Some(home) = std::env::var_os("HOME") {
        return Ok(PathBuf::from(home)
            .join(".local")
            .join("share")
            .join(APP_DIR_NAME));
    }

    Err(PushBotError::AppDataDirUnavailable)
}

/// Returns the expected path to `config.toml` inside `data_dir`.
pub fn config_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join(CONFIG_FILE_NAME)
}

/// Loads `config.toml` from `data_dir`, creating the directory and a default file if absent.
pub fn load_or_create_config(data_dir: &Path) -> Result<AppConfig> {
    fs::create_dir_all(data_dir).map_err(|source| PushBotError::Io {
        path: data_dir.to_path_buf(),
        source,
    })?;

    let path = config_file_path(data_dir);
    if !path.exists() {
        let default_cfg = AppConfig::default();
        save_config(data_dir, &default_cfg)?;
        info!(path = %path.display(), "Created default PushBot configuration");
        return Ok(default_cfg);
    }

    let raw = fs::read_to_string(&path).map_err(|source| PushBotError::Io {
        path: path.clone(),
        source,
    })?;
    let parsed: AppConfig = toml::from_str(&raw)?;
    parsed.validate()?;
    debug!(path = %path.display(), "Loaded PushBot configuration");
    Ok(parsed)
}

/// Validates and persists `config` to `config.toml` inside `data_dir`.
pub fn save_config(data_dir: &Path, config: &AppConfig) -> Result<()> {
    config.validate()?;
    fs::create_dir_all(data_dir).map_err(|source| PushBotError::Io {
        path: data_dir.to_path_buf(),
        source,
    })?;

    let path = config_file_path(data_dir);
    let serialized = toml::to_string_pretty(config)?;
    fs::write(&path, serialized).map_err(|source| PushBotError::Io { path, source })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn make_temp_dir(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "pushbot-core-cfg-{label}-{}-{id}",
            std::process::id()
        ));
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        dir
    }

    #[test]
    fn creates_default_config_when_missing_and_reloads_it() {
        let dir = make_temp_dir("create-reload");
        let created = load_or_create_config(&dir).expect("default config should be created");
        assert_eq!(created, AppConfig::default());
        assert!(config_file_path(&dir).is_file());

        let reloaded = load_or_create_config(&dir).expect("existing config should reload");
        assert_eq!(reloaded, created);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn saves_and_reads_custom_config_values() {
        let dir = make_temp_dir("custom-save");
        let custom = AppConfig {
            app_name: "PushBot Custom".to_string(),
            log_level: "debug".to_string(),
            github_user: "leleo6".to_string(),
            min_pushes_per_day: 2,
            max_pushes_per_day: 3,
            allowed_start_hour: 10,
            allowed_end_hour: 20,
            confirmation_mode: true,
            dry_run: true,
            ..AppConfig::default()
        };

        save_config(&dir, &custom).expect("custom config should save");
        let loaded = load_or_create_config(&dir).expect("custom config should load");
        assert_eq!(loaded, custom);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_invalid_push_ranges_and_hours() {
        let invalid_pushes = AppConfig {
            min_pushes_per_day: 3,
            max_pushes_per_day: 1,
            ..AppConfig::default()
        };
        assert!(matches!(
            invalid_pushes.validate(),
            Err(PushBotError::ConfigValidation(_))
        ));

        let invalid_out_of_range = AppConfig {
            max_pushes_per_day: 4,
            ..AppConfig::default()
        };
        assert!(invalid_out_of_range.validate().is_err());

        let invalid_hours = AppConfig {
            allowed_start_hour: 22,
            allowed_end_hour: 10,
            ..AppConfig::default()
        };
        assert!(invalid_hours.validate().is_err());
    }
}
