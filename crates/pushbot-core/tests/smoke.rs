use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use pushbot_core::config::{config_file_path, load_or_create_config, AppConfig};
use pushbot_core::init_tracing;

static SMOKE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[test]
fn smoke_initializes_tracing_and_config_file() {
    init_tracing("info");
    init_tracing("debug");

    let id = SMOKE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_dir = std::env::temp_dir().join(format!("pushbot-smoke-{}-{id}", std::process::id()));

    let cfg = load_or_create_config(&temp_dir).expect("smoke test should create config.toml");
    assert_eq!(cfg, AppConfig::default());
    assert!(config_file_path(&temp_dir).exists());

    let _ = fs::remove_dir_all(&temp_dir);
}
