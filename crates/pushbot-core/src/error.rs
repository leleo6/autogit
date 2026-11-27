use std::path::PathBuf;
use thiserror::Error;

/// Domain and infrastructure errors returned by `pushbot-core`.
#[derive(Debug, Error)]
pub enum PushBotError {
    /// Failed to resolve a valid application data directory from environment variables.
    #[error("could not resolve application data directory")]
    AppDataDirUnavailable,

    /// Filesystem I/O failure while accessing configuration or workspace files.
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// Failed to parse TOML configuration.
    #[error("failed to parse configuration TOML: {0}")]
    ConfigParse(#[from] toml::de::Error),

    /// Failed to serialize configuration to TOML.
    #[error("failed to serialize configuration TOML: {0}")]
    ConfigSerialize(#[from] toml::ser::Error),

    /// Invalid configuration values.
    #[error("invalid configuration: {0}")]
    ConfigValidation(String),

    /// Error interacting with the system secret store.
    #[error("secret store error: {0}")]
    SecretStore(String),

    /// Missing required secret in the system keyring.
    #[error("missing required secret: {0}")]
    MissingSecret(String),

    /// Error communicating with or parsing output from the LLM provider.
    #[error("LLM provider error: {0}")]
    Llm(String),

    /// SQLite persistence or migration error.
    #[error("state database error: {0}")]
    State(#[from] rusqlite::Error),

    /// Error parsing or validating JSON payloads.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Project planning validation failure.
    #[error("planner validation error: {0}")]
    Planner(String),

    /// Path traversal or forbidden workspace path error.
    #[error("unsafe workspace path rejected: {0}")]
    PathViolation(String),

    /// Validation command was not on the allowlist or used forbidden syntax.
    #[error("validation command rejected: {0}")]
    ValidationCommandRejected(String),

    /// Validation commands failed or timed out.
    #[error("validation failed: {0}")]
    ValidationFailed(String),

    /// Generated code contained potential hardcoded secrets.
    #[error("secret detected in generated output: {0}")]
    SecretDetected(String),

    /// Generated or staged commit exceeds the configured maximum byte budget.
    #[error("commit size {bytes} bytes exceeds limit of {max_bytes} bytes")]
    CommitTooLarge { bytes: usize, max_bytes: usize },

    /// Refused to create an empty commit without real file changes.
    #[error("refusing to create an empty commit with no changes")]
    EmptyCommit,

    /// Git CLI invocation failed.
    #[error("git command failed: {0}")]
    Git(String),

    /// GitHub REST API invocation failed.
    #[error("GitHub API error: {0}")]
    GitHub(String),

    /// Scheduler orchestration error.
    #[error("scheduler error: {0}")]
    Scheduler(String),
}

/// Convenience result alias for `pushbot-core`.
pub type Result<T> = std::result::Result<T, PushBotError>;
