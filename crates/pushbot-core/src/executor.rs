use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{PushBotError, Result};
use crate::llm::{generate_json, ChatMessage, LlmProvider};
use crate::state::{PhaseRecord, ProjectRecord};
use crate::validator;

const MAX_CONTEXT_FILES: usize = 30;
const MAX_SINGLE_FILE_BYTES: usize = 6 * 1024;
const MAX_CONTEXT_TOTAL_BYTES: usize = 32 * 1024;

/// Single file emitted by the LLM phase executor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedFile {
    pub ruta: String,
    pub contenido: String,
}

/// Structured JSON payload expected from the LLM when executing a phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedPhaseOutput {
    pub archivos: Vec<GeneratedFile>,
    pub mensaje_commit: String,
}

/// Snapshot of the project workspace passed into the LLM prompt.
#[derive(Debug, Clone, Default)]
pub struct WorkspaceContext {
    pub tree: Vec<String>,
    pub snippets: Vec<(String, String)>,
}

/// Validates that `rel_path` is strictly relative to `workspace`, contains no traversal,
/// never touches `.git`, and does not escape `workspace` through symlinks.
pub fn sanitize_relative_path(workspace: &Path, rel_path: &str) -> Result<PathBuf> {
    let trimmed = rel_path.trim();
    if trimmed.is_empty() {
        return Err(PushBotError::PathViolation(
            "file path cannot be empty".to_string(),
        ));
    }
    if trimmed.contains('\0') {
        return Err(PushBotError::PathViolation(
            "file path contains NUL byte".to_string(),
        ));
    }

    // Reject Windows drive prefixes or UNC-like paths regardless of host OS.
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return Err(PushBotError::PathViolation(format!(
            "drive-prefixed path not allowed: {trimmed}"
        )));
    }
    if trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return Err(PushBotError::PathViolation(format!(
            "absolute path not allowed: {trimmed}"
        )));
    }

    let normalized = trimmed.replace('\\', "/");
    let stripped = normalized.strip_prefix("./").unwrap_or(&normalized);

    let mut clean_rel = PathBuf::new();
    for component in Path::new(stripped).components() {
        match component {
            Component::Normal(part) => {
                let text = part.to_string_lossy();
                if text.eq_ignore_ascii_case(".git") {
                    return Err(PushBotError::PathViolation(format!(
                        "refusing to modify .git path: {trimmed}"
                    )));
                }
                clean_rel.push(part);
            }
            Component::ParentDir => {
                return Err(PushBotError::PathViolation(format!(
                    "parent directory traversal '..' not allowed: {trimmed}"
                )));
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {
                return Err(PushBotError::PathViolation(format!(
                    "invalid path component in: {trimmed}"
                )));
            }
        }
    }

    if clean_rel.as_os_str().is_empty() {
        return Err(PushBotError::PathViolation(
            "resolved relative path is empty".to_string(),
        ));
    }

    let canonical_workspace = workspace
        .canonicalize()
        .map_err(|source| PushBotError::Io {
            path: workspace.to_path_buf(),
            source,
        })?;
    let target = workspace.join(&clean_rel);

    // Verify the nearest existing ancestor resides within the canonical workspace root.
    let mut probe = target.as_path();
    while !probe.exists() {
        match probe.parent() {
            Some(parent) => probe = parent,
            None => break,
        }
    }
    if probe.exists() {
        let canonical_probe = probe.canonicalize().map_err(|source| PushBotError::Io {
            path: probe.to_path_buf(),
            source,
        })?;
        if !canonical_probe.starts_with(&canonical_workspace) {
            return Err(PushBotError::PathViolation(format!(
                "path escapes workspace via symlink: {trimmed}"
            )));
        }
    }

    Ok(target)
}

/// Walks `workspace` (ignoring build/VCS folders) to assemble a bounded context for the LLM.
pub fn build_workspace_context(workspace: &Path) -> Result<WorkspaceContext> {
    let mut files = Vec::new();
    collect_workspace_files(workspace, workspace, &mut files)?;
    files.sort();

    let mut ctx = WorkspaceContext {
        tree: files.clone(),
        snippets: Vec::new(),
    };

    let mut used_bytes = 0usize;
    for rel in files.into_iter().take(MAX_CONTEXT_FILES) {
        if used_bytes >= MAX_CONTEXT_TOTAL_BYTES {
            break;
        }
        let full = workspace.join(&rel);
        let Ok(raw) = fs::read_to_string(&full) else {
            continue;
        };
        let snippet = if raw.len() > MAX_SINGLE_FILE_BYTES {
            let mut cut = MAX_SINGLE_FILE_BYTES;
            while !raw.is_char_boundary(cut) && cut > 0 {
                cut -= 1;
            }
            format!("{}\n...[truncated]", &raw[..cut])
        } else {
            raw
        };
        used_bytes += snippet.len();
        ctx.snippets.push((rel, snippet));
    }

    Ok(ctx)
}

fn collect_workspace_files(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|source| PushBotError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    for entry in entries {
        let entry = entry.map_err(|source| PushBotError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if matches!(
            name.as_str(),
            ".git" | "target" | "node_modules" | ".venv" | "__pycache__" | "dist" | "build"
        ) {
            continue;
        }
        if path.is_dir() {
            collect_workspace_files(root, &path, out)?;
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Calls the LLM to produce code changes for `phase`, optionally providing `previous_error` for repair.
pub async fn generate_phase_output(
    llm: &dyn LlmProvider,
    project: &ProjectRecord,
    phase: &PhaseRecord,
    context: &WorkspaceContext,
    previous_error: Option<&str>,
) -> Result<GeneratedPhaseOutput> {
    let mut tree_text = context.tree.join("\n");
    if tree_text.is_empty() {
        tree_text = "(empty workspace)".to_string();
    }

    let mut files_text = String::new();
    for (path, content) in &context.snippets {
        files_text.push_str(&format!("\n--- {path} ---\n{content}\n"));
    }

    let system = concat!(
        "You are a senior software engineer implementing one incremental phase of a project.\n",
        "Rules:\n",
        "- Deliver real, working code, tests, or documentation matching the phase goal.\n",
        "- Never include secrets, tokens, API keys, or dummy placeholder commits.\n",
        "- Use relative paths only (no '..' and never touch '.git').\n",
        "- Provide a Conventional Commit message (e.g. 'feat(core): add parser').\n",
        "- Return ONLY valid JSON matching:\n",
        "{\"archivos\":[{\"ruta\":\"src/main.rs\",\"contenido\":\"...\"}],\"mensaje_commit\":\"feat: ...\"}"
    );

    let mut user = format!(
        "Project: {} ({})\nIdea: {}\nValidation commands: {}\n\nCurrent phase #{}: {}\nDescription: {}\n\nWorkspace file tree:\n{}\n\nRelevant files:\n{}",
        project.nombre,
        project.stack,
        project.idea,
        project.validation_commands.join(", "),
        phase.orden,
        phase.titulo,
        phase.descripcion,
        tree_text,
        files_text
    );

    if let Some(err) = previous_error {
        user.push_str(&format!(
            "\n\nPREVIOUS ATTEMPT FAILED VALIDATION. Fix the root cause and return updated files:\n{err}"
        ));
    }

    let messages = [ChatMessage::system(system), ChatMessage::user(user)];
    generate_json(llm, &messages, 3).await
}

/// Validates paths, commit byte limits, and secret patterns before writing generated files to `workspace`.
pub fn apply_generated_files(
    workspace: &Path,
    output: &GeneratedPhaseOutput,
    max_commit_bytes: usize,
) -> Result<Vec<PathBuf>> {
    if output.archivos.is_empty() {
        return Err(PushBotError::EmptyCommit);
    }
    if output.mensaje_commit.trim().is_empty() {
        return Err(PushBotError::Planner(
            "generated commit message cannot be empty".to_string(),
        ));
    }

    let msg_findings = validator::scan_for_secrets(&output.mensaje_commit);
    if !msg_findings.is_empty() {
        return Err(PushBotError::SecretDetected(format!(
            "commit message matched secret pattern(s): {}",
            msg_findings.join(", ")
        )));
    }

    let mut total_bytes = 0usize;
    let mut validated = Vec::with_capacity(output.archivos.len());

    for file in &output.archivos {
        total_bytes = total_bytes.saturating_add(file.contenido.len());
        if total_bytes > max_commit_bytes {
            return Err(PushBotError::CommitTooLarge {
                bytes: total_bytes,
                max_bytes: max_commit_bytes,
            });
        }

        let findings = validator::scan_for_secrets(&file.contenido);
        if !findings.is_empty() {
            return Err(PushBotError::SecretDetected(format!(
                "file '{}' matched secret pattern(s): {}",
                file.ruta,
                findings.join(", ")
            )));
        }

        let target = sanitize_relative_path(workspace, &file.ruta)?;
        validated.push((target, file.contenido.as_str()));
    }

    let mut written = Vec::with_capacity(validated.len());
    for (target, content) in validated {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| PushBotError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&target, content).map_err(|source| PushBotError::Io {
            path: target.clone(),
            source,
        })?;
        debug!(path = %target.display(), bytes = content.len(), "Wrote generated file");
        written.push(target);
    }

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_workspace(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("pushbot-exec-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp workspace");
        dir
    }

    #[test]
    fn rejects_path_traversal_absolute_and_git_paths() {
        let ws = temp_workspace("paths");

        for bad in [
            "",
            "../secret.txt",
            "src/../../escape.txt",
            "/etc/passwd",
            "C:\\Windows\\system32\\cmd.exe",
            "\\\\server\\share\\file",
            ".git/config",
            "sub/.git/hooks/pre-commit",
        ] {
            let err = sanitize_relative_path(&ws, bad).expect_err("unsafe path must fail");
            assert!(
                matches!(err, PushBotError::PathViolation(_)),
                "unexpected error for {bad}: {err:?}"
            );
        }

        let good = sanitize_relative_path(&ws, "src/lib.rs").expect("safe path should pass");
        assert!(good.ends_with("lib.rs"));

        let _ = fs::remove_dir_all(&ws);
    }

    #[test]
    fn writes_valid_files_and_blocks_oversized_or_secret_payloads() {
        let ws = temp_workspace("apply");

        let ok_output = GeneratedPhaseOutput {
            archivos: vec![GeneratedFile {
                ruta: "src/hello.rs".to_string(),
                contenido: "pub fn hello() -> &'static str { \"hi\" }\n".to_string(),
            }],
            mensaje_commit: "feat(hello): add greeting helper".to_string(),
        };

        let written = apply_generated_files(&ws, &ok_output, 1024 * 1024).expect("apply valid");
        assert_eq!(written.len(), 1);
        assert!(ws.join("src/hello.rs").is_file());

        let too_big = GeneratedPhaseOutput {
            archivos: vec![GeneratedFile {
                ruta: "big.txt".to_string(),
                contenido: "a".repeat(2048),
            }],
            mensaje_commit: "feat: big file".to_string(),
        };
        let err = apply_generated_files(&ws, &too_big, 512).expect_err("oversized must fail");
        assert!(matches!(err, PushBotError::CommitTooLarge { .. }));

        let with_secret = GeneratedPhaseOutput {
            archivos: vec![GeneratedFile {
                ruta: "leak.txt".to_string(),
                contenido: "token = \"ghp_1234567890abcdefghij1234567890\"".to_string(),
            }],
            mensaje_commit: "feat: leak".to_string(),
        };
        let err = apply_generated_files(&ws, &with_secret, 1024 * 1024)
            .expect_err("secret must be blocked");
        assert!(matches!(err, PushBotError::SecretDetected(_)));
        assert!(!ws.join("leak.txt").exists());

        let _ = fs::remove_dir_all(&ws);
    }
}
