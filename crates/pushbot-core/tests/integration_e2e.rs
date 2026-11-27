use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

use pushbot_core::config::AppConfig;
use pushbot_core::executor::{GeneratedFile, GeneratedPhaseOutput};
use pushbot_core::git::PushOutcome;
use pushbot_core::llm::{BoxFuture, ChatMessage, LlmProvider};
use pushbot_core::planner::{
    plan_and_create_project, CreateProjectInput, PlannedPhase, ProjectPlan,
};
use pushbot_core::scheduler::{CycleOutcome, PushBotEngine};
use pushbot_core::secrets::{MemorySecretStore, SecretKey, SecretStore};
use pushbot_core::state::{PhaseStatus, StateStore};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

static E2E_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);
impl TempDir {
    fn new(label: &str) -> Self {
        let id = E2E_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("pushbot-e2e-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("mkdir");
        Self(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct MockEndToEndLlm {
    exec_calls: AtomicUsize,
}

impl LlmProvider for MockEndToEndLlm {
    fn chat_completion<'a>(
        &'a self,
        messages: &'a [ChatMessage],
        _expect_json: bool,
    ) -> BoxFuture<'a, pushbot_core::error::Result<String>> {
        Box::pin(async move {
            let sys = messages.first().map(|m| m.content.as_str()).unwrap_or("");
            if sys.contains("Break down a software project") {
                let fases: Vec<PlannedPhase> = (1..=15)
                    .map(|idx| PlannedPhase {
                        titulo: format!("Phase {idx}"),
                        descripcion: format!("Implement verifiable python step {idx}"),
                    })
                    .collect();
                let plan = ProjectPlan {
                    fases,
                    comandos_validacion: vec!["python -m unittest".to_string()],
                };
                return Ok(serde_json::to_string(&plan).expect("plan json"));
            }

            let attempt = self.exec_calls.fetch_add(1, Ordering::SeqCst);
            let test_line = if attempt == 0 {
                // First attempt intentionally fails validation so repair loop is exercised.
                "        self.assertEqual(add(2, 2), 99)\n"
            } else {
                "        self.assertEqual(add(2, 2), 4)\n"
            };

            let out = GeneratedPhaseOutput {
                archivos: vec![
                    GeneratedFile {
                        ruta: "app.py".to_string(),
                        contenido: "def add(a, b):\n    return a + b\n".to_string(),
                    },
                    GeneratedFile {
                        ruta: "test_app.py".to_string(),
                        contenido: format!(
                            "import unittest\nfrom app import add\n\nclass TestApp(unittest.TestCase):\n    def test_add(self):\n{test_line}\n"
                        ),
                    },
                ],
                mensaje_commit: "feat(math): add addition helper and unit test".to_string(),
            };
            Ok(serde_json::to_string(&out).expect("exec json"))
        })
    }

    fn model_name(&self) -> &str {
        "mock-e2e"
    }
}

async fn spawn_mock_github_api(bare_remote_url: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind mock github");
    let addr = listener.local_addr().expect("addr");

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let remote = bare_remote_url.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let (status, reason, body) = if first_line.starts_with("GET /repos/") {
                    (404, "Not Found", r#"{"message":"Not Found"}"#.to_string())
                } else {
                    (
                        201,
                        "Created",
                        format!(
                            r#"{{"full_name":"leleo6/calc-bot","clone_url":{remote_json},"html_url":"https://github.com/leleo6/calc-bot"}}"#,
                            remote_json = serde_json::to_string(&remote).expect("json")
                        ),
                    )
                };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                let _ = stream.shutdown().await;
            });
        }
    });

    format!("http://{addr}")
}

#[tokio::test]
async fn end_to_end_plan_repair_commit_and_push_with_confirmation_mode() {
    let projects_dir = TempDir::new("projects");
    let bare_repo = TempDir::new("bare");

    let status = Command::new("git")
        .args(["init", "--bare"])
        .current_dir(&bare_repo.0)
        .status()
        .expect("git init --bare");
    assert!(status.success());

    let github_api = spawn_mock_github_api(bare_repo.0.display().to_string()).await;
    let state = Arc::new(StateStore::open_in_memory().expect("db"));
    let secrets = Arc::new(MemorySecretStore::new());
    secrets
        .set_secret(SecretKey::GitHubToken, "test-github-token")
        .expect("set github token");
    secrets
        .set_secret(SecretKey::FreeLlmApiKey, "test-llm-key")
        .expect("set llm key");

    let llm = Arc::new(MockEndToEndLlm {
        exec_calls: AtomicUsize::new(0),
    });

    let cfg = AppConfig {
        github_user: "leleo6".to_string(),
        github_email: "lequinteroleo@gmail.com".to_string(),
        confirmation_mode: true,
        dry_run: false,
        ..AppConfig::default()
    };

    let (project, phases) = plan_and_create_project(
        &state,
        llm.as_ref(),
        &projects_dir.0,
        CreateProjectInput {
            nombre: "Calc Bot".to_string(),
            idea: "Tiny Python calculator".to_string(),
            stack: "Python".to_string(),
            repo_url: None,
        },
        &cfg.github_user,
        &cfg.github_email,
    )
    .await
    .expect("project planned");
    assert_eq!(phases.len(), 15);

    let engine =
        PushBotEngine::new(Arc::clone(&state), secrets, cfg).with_test_backends(github_api, llm);

    // Step 1: Run phase -> repair attempt 2 passes -> pauses for confirmation.
    let outcome = engine
        .run_next_phase(None)
        .await
        .expect("cycle should succeed and await approval");
    let pending = match outcome {
        CycleOutcome::AwaitingApproval(p) => p,
        other => panic!("expected AwaitingApproval, got {other:?}"),
    };
    assert_eq!(pending.attempts_used, 2);
    assert!(pending.diff.changed_files.iter().any(|f| f == "app.py"));

    // Step 2: Approve -> commits with Co-authored-by and pushes to local bare repo.
    let approved = engine.approve_pending().await.expect("approve push");
    match approved {
        CycleOutcome::Committed {
            commit_sha,
            push_outcome,
            ..
        } => {
            assert!(!commit_sha.is_empty());
            assert_eq!(push_outcome, PushOutcome::Pushed);
        }
        other => panic!("expected Committed, got {other:?}"),
    }

    let updated_phases = state
        .list_phases_for_project(project.id)
        .expect("list phases");
    assert_eq!(updated_phases[0].estado, PhaseStatus::Completada);
    assert!(updated_phases[0].commit_sha.is_some());

    // Verify commit exists inside the bare remote repository on branch `main`.
    let remote_log = Command::new("git")
        .args(["log", "-1", "--pretty=%B", "main"])
        .current_dir(&bare_repo.0)
        .output()
        .expect("git log in bare");
    let log_text = String::from_utf8_lossy(&remote_log.stdout);
    assert!(log_text.contains("feat(math): add addition helper and unit test"));
    assert!(log_text.contains("Co-authored-by: PushBot AI"));
}
