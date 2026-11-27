# Context Bank

Directory of persistent context files for AI agents. Enables consistent engineering standards and shared project knowledge across sessions and repositories.

## Structure

```text
context-bank/
├── index.json                  # Master context index
├── README.md                   # This file
├── projects/                   # Per-project context
│   └── <project-name>/
│       ├── SESSION.md          # Compact cross-session handoff state (<= 120 lines)
│       ├── project.json        # Project metadata
│       ├── decisions.md        # Architecture Decision Records (ADRs)
│       ├── conventions.md      # Project coding & delivery conventions
│       ├── stack.md            # Tech stack and pinned versions
│       ├── team.md             # Team info, roles, contacts
│       └── glossary.md         # Domain-specific terminology
├── global/                     # Global context (user, preferences, standards)
│   ├── user-preferences.json
│   ├── coding-style.md
│   ├── common-commands.md
│   └── documentation-standards.md
└── templates/                  # Templates for new project contexts and docs
    ├── project-template/
    └── docs-template/
```

## Mandatory Deliverables Rule per Project or Completed Phase

Per [`global/documentation-standards.md`](global/documentation-standards.md), **every project or completed phase** must include in its repository (using starter templates from `templates/docs-template/`):
1. **`README.md`** at the project root (overview, phase status, stack, quick setup, commands, and doc links).
2. **`docs/` directory** according to the project profile:
   - **Full profile** (apps, APIs, deployed services): `docs/technical-manual.md`, `docs/user-manual.md`, and `docs/deployment-manual.md`.
   - **Lite profile** (small CLIs, libraries, scripts, prototypes): `docs/technical-manual.md` (with usage/setup covered in `README.md`).

## Project Context Format

Each project has a `project.json` with metadata:

```json
{
  "name": "my-project",
  "description": "Short description",
  "type": "web-app|api|cli|library|mobile|desktop",
  "docsProfile": "full|lite",
  "phase": "Phase 1 - Initial Setup",
  "stack": {
    "language": "TypeScript",
    "framework": "Next.js 14",
    "database": "PostgreSQL 16",
    "orm": "Prisma",
    "testing": "Vitest + Playwright",
    "deployment": "Vercel + Railway"
  },
  "repository": "https://github.com/user/repo",
  "created": "2026-11-26",
  "active": true,
  "tags": ["saas", "b2b", "payments"]
}
```

## Usage

1. **Create project context**: Run `python3 scripts/new-project.py <name>` (or copy `templates/project-template/` to `projects/<name>/` and register it in `index.json`)
2. **Maintain `decisions.md`** as ADRs (Architecture Decision Records)
3. **Update `SESSION.md`** at the end of each working session (`<= 120` lines) using the `context-handoff` skill so new sessions resume in < 1,000 tokens
4. **Reference in prompts**: "Load `context-bank/projects/<name>/SESSION.md` and continue"
