# FASE 7 — Plan: Git y GitHub

## 1. Objetivo
Implementar `git.rs` (usando exclusivamente el binario `git` vía `std::process::Command`) y `github.rs` (cliente REST `reqwest` para asegurar/crear el repositorio remoto en GitHub), soportando Conventional Commits con trailer `Co-authored-by` y modo `dry-run`.

## 2. Alcance
- `crates/pushbot-core/src/git.rs`:
  - `init_repo`, `diff_preview`, `commit_changes`, `push_changes` (sin `--force`, sin alterar `GIT_AUTHOR_DATE` ni `GIT_COMMITTER_DATE`, sin commits vacíos, respetando límite de tamaño por commit).
  - Autenticación de `push` vía `GIT_ASKPASS` temporal sin guardar el token en `.git/config` ni en logs.
  - Soporte `dry_run` (ejecuta todo excepto `git push`).
- `crates/pushbot-core/src/github.rs`:
  - `GitHubClient` con `base_url` configurable (`https://api.github.com` por defecto).
  - `ensure_repo_exists` (`GET /repos/{owner}/{repo}` y `POST /user/repos` si 404).

## 3. Archivos a crear o modificar
- `crates/pushbot-core/src/git.rs`, `crates/pushbot-core/src/github.rs`, `crates/pushbot-core/src/lib.rs`, `crates/pushbot-core/src/error.rs`

## 4. Criterios de aceptación
- Pruebas reales con `git` contra un repositorio `bare` local.
- Pruebas de `github.rs` contra servidor HTTP local simulado.
- Verificación explícita de trailer `Co-authored-by`, rechazo de commit vacío y modo `dry-run`.

## 5. Riesgos y mitigaciones
- Exposición accidental de token en URL remota o logs: usar `GIT_ASKPASS` efímero con variable de entorno restringida al subproceso de `git push`.
