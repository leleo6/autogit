# AI Workspace Template (`plantilla`)

Personal template repository for working efficiently with AI coding agents across projects. Combines persistent engineering context ([`context-bank/`](context-bank/README.md)) with reusable task workflows ([`skills-bank/`](skills-bank/README.md)) and progressive loading rules ([`AGENTS.md`](AGENTS.md)) to keep token usage low and engineering quality consistent.

## Structure

```text
.
├── AGENTS.md                 # Entry-point instructions for AI agents
├── README.md                 # Repository guide and quick start
├── .gitignore
├── .github/
│   └── workflows/
│       └── validate.yml      # Automated JSON, skill, and context checks
├── scripts/
│   ├── new-project.py        # Scaffold a new project context + register in index.json
│   ├── new-skill.py          # Scaffold a new skill + register in index.json
│   └── validate.py           # Local & CI integrity validator
├── context-bank/             # Persistent global & per-project context
│   ├── index.json
│   ├── README.md
│   ├── global/               # Preferences, coding style, commands, docs standards
│   ├── projects/             # Active per-project contexts (empty in base template)
│   └── templates/            # Starters for new projects and docs manuals
└── skills-bank/              # Reusable agent workflows (Markdown + YAML frontmatter)
    ├── index.json
    ├── README.md
    ├── categories/
    │   ├── development/
    │   ├── analysis/
    │   └── automation/
    └── templates/
```

## Quick Start

### 1. Create a Repo from This Template
Click **Use this template** on GitHub (or clone it directly):

```bash
git clone https://github.com/leleo6/plantilla.git my-workspace
cd my-workspace
```

### 2. Initialize Context for a New Project
Use the scaffolding script (or copy `context-bank/templates/project-template/` manually):

```bash
python3 scripts/new-project.py my-app --type api --profile full --language TypeScript
```

Then refine `stack.md`, `conventions.md`, and `SESSION.md` inside `context-bank/projects/my-app/`.

To scaffold a new reusable skill:

```bash
python3 scripts/new-skill.py testing-strategy --name "Testing Strategy" --category development --description "Defines unit, integration, and E2E testing patterns"
```

### 3. Prompt Your AI Agent
- **Start or resume work**:
  > Load `context-bank/projects/my-app/SESSION.md` and continue from Step 1 of Next Steps.
- **Run a specific skill**:
  > Follow `skills-bank/categories/development/code-review.md` to review this PR.
- **Save state before ending or compacting**:
  > Follow `skills-bank/categories/automation/context-handoff.md` and update `SESSION.md`.

## Available Skills

| ID | Category | Description | File |
|----|----------|-------------|------|
| `code-review` | `development` | Systematic code review checklist and structured feedback | [code-review.md](skills-bank/categories/development/code-review.md) |
| `debug-production` | `development` | Structured root-cause debugging for production & runtime issues | [debug-production.md](skills-bank/categories/development/debug-production.md) |
| `api-design` | `development` | REST/GraphQL/RPC contract design, errors, pagination, and versioning | [api-design.md](skills-bank/categories/development/api-design.md) |
| `frontend-design` | `development` | Intentional UI direction, React/Next.js performance, and WCAG a11y | [frontend-design.md](skills-bank/categories/development/frontend-design.md) |
| `software-architecture` | `development` | Quality drivers, Mermaid C4, Clean Architecture, trade-offs, and ADRs | [software-architecture.md](skills-bank/categories/development/software-architecture.md) |
| `security-audit` | `analysis` | Context mapping, insecure defaults, OWASP/STRIDE, SAST, and PoC triage | [security-audit.md](skills-bank/categories/analysis/security-audit.md) |
| `context-handoff` | `automation` | Tiered context loading and compact `SESSION.md` cross-session handoff | [context-handoff.md](skills-bank/categories/automation/context-handoff.md) |

## Validation

Run the integrity check locally (requires Python 3.9+):

```bash
python3 scripts/validate.py
```

It validates all JSON files, ensures `skills-bank/index.json` matches every skill on disk (including YAML `id`/`category`), verifies `context-bank/index.json` paths, and enforces the `<= 120`-line cap on `SESSION.md` files.
