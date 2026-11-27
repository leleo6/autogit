# {{PROJECT_NAME}}

{{PROJECT_DESCRIPTION}}

## Project Status

- **Current Phase**: Phase 1 - Initial Setup
- **Documentation Profile**: {{Full | Lite}}

## Tech Stack

- **Language / Runtime**: {{LANGUAGE}} ({{RUNTIME}})
- **Framework**: {{FRAMEWORK}}
- **Database** *(if applicable)*: {{DATABASE}}
- **Testing**: {{TESTING}}

## Prerequisites & Quick Setup

1. Ensure runtime `{{RUNTIME}}` and `{{PACKAGE_MANAGER}}` are installed.
2. Install dependencies:
   ```bash
   {{INSTALL_CMD}}
   ```
3. Copy environment variables (if applicable):
   ```bash
   cp .env.example .env.local
   ```
4. Run locally:
   ```bash
   {{DEV_CMD}}
   ```

## Environment Variables

See `.env.example` for all required configuration keys. Never commit real secrets.

## Core Commands

| Action | Command |
|--------|---------|
| Dev | `{{DEV_CMD}}` |
| Test | `{{TEST_CMD}}` |
| Lint | `{{LINT_CMD}}` |
| Build | `{{BUILD_CMD}}` |

## Documentation

- [Technical Manual](docs/technical-manual.md)
- [User Manual](docs/user-manual.md) *(Full profile)*
- [Deployment Manual](docs/deployment-manual.md) *(Full profile)*
