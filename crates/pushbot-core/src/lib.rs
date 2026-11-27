pub mod config;
pub mod error;
pub mod executor;
pub mod git;
pub mod github;
pub mod llm;
pub mod planner;
pub mod scheduler;
pub mod secrets;
pub mod state;
pub mod validator;

use tracing_subscriber::EnvFilter;

/// Initializes structured logging with `tracing`.
///
/// Repeated calls in the same process (such as across unit tests) are treated as no-ops.
pub fn init_tracing(default_filter: &str) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .try_init();
}
