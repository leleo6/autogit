# Tech Stack: {{PROJECT_NAME}}

> Replace placeholders (`{{...}}`) with your chosen technologies and pin exact versions. Remove sections that do not apply (e.g., Database or Frontend for a pure CLI).

## Core

| Layer | Technology | Version | Notes |
|-------|------------|---------|-------|
| Runtime | {{RUNTIME}} | {{RUNTIME_VERSION}} | e.g., Node.js 20 LTS / Python 3.12 / Go 1.23 |
| Package Manager | {{PACKAGE_MANAGER}} | {{PM_VERSION}} | e.g., pnpm / uv / go mod |
| Language | {{LANGUAGE}} | {{LANG_VERSION}} | e.g., TypeScript 5.x (`strict: true`) |
| Framework | {{FRAMEWORK}} | {{FRAMEWORK_VERSION}} | e.g., Next.js / Fastify / FastAPI / Gin |
| Interface / API | {{API_STYLE}} | | e.g., REST / GraphQL / tRPC / CLI / Library |

## Data & Persistence *(if applicable)*

| Component | Technology | Version |
|-----------|------------|---------|
| Primary DB | {{DATABASE}} | {{DB_VERSION}} |
| ORM / Query Layer | {{ORM}} | {{ORM_VERSION}} |
| Migrations | {{MIGRATION_TOOL}} | |
| Cache / Queue | {{CACHE_OR_QUEUE}} | |

## Testing & Code Quality

| Area | Tool | Command |
|------|------|---------|
| Unit / Integration | {{TEST_RUNNER}} | `{{TEST_CMD}}` |
| E2E *(if applicable)* | {{E2E_TOOL}} | `{{E2E_CMD}}` |
| Lint | {{LINTER}} | `{{LINT_CMD}}` |
| Format | {{FORMATTER}} | `{{FORMAT_CMD}}` |
| Type Check | {{TYPECHECKER}} | `{{TYPECHECK_CMD}}` |

## Observability & Deployment *(if applicable)*

| Area | Tool | Notes |
|------|------|-------|
| Logging | {{LOGGER}} | Structured logs, zero secrets/PII |
| Errors / Metrics | {{OBSERVABILITY}} | |
| Container / Runtime | {{CONTAINER}} | e.g., Docker multi-stage / serverless |
| Hosting | {{DEPLOYMENT}} | e.g., Vercel / Railway / Fly.io / VPS |
| CI/CD | {{CICD}} | e.g., GitHub Actions |

## Key Dependencies

- **Production**: `{{dep-1}}`, `{{dep-2}}`
- **Development**: `{{dev-dep-1}}`, `{{dev-dep-2}}`

## Versioning

- SemVer (`MAJOR.MINOR.PATCH`)
- `main` = releasable state
