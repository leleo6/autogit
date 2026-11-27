# FASE 7 — Acta de cierre: Git y GitHub

## 1. Qué se hizo
- Se implementó `crates/pushbot-core/src/git.rs` ejecutando el binario `git` mediante `std::process::Command` (sin `libgit2`), con `init_repo`, `reset_uncommitted`, `diff_preview`, `format_conventional_commit` (con trailer `Co-authored-by`), `commit_changes` (prohibiendo commits vacíos y respetando fechas reales y límite de tamaño) y `push_changes` (sin `--force`, usando `GIT_ASKPASS` temporal para el token y soportando `dry_run`).
- Se implementó `crates/pushbot-core/src/github.rs` con `GitHubClient` para comprobar y crear repositorios vía API REST de GitHub.

## 2. Archivos tocados
- `crates/pushbot-core/src/git.rs`, `crates/pushbot-core/src/github.rs`, `crates/pushbot-core/src/lib.rs`

## 3. Resultado de las pruebas
- `git::tests::formats_conventional_commits_with_co_authored_by_trailer`: PASS.
- `git::tests::commits_real_changes_rejects_empty_and_pushes_to_local_bare_repo`: PASS.
- `github::tests::ensures_existing_and_creates_missing_github_repo`: PASS.

## 4. Decisiones tomadas
- Se emplea un script efímero `GIT_ASKPASS` eliminado con guardia RAII (`Drop`) para nunca persistir el `GITHUB_TOKEN` en `.git/config`.

## 5. Pendientes
- Ninguno.
