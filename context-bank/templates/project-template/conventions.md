# Project Conventions: {{PROJECT_NAME}}

Extends or overrides `context-bank/global/coding-style.md` and applies the documentation profile defined in `context-bank/global/documentation-standards.md`.

## Project Folder Structure

Choose the layout that matches your project's complexity (remove layers you do not need):

### Option A — Modular / Clean Architecture (`Full` apps & APIs)

```text
{{PROJECT_NAME}}/
├── README.md                     # Overview, setup, commands, and docs links
├── docs/                         # Generated/updated per documentation profile (Full or Lite)
│   ├── technical-manual.md
│   ├── user-manual.md            # Required in Full profile
│   └── deployment-manual.md      # Required in Full profile
├── src/
│   ├── modules/                  # Feature modules / bounded contexts
│   │   └── {{feature}}/
│   │       ├── domain/           # Pure business rules (zero infra imports)
│   │       ├── application/      # Use cases / orchestration
│   │       ├── infrastructure/   # DB, HTTP, filesystem, external adapters
│   │       └── presentation/     # Routes, UI, CLI handlers
│   ├── shared/                   # Shared types, errors, helpers
│   └── config/                   # Schema-validated env/config
└── tests/
```

### Option B — Lite / Flat (`scripts`, `CLIs`, `libraries`, prototypes)

```text
{{PROJECT_NAME}}/
├── README.md                     # Overview, install, usage examples, commands
├── docs/
│   └── technical-manual.md       # Concise architecture & API notes
├── src/                          # Flat modules or commands
└── tests/
```

## Project-Specific Naming

| Concept | Convention | Example |
|---------|------------|---------|
| Modules / Packages | `kebab-case` (or language idiomatic) | `{{example-module}}` |
| Domain Entities | `PascalCase` | `{{Entity}}` |
| Use Cases / Services | Verb + noun | `{{createEntity}}` |
| Repositories / Ports | Interface + adapter suffix | `{{EntityRepository}}` |
| Tests | Language standard | `*.test.ts` / `test_*.py` / `*_test.go` |

## Testing Conventions

- **Unit**: fast, deterministic, pure domain/logic tests near modules or in `tests/unit/`
- **Integration**: `tests/integration/` with real or ephemeral test DB / fixtures
- **E2E** *(if applicable)*: `tests/e2e/`

## Environment Variables

- Commit `.env.example` with empty or safe placeholder values only.
- Keep `.env` / `.env.local` gitignored.
- Validate all required env vars at startup using a schema (`zod`, `pydantic`, etc.).

```bash
# .env.example
APP_ENV=development
DATABASE_URL=
```

## API / Interface Conventions *(if applicable)*

- **Style**: `{{REST | GraphQL | RPC | CLI}}`
- **Errors**: consistent structured format (e.g., RFC 7807 Problem Details for HTTP APIs)
- **Pagination**: cursor- or keyset-based for large collections
- **Validation**: validate all external inputs at system boundaries

## Database Conventions *(if applicable)*

- Migrations: versioned via `{{MIGRATION_TOOL}}`
- Naming: `snake_case` tables/columns (`created_at`, `updated_at`)
- Indexing: explicit indexes on foreign keys and frequent filter columns

## Project or Phase Completion Gate (Definition of Done)

Before marking the project or any phase/milestone complete:
- [ ] Unit/integration tests, lint, and type checks pass with zero errors
- [ ] Root `README.md` created or updated
- [ ] Required `docs/` manual(s) for the selected profile (`Full` or `Lite`) updated
