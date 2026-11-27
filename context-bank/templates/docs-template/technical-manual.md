# Technical Manual: {{PROJECT_NAME}}

> Target audience: developers, architects, and maintainers.

## 1. System Architecture

- **Architectural style**: {{e.g., Modular Monolith / Clean Architecture / CLI}}
- **Key layers / modules**: {{e.g., `domain/`, `application/`, `infrastructure/`, `presentation/` or flat `src/`}}

*(Optional for Lite profile)*
```mermaid
C4Context
    title System Context - {{PROJECT_NAME}}
    Person(user, "User", "Primary user")
    System(app, "{{PROJECT_NAME}}", "Core system")
    Rel(user, app, "Uses")
```

## 2. Data Model *(if applicable — optional for Lite profile)*

| Entity | Responsibility | Key Fields / Indexes |
|--------|----------------|----------------------|
| `{{Entity}}` | | |

- **Migration strategy**: `{{e.g., versioned SQL migrations}}`

## 3. Contracts & Integrations

- **Endpoints / Commands**:
  - `{{METHOD /path}}` — description, auth requirement, request/response schema
- **Error format**: `{{e.g., RFC 7807 / structured AppError}}`
- **External integrations**: `{{none or list}}`

## 4. Critical Flows

1. **{{Flow Name}}**: step-by-step sequence from entry point to persistence/output.

## 5. Architecture Decisions (ADRs)

- See `decisions.md` (or `docs/adr/`).

## 6. Testing & Quality

- **Unit tests**: `{{command}}`
- **Integration / E2E tests**: `{{command}}`
- **Lint & Typecheck**: `{{command}}`

## 7. Security & Troubleshooting

- **Security controls**: input validation at boundaries, authN/authZ, timeouts, secrets via env vars.
- **Common diagnostics**:
  - `{{Error/Symptom}}` -> `{{Cause & fix}}`
