use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use tracing::{debug, info};

use crate::error::{PushBotError, Result};

const CONVENTIONAL_PREFIXES: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "test", "chore", "perf", "build", "ci",
];

static ASKPASS_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Summary of pending workspace modifications shown in Confirmation Mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffPreview {
    pub changed_files: Vec<String>,
    pub diff_text: String,
    pub total_bytes: usize,
}

/// Outcome of a push operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PushOutcome {
    Pushed,
    DryRun,
}

fn run_git(workspace: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(workspace)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|err| {
            PushBotError::Git(format!("failed to execute git {}: {err}", args.join(" ")))
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(PushBotError::Git(format!(
            "git {} exited with {}: {} {}",
            args.join(" "),
            output.status,
            stderr.trim(),
            stdout.trim()
        )));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Initializes a Git repository with branch `main` and local author config if needed.
pub fn init_repo(workspace: &Path, user_name: &str, user_email: &str) -> Result<()> {
    fs::create_dir_all(workspace).map_err(|source| PushBotError::Io {
        path: workspace.to_path_buf(),
        source,
    })?;

    if !workspace.join(".git").exists() {
        // Fallback smoothly if an older git lacks `-b` in some environments.
        if run_git(workspace, &["init", "-b", "main"]).is_err() {
            run_git(workspace, &["init"])?;
            let _ = run_git(workspace, &["checkout", "-B", "main"]);
        }
        info!(workspace = %workspace.display(), "Initialized git repository");
    }

    if !user_name.trim().is_empty() {
        run_git(workspace, &["config", "user.name", user_name.trim()])?;
    }
    if !user_email.trim().is_empty() {
        run_git(workspace, &["config", "user.email", user_email.trim()])?;
    }

    Ok(())
}

/// Discards uncommitted modifications and untracked files in `workspace` after failed validation.
pub fn reset_uncommitted(workspace: &Path) -> Result<()> {
    if !workspace.join(".git").exists() {
        return Ok(());
    }
    let has_head = run_git(workspace, &["rev-parse", "--verify", "HEAD"]).is_ok();
    if has_head {
        run_git(workspace, &["reset", "--hard", "HEAD"])?;
        run_git(workspace, &["clean", "-fd"])?;
    } else {
        // Repository has no commits yet: remove untracked files/dirs while preserving .git.
        let entries = fs::read_dir(workspace).map_err(|source| PushBotError::Io {
            path: workspace.to_path_buf(),
            source,
        })?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".git" {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                let _ = fs::remove_dir_all(path);
            } else {
                let _ = fs::remove_file(path);
            }
        }
    }
    Ok(())
}

/// Computes a preview of uncommitted changes (tracked diffs + untracked files) for Confirmation Mode.
pub fn diff_preview(workspace: &Path) -> Result<DiffPreview> {
    let status = run_git(workspace, &["status", "--porcelain"])?;
    let changed_files: Vec<String> = status
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.len() > 2 {
                Some(line[3..].trim().to_string())
            } else {
                None
            }
        })
        .collect();

    let mut diff_text = run_git(workspace, &["diff", "HEAD"])
        .unwrap_or_else(|_| run_git(workspace, &["diff"]).unwrap_or_default());

    let mut total_bytes = 0usize;
    for rel in &changed_files {
        let clean_rel = rel.trim_matches('"');
        let path = workspace.join(clean_rel);
        if let Ok(meta) = fs::metadata(&path) {
            if meta.is_file() {
                total_bytes = total_bytes.saturating_add(meta.len() as usize);
            }
        }
        if !diff_text.contains(clean_rel) {
            if let Ok(content) = fs::read_to_string(&path) {
                let preview = if content.len() > 2048 {
                    format!("{}\n...[truncated]", &content[..2048])
                } else {
                    content
                };
                diff_text.push_str(&format!("\n+++ new file: {clean_rel}\n{preview}\n"));
            }
        }
    }

    Ok(DiffPreview {
        changed_files,
        diff_text,
        total_bytes,
    })
}

/// Formats a commit message according to Conventional Commits and appends `Co-authored-by`.
pub fn format_conventional_commit(raw_message: &str, phase_order: i64, co_author: &str) -> String {
    let first_line = raw_message
        .lines()
        .next()
        .unwrap_or("update project")
        .trim();

    let has_conventional_prefix = CONVENTIONAL_PREFIXES.iter().any(|prefix| {
        first_line.starts_with(&format!("{prefix}:"))
            || first_line.starts_with(&format!("{prefix}("))
    });

    let header = if has_conventional_prefix {
        first_line.to_string()
    } else {
        format!("feat(phase-{phase_order}): {first_line}")
    };

    let rest: Vec<&str> = raw_message.lines().skip(1).collect();
    let mut full = header;
    if !rest.is_empty() {
        let body = rest.join("\n").trim().to_string();
        if !body.is_empty() {
            full.push_str("\n\n");
            full.push_str(&body);
        }
    }

    let trailer = format!("Co-authored-by: {co_author}");
    if !full.contains("Co-authored-by:") {
        full.push_str("\n\n");
        full.push_str(&trailer);
    }

    full
}

/// Stages all real changes, verifies non-empty + size cap, commits without altering dates, and returns SHA.
pub fn commit_changes(workspace: &Path, message: &str, max_commit_bytes: usize) -> Result<String> {
    let preview = diff_preview(workspace)?;
    if preview.changed_files.is_empty() {
        return Err(PushBotError::EmptyCommit);
    }
    if preview.total_bytes > max_commit_bytes {
        return Err(PushBotError::CommitTooLarge {
            bytes: preview.total_bytes,
            max_bytes: max_commit_bytes,
        });
    }

    run_git(workspace, &["add", "-A"])?;
    let staged = run_git(workspace, &["diff", "--cached", "--name-only"])?;
    if staged.trim().is_empty() {
        return Err(PushBotError::EmptyCommit);
    }

    // Never pass or override GIT_AUTHOR_DATE / GIT_COMMITTER_DATE.
    run_git(workspace, &["commit", "-m", message])?;
    let sha = run_git(workspace, &["rev-parse", "HEAD"])?;
    info!(sha = %sha, files = preview.changed_files.len(), "Created git commit");
    Ok(sha)
}

struct AskPassGuard {
    script_path: PathBuf,
}

impl AskPassGuard {
    fn create() -> Result<Self> {
        let id = ASKPASS_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        #[cfg(windows)]
        let (path, content) = (
            std::env::temp_dir().join(format!("pushbot-askpass-{pid}-{id}.cmd")),
            "@echo off\r\necho %PUSHBOT_ASKPASS_TOKEN%\r\n".to_string(),
        );
        #[cfg(not(windows))]
        let (path, content) = (
            std::env::temp_dir().join(format!("pushbot-askpass-{pid}-{id}.sh")),
            "#!/bin/sh\nprintf '%s\\n' \"$PUSHBOT_ASKPASS_TOKEN\"\n".to_string(),
        );

        fs::write(&path, content).map_err(|source| PushBotError::Io {
            path: path.clone(),
            source,
        })?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = fs::Permissions::from_mode(0o700);
            fs::set_permissions(&path, perms).map_err(|source| PushBotError::Io {
                path: path.clone(),
                source,
            })?;
        }

        Ok(Self { script_path: path })
    }
}

impl Drop for AskPassGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.script_path);
    }
}

/// Ensures `origin` points to `remote_url` (without embedded secrets) and executes a normal `git push`.
///
/// Never executes `--force`. In `dry_run` mode, skips the network push cleanly.
pub fn push_changes(
    workspace: &Path,
    remote_url: &str,
    token: Option<&str>,
    dry_run: bool,
) -> Result<PushOutcome> {
    let clean_url = remote_url.trim();
    if clean_url.is_empty() {
        return Err(PushBotError::Git("remote URL cannot be empty".to_string()));
    }
    if clean_url.contains('@') && clean_url.starts_with("https://") {
        return Err(PushBotError::Git(
            "remote URL must not embed credentials".to_string(),
        ));
    }

    let has_origin = run_git(workspace, &["remote", "get-url", "origin"]).is_ok();
    if has_origin {
        run_git(workspace, &["remote", "set-url", "origin", clean_url])?;
    } else {
        run_git(workspace, &["remote", "add", "origin", clean_url])?;
    }

    if dry_run {
        info!(remote = %clean_url, "Dry-run enabled; skipping git push");
        return Ok(PushOutcome::DryRun);
    }

    let branch = run_git(workspace, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let mut cmd = Command::new("git");
    cmd.args(["push", "-u", "origin", &branch])
        .current_dir(workspace)
        .env("GIT_TERMINAL_PROMPT", "0");

    let _guard = if let Some(tok) = token {
        let guard = AskPassGuard::create()?;
        cmd.env("GIT_ASKPASS", &guard.script_path)
            .env("PUSHBOT_ASKPASS_TOKEN", tok);
        Some(guard)
    } else {
        None
    };

    let output = cmd
        .output()
        .map_err(|err| PushBotError::Git(format!("failed to execute git push: {err}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(PushBotError::Git(format!(
            "git push failed ({}): {}",
            output.status,
            stderr.trim()
        )));
    }

    debug!(branch = %branch, remote = %clean_url, "Completed normal git push");
    Ok(PushOutcome::Pushed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("pushbot-git-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    #[test]
    fn formats_conventional_commits_with_co_authored_by_trailer() {
        let msg = format_conventional_commit(
            "add calculator",
            3,
            "PushBot AI <pushbot@users.noreply.github.com>",
        );
        assert!(msg.starts_with("feat(phase-3): add calculator"));
        assert!(msg.contains("Co-authored-by: PushBot AI <pushbot@users.noreply.github.com>"));

        let already = format_conventional_commit(
            "fix(api): handle timeout",
            2,
            "PushBot AI <pushbot@users.noreply.github.com>",
        );
        assert!(already.starts_with("fix(api): handle timeout"));
    }

    #[test]
    fn commits_real_changes_rejects_empty_and_pushes_to_local_bare_repo() {
        let work = temp_dir("work");
        let bare = temp_dir("bare");

        init_repo(&work, "leleo6", "lequinteroleo@gmail.com").expect("init work");
        run_git(&bare, &["init", "--bare"]).expect("init bare");

        // Empty repo commit must be rejected.
        let empty_err =
            commit_changes(&work, "feat: empty", 65536).expect_err("empty commit must fail");
        assert!(matches!(empty_err, PushBotError::EmptyCommit));

        fs::write(work.join("README.md"), "# Demo\n").expect("write file");
        let msg = format_conventional_commit(
            "docs: add readme",
            1,
            "PushBot AI <pushbot@users.noreply.github.com>",
        );
        let sha = commit_changes(&work, &msg, 65536).expect("commit real work");
        assert!(!sha.is_empty());

        let bare_url = bare.display().to_string();
        let dry = push_changes(&work, &bare_url, None, true).expect("dry-run");
        assert_eq!(dry, PushOutcome::DryRun);

        let pushed = push_changes(&work, &bare_url, None, false).expect("normal push to bare");
        assert_eq!(pushed, PushOutcome::Pushed);

        let log = run_git(&work, &["log", "-1", "--pretty=%B"]).expect("git log");
        assert!(log.contains("Co-authored-by:"));

        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&bare);
    }
}
