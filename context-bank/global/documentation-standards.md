# Documentation & Phase Closure Standards

Mandatory rule for **every project** and **every completed phase** (MVP, milestone, sprint, or release): no phase or project is considered finished until delivery documentation is created or updated to match the actual state of the codebase.

Starter templates for the manuals live in `context-bank/templates/docs-template/`.

## Documentation Profiles (`Full` vs. `Lite`)

Choose the profile that fits the project type (and record it in `project.json` or `conventions.md`):

| Profile | Best For | Required Deliverables |
|---------|----------|-----------------------|
| **Full** *(default for apps/services)* | Web apps, APIs, SaaS, multi-service systems | `README.md` + `docs/technical-manual.md`, `docs/user-manual.md`, `docs/deployment-manual.md` |
| **Lite** *(scripts/CLIs/libraries)* | Small CLIs, libraries, automation scripts, prototypes | `README.md` (with usage examples & setup) + `docs/technical-manual.md` (concise architecture/API notes) |

## Mandatory Repository Layout (Full Profile)

```text
<project>/
├── README.md                     # Entry point, overview, quick setup, and docs map
└── docs/
    ├── technical-manual.md       # Technical Manual (architecture, code, data, APIs, ADRs)
    ├── user-manual.md            # User Manual (functional workflows, roles, FAQ)
    └── deployment-manual.md      # Deployment Manual (infra, env vars, CI/CD, rollback, runbook)
```

> Note: If a manual grows large, split details into subfolders under `docs/` (e.g., `docs/adr/`, `docs/api/`), keeping them linked from the three core manuals and from `README.md`.

---

## 1. `README.md` (Project Root)

Must enable any developer or stakeholder to understand the project and run it locally in under 5 minutes.

### Minimum Sections:
1. **Title & Overview**: Problem solved and current scope.
2. **Project Status / Completed Phases**: Which phases are complete and what each delivers.
3. **Tech Stack**: Language, framework, database, and core tooling.
4. **Prerequisites & Quick Setup**: Exact runtime versions (`Node`, `Python`, `Docker`, etc.) and step-by-step install commands.
5. **Environment Variables**: Reference to `.env.example` (never expose real secrets).
6. **Core Commands**: Dev, build, test, lint, and migrations.
7. **Documentation Index**: Direct links to:
   - [Technical Manual](docs/technical-manual.md)
   - [User Manual](docs/user-manual.md)
   - [Deployment Manual](docs/deployment-manual.md)

---

## 2. `docs/technical-manual.md` (Technical Manual)

Targeted at developers, architects, and maintainers.

### Mandatory Content:
1. **System Architecture**:
   - Up-to-date C4 diagrams (Context and Container in Mermaid).
   - Folder layout and layer responsibilities (`domain`, `application`, `infrastructure`, `presentation`).
2. **Data Model**:
   - Core entities, relationships, critical indexes, and migration strategy.
3. **Contracts & Integrations**:
   - Key endpoints/events, authentication/authorization, error format (e.g., RFC 7807), and external integrations.
4. **Critical Flows**:
   - Sequence diagrams or detailed walkthroughs for core workflows (auth, payments, async jobs, etc.).
5. **Technical Decisions (ADRs)**:
   - Summary and links to `decisions.md` or `docs/adr/`.
6. **Testing & Quality**:
   - How to run unit, integration, and E2E tests, expected coverage, and linters.
7. **Security & Technical Troubleshooting**:
   - Implemented controls (validation, rate limiting, RBAC) and common error diagnostics.

---

## 3. `docs/user-manual.md` (User Manual)

Targeted at end users, operators, or product administrators. Clear, task-oriented language.

### Mandatory Content:
1. **Introduction & Scope**: What the system enables users to accomplish.
2. **Roles & Permissions**: Capabilities per user role.
3. **Getting Started**: Access, sign-up/login, and initial setup.
4. **Step-by-Step Feature Guide**:
   - Core workflows with numbered steps, expected outcomes, and visible validations.
   - Common use cases delivered in the current phase.
5. **Error Messages & Troubleshooting**: What common warnings/errors mean and how to resolve them.
6. **FAQ** and support channels.

---

## 4. `docs/deployment-manual.md` (Deployment & Operations Manual)

Targeted at DevOps, SRE, or anyone responsible for deploying, upgrading, or operating the system.

### Mandatory Content:
1. **Infrastructure Architecture & Prerequisites**:
   - Required services (DB, cache, storage, queues, DNS/SSL), ports, and minimum resources (CPU/RAM/disk).
2. **Configuration & Secrets**:
   - Complete environment variable table (name, description, safe example, required flag).
   - Where and how secrets are managed (Vault, Doppler, GitHub Secrets, etc.).
3. **Step-by-Step Build & Deployment**:
   - Deployment with Docker / Docker Compose / Kubernetes / PaaS.
   - CI/CD pipeline (checks enforced and deployment triggers).
4. **Production Database & Migrations**:
   - Safe execution order (backup -> migrate -> deploy -> verify).
5. **Post-Deployment Verification (Smoke Tests)**:
   - Healthchecks (`/health`, `/ready`), expected logs, and minimal smoke test checks.
6. **Rollback, Backups & Monitoring**:
   - Exact application and DB rollback procedure.
   - Backup/restore policy, alerts, and key metrics.

---

## Project or Phase Completion Gate (Definition of Done)

Before marking any phase or project complete, verify:
- [ ] `README.md` updated with new capabilities, scripts, and links to `docs/`
- [ ] `docs/technical-manual.md` reflects current architecture, DB schema, and APIs
- [ ] `docs/user-manual.md` documents all new user-facing features
- [ ] `docs/deployment-manual.md` covers new env vars, migrations, and deploy/rollback steps
- [ ] No broken links or outdated commands anywhere in the documentation
