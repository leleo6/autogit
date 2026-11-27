use std::path::Path;
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::Duration;

use regex::Regex;
use tokio::process::Command;
use tracing::{info, warn};

use crate::error::{PushBotError, Result};
use crate::executor::{
    apply_generated_files, build_workspace_context, generate_phase_output, GeneratedPhaseOutput,
};
use crate::git;
use crate::llm::LlmProvider;
use crate::state::{PhaseRecord, ProjectRecord};

const ALLOWED_EXECUTABLES: &[&str] = &[
    "cargo", "npm", "node", "python", "python3", "pytest", "ruff",
];
const MAX_OUTPUT_CHARS: usize = 6000;
const MAX_REPAIR_RETRIES: usize = 2;

/// Aggregated result of running project validation commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub passed: bool,
    pub summary: String,
}

/// Output of a successful execution + validation cycle ready for commit/approval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedPhaseResult {
    pub output: GeneratedPhaseOutput,
    pub validation_summary: String,
    pub attempts_used: i64,
}

/// Validates a command string against the strict executable allowlist and rejects shell syntax.
pub fn parse_and_validate_command(raw: &str) -> Result<(String, Vec<String>)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PushBotError::ValidationCommandRejected(
            "empty command".to_string(),
        ));
    }

    for forbidden in ["|", "&", ";", ">", "<", "`", "$(", "\n", "\r", "\0"] {
        if trimmed.contains(forbidden) {
            return Err(PushBotError::ValidationCommandRejected(format!(
                "forbidden shell syntax '{forbidden}' in command: {trimmed}"
            )));
        }
    }

    let tokens = split_command_tokens(trimmed)?;
    let Some((prog, args)) = tokens.split_first() else {
        return Err(PushBotError::ValidationCommandRejected(
            "missing executable".to_string(),
        ));
    };

    if prog.contains('/') || prog.contains('\\') {
        return Err(PushBotError::ValidationCommandRejected(format!(
            "executable path not allowed, use bare command name: {prog}"
        )));
    }

    let normalized = prog.to_ascii_lowercase();
    if !ALLOWED_EXECUTABLES.contains(&normalized.as_str()) {
        return Err(PushBotError::ValidationCommandRejected(format!(
            "executable '{prog}' is not in allowlist ({})",
            ALLOWED_EXECUTABLES.join(", ")
        )));
    }

    Ok((normalized, args.to_vec()))
}

fn split_command_tokens(input: &str) -> Result<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;

    for ch in input.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '"' | '\'') => quote = Some(ch),
            (None, c) if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            (None, c) => current.push(c),
        }
    }

    if quote.is_some() {
        return Err(PushBotError::ValidationCommandRejected(
            "unclosed quote in command".to_string(),
        ));
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    Ok(tokens)
}

fn secret_patterns() -> &'static [(&'static str, Regex)] {
    static PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            (
                "GitHub token",
                r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{20,}\b",
            ),
            (
                "GitHub fine-grained PAT",
                r"\bgithub_pat_[A-Za-z0-9_]{20,}\b",
            ),
            ("OpenAI/LLM API key", r"\bsk-(?:proj-)?[A-Za-z0-9_-]{20,}\b"),
            ("AWS access key ID", r"\bAKIA[0-9A-Z]{16}\b"),
            (
                "PEM private key",
                r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----",
            ),
            ("Slack token", r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b"),
        ]
        .into_iter()
        .filter_map(|(label, pat)| Regex::new(pat).ok().map(|re| (label, re)))
        .collect()
    })
}

/// Scans `content` for known secret/token patterns and returns matched rule names (never values).
pub fn scan_for_secrets(content: &str) -> Vec<String> {
    secret_patterns()
        .iter()
        .filter_map(|(label, regex)| {
            if regex.is_match(content) {
                Some((*label).to_string())
            } else {
                None
            }
        })
        .collect()
}

/// Executes allowlisted validation commands inside `workspace` with a strict timeout.
pub async fn run_validation_commands(
    workspace: &Path,
    commands: &[String],
    timeout: Duration,
) -> Result<ValidationReport> {
    if commands.is_empty() {
        return Err(PushBotError::ValidationCommandRejected(
            "no validation commands configured".to_string(),
        ));
    }

    let mut summary_parts = Vec::new();
    for raw_cmd in commands {
        let (prog, args) = parse_and_validate_command(raw_cmd)?;
        let executable = if cfg!(windows) && prog == "npm" {
            "npm.cmd".to_string()
        } else {
            prog.clone()
        };

        let mut cmd = Command::new(&executable);
        cmd.args(&args)
            .current_dir(workspace)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env_remove("GITHUB_TOKEN")
            .env_remove("FREELLMAPI_KEY")
            .env_remove("OPENAI_API_KEY");

        let child_fut = cmd.output();
        let output = match tokio::time::timeout(timeout, child_fut).await {
            Ok(Ok(out)) => out,
            Ok(Err(err)) => {
                return Ok(ValidationReport {
                    passed: false,
                    summary: format!("Command '{raw_cmd}' failed to spawn: {err}"),
                });
            }
            Err(_) => {
                return Ok(ValidationReport {
                    passed: false,
                    summary: format!("Command '{raw_cmd}' timed out after {}s", timeout.as_secs()),
                });
            }
        };

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = truncate_tail(&format!("{stdout}\n{stderr}"), MAX_OUTPUT_CHARS);

        if !output.status.success() {
            return Ok(ValidationReport {
                passed: false,
                summary: format!(
                    "Command '{raw_cmd}' exited with {}:\n{combined}",
                    output.status
                ),
            });
        }

        summary_parts.push(format!("OK: {raw_cmd}"));
    }

    Ok(ValidationReport {
        passed: true,
        summary: summary_parts.join("\n"),
    })
}

fn truncate_tail(text: &str, max_bytes: usize) -> String {
    let trimmed = text.trim();
    if trimmed.len() <= max_bytes {
        return trimmed.to_string();
    }
    let mut start = trimmed.len() - max_bytes;
    while !trimmed.is_char_boundary(start) && start < trimmed.len() {
        start += 1;
    }
    format!("...[truncated]\n{}", &trimmed[start..])
}

/// Runs phase generation, secret scanning, file writing, and validation with up to 2 LLM repair retries.
///
/// If all attempts fail, restores the workspace to its prior clean state and returns an error.
pub async fn execute_and_validate_phase(
    llm: &dyn LlmProvider,
    project: &ProjectRecord,
    phase: &PhaseRecord,
    validation_timeout: Duration,
    max_commit_bytes: usize,
) -> Result<ValidatedPhaseResult> {
    let workspace = Path::new(&project.workspace_path);
    let total_attempts = MAX_REPAIR_RETRIES + 1;
    let mut previous_error: Option<String> = None;

    for attempt in 1..=total_attempts {
        let context = build_workspace_context(workspace)?;
        let generated =
            match generate_phase_output(llm, project, phase, &context, previous_error.as_deref())
                .await
            {
                Ok(out) => out,
                Err(err) => {
                    warn!(
                        phase_id = phase.id,
                        attempt,
                        error = %err,
                        "Phase code generation failed"
                    );
                    previous_error = Some(err.to_string());
                    continue;
                }
            };

        if let Err(err) = apply_generated_files(workspace, &generated, max_commit_bytes) {
            warn!(
                phase_id = phase.id,
                attempt,
                error = %err,
                "Applying generated files failed safety/secret/size checks"
            );
            let _ = git::reset_uncommitted(workspace);
            previous_error = Some(err.to_string());
            continue;
        }

        let report =
            run_validation_commands(workspace, &project.validation_commands, validation_timeout)
                .await?;

        if report.passed {
            info!(
                phase_id = phase.id,
                attempt, "Phase passed validation checks"
            );
            return Ok(ValidatedPhaseResult {
                output: generated,
                validation_summary: report.summary,
                attempts_used: attempt as i64,
            });
        }

        warn!(
            phase_id = phase.id,
            attempt, total_attempts, "Phase validation failed; rolling back before retry"
        );
        git::reset_uncommitted(workspace)?;
        previous_error = Some(report.summary);
    }

    Err(PushBotError::ValidationFailed(
        previous_error.unwrap_or_else(|| "validation failed".to_string()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::GeneratedFile;
    use crate::llm::{BoxFuture, ChatMessage};
    use crate::state::PhaseStatus;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn allowlist_blocks_disallowed_commands_and_shell_injection() {
        assert!(parse_and_validate_command("cargo test --all").is_ok());
        assert!(parse_and_validate_command("python -m unittest").is_ok());
        assert!(parse_and_validate_command("ruff check .").is_ok());

        for bad in [
            "rm -rf /",
            "curl https://example.com",
            "cargo test && whoami",
            "python -c \"import os\"; echo hi",
            "/usr/bin/python script.py",
            "bash -c ls",
        ] {
            assert!(
                parse_and_validate_command(bad).is_err(),
                "expected rejection for: {bad}"
            );
        }
    }

    #[test]
    fn detects_secret_patterns_without_false_positives_on_clean_code() {
        let clean = "let token = std::env::var(\"GITHUB_TOKEN\")?;";
        assert!(scan_for_secrets(clean).is_empty());

        let leaked = "const KEY: &str = \"ghp_1234567890abcdefghij1234567890\";";
        assert!(!scan_for_secrets(leaked).is_empty());

        let pem = "-----BEGIN RSA PRIVATE KEY-----\nMIIE...";
        assert!(!scan_for_secrets(pem).is_empty());
    }

    static WS_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_ws(label: &str) -> PathBufWrapper {
        let id = WS_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("pushbot-val-{label}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        git::init_repo(&dir, "leleo6", "lequinteroleo@gmail.com").expect("git init");
        PathBufWrapper(dir)
    }

    struct PathBufWrapper(std::path::PathBuf);
    impl Drop for PathBufWrapper {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn validation_timeout_terminates_slow_command() {
        let ws = temp_ws("timeout");
        std::fs::write(ws.0.join("slow.py"), "import time\ntime.sleep(5)\n")
            .expect("write slow.py");
        let report = run_validation_commands(
            &ws.0,
            &["python slow.py".to_string()],
            Duration::from_millis(200),
        )
        .await
        .expect("timeout should return ValidationReport");
        assert!(!report.passed);
        assert!(report.summary.contains("timed out"));
    }

    struct RepairLlm {
        calls: Arc<AtomicUsize>,
        always_fail: bool,
    }

    impl LlmProvider for RepairLlm {
        fn chat_completion<'a>(
            &'a self,
            _messages: &'a [ChatMessage],
            _expect_json: bool,
        ) -> BoxFuture<'a, Result<String>> {
            Box::pin(async move {
                let idx = self.calls.fetch_add(1, Ordering::SeqCst);
                let code = if !self.always_fail && idx >= 1 {
                    "assert 1 + 1 == 2\n"
                } else {
                    "assert 1 + 1 == 3\n"
                };
                let out = GeneratedPhaseOutput {
                    archivos: vec![GeneratedFile {
                        ruta: "check.py".to_string(),
                        contenido: code.to_string(),
                    }],
                    mensaje_commit: "feat: add check script".to_string(),
                };
                Ok(serde_json::to_string(&out).expect("serialize"))
            })
        }

        fn model_name(&self) -> &str {
            "mock-repair"
        }
    }

    #[tokio::test]
    async fn retries_and_recovers_on_second_attempt_or_fails_cleanly() {
        let ws = temp_ws("repair-ok");
        let project = ProjectRecord {
            id: 1,
            nombre: "PyCheck".to_string(),
            idea: "Test".to_string(),
            stack: "Python".to_string(),
            validation_commands: vec!["python check.py".to_string()],
            workspace_path: ws.0.display().to_string(),
            repo_url: None,
            estado: crate::state::ProjectStatus::Activo,
            created_at: String::new(),
        };
        let phase = PhaseRecord {
            id: 1,
            project_id: 1,
            orden: 1,
            titulo: "Check".to_string(),
            descripcion: "Write check.py".to_string(),
            estado: PhaseStatus::Pendiente,
            intentos: 0,
            commit_sha: None,
            last_error: None,
        };

        let calls = Arc::new(AtomicUsize::new(0));
        let ok_llm = RepairLlm {
            calls: Arc::clone(&calls),
            always_fail: false,
        };
        let res =
            execute_and_validate_phase(&ok_llm, &project, &phase, Duration::from_secs(10), 65536)
                .await
                .expect("attempt 2 should fix failing assertion");
        assert_eq!(res.attempts_used, 2);

        // Now test exhausting all 2 retries -> clean workspace rollback and error.
        let ws_fail = temp_ws("repair-fail");
        let mut fail_proj = project.clone();
        fail_proj.workspace_path = ws_fail.0.display().to_string();
        let fail_llm = RepairLlm {
            calls: Arc::new(AtomicUsize::new(0)),
            always_fail: true,
        };
        let err = execute_and_validate_phase(
            &fail_llm,
            &fail_proj,
            &phase,
            Duration::from_secs(10),
            65536,
        )
        .await
        .expect_err("exhausted retries should fail");
        assert!(matches!(err, PushBotError::ValidationFailed(_)));
        assert!(!ws_fail.0.join("check.py").exists());
    }
}
