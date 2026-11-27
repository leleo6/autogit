# Global Coding Style

Preferred engineering conventions that apply across all projects unless a specific project overrides them.

## Core Principles
- **KISS > DRY > Complex Pattern**: do not introduce generic abstractions until you observe at least 3 real uses (*Rule of Three*).
- **Readability > Clever Code**: explicit, predictable code that is easy to debug at 3 a.m.
- **Functional Core, Imperative Shell**: keep business logic pure and deterministic (easy to unit-test without mocks) and push I/O (DB, HTTP, filesystem, clock) to the edges.
- **Early Returns / Guard Clauses**: validate preconditions and fail fast at the top; avoid unnecessary `else` branches and cap nesting at 2–3 levels.
- **Immutability by Default**: avoid mutating input parameters; return new values or mark fields `readonly`.
- **Comments**: explain *why* (invariants, external constraints, trade-offs), never *what* the code does. Use JSDoc/TSDoc on public contracts and APIs.

## TypeScript / JavaScript
Recommended baseline `tsconfig.json`: `strict: true`, `noUncheckedIndexedAccess: true`, `exactOptionalPropertyTypes: true`.

```typescript
// 1. Explicit types on public contracts; never `any` — use `unknown` + schema validation (Zod)
export interface UserService {
  getUser(id: UserId): Promise<User | null>;
  createUser(input: CreateUserInput): Promise<Result<User, AppError>>;
}

// 2. Branded types to prevent mixing incompatible IDs
export type UserId = string & { readonly __brand: unique symbol };
export const UserId = (id: string): UserId => id as UserId;

// 3. Result type and discriminated unions for expected domain/app errors
export type Result<T, E = AppError> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: E };

// 4. Exhaustive check with `never` when switching on union variants
function assertNever(value: never): never {
  throw new Error(`Unhandled variant: ${String(value)}`);
}

// 5. `as const satisfies` objects instead of runtime `enum`
export const ORDER_STATUS = {
  PENDING: 'pending',
  PAID: 'paid',
  CANCELLED: 'cancelled',
} as const;
export type OrderStatus = (typeof ORDER_STATUS)[keyof typeof ORDER_STATUS];
```

- **External Boundaries**: all JSON, query params, HTTP bodies, env vars, and third-party payloads enter as `unknown` and are validated with a schema (`zod`) before use.
- **No `console.log` in production**: use a structured logger (`pino`) with safe context (`correlationId`, zero PII or secrets).
- **No magic numbers/strings**: extract named constants with explicit units (e.g., `REQUEST_TIMEOUT_MS = 5_000`).

## Naming Conventions
| Type | Convention | Example |
|------|------------|---------|
| Variables / functions | `camelCase` (verbs for functions) | `getUserById`, `isTokenExpired` |
| Classes / Interfaces / Types | `PascalCase` | `UserService`, `CreateUserInput` |
| Global constants | `UPPER_SNAKE_CASE` | `MAX_RETRY_ATTEMPTS` |
| Files | `kebab-case` | `user-service.ts` |
| UI Components | `PascalCase` or framework-consistent `kebab-case` | `InvoiceTable.tsx` / `invoice-table.tsx` |
| Tests | `*.test.ts` / `*.spec.ts` | `user-service.test.ts` |

## Directory Structure (Clean / Modular)
```text
src/
├── domain/           # Pure business logic (entities, value objects, domain events, ports)
├── application/      # Use cases, commands, queries (orchestration without infra details)
├── infrastructure/   # External adapters (DB, HTTP, email, queue, storage)
├── presentation/     # Controllers, resolvers, UI components, CLI commands
└── shared/           # Shared utils, types, Result, AppError, constants
```
- **Dependency Rule**: `presentation` and `infrastructure` depend on `application` and `domain`; **`domain` must never import from `infrastructure` or `presentation`**.

## Frontend & UI (Summary Standard)
- Prefer **Server Components** and parallel fetching (`Promise.all`); use `'use client'` only on interactive leaf components.
- Avoid `useEffect` for derived state or duplicating server/cache fetches.
- Semantic HTML (`<button>`, `<label>`, `<main>`), visible focus rings (`:focus-visible`), and WCAG AA contrast.
- Always cover `loading`, `empty`, `error`, and responsive layouts with zero layout shift (CLS = 0).

## Secure-by-Default
- **Deny-by-default**: every private route/resolver enforces AuthN + explicit server-side AuthZ/ownership checks (`tenantId` / `userId`).
- **Zero trust on inputs**: 100% parameterized queries, no SQL/shell interpolation, XSS/SSRF/Path Traversal protection.
- **Timeouts & bounds**: every outbound HTTP call sets `AbortSignal.timeout(...)` and payload size limits.
- **Cryptography & secrets**: `argon2id`/`bcrypt` for passwords, `crypto.timingSafeEqual` for tokens/HMACs, zero secrets in code or logs.

## Performance & Concurrency
- Parallelize independent async operations (`Promise.all` / `Promise.allSettled`) instead of sequential `await`s.
- Prevent N+1 queries (use joins, selective includes, or DataLoader) and require pagination on collections.
- Clean up listeners, timers, and streams on teardown/cancellation (`AbortController`).

## Error Handling
```typescript
// Never use empty catch blocks; log safe context and preserve `cause`
try {
  await riskyOperation();
} catch (error) {
  logger.error({ err: error, operation: 'riskyOperation' }, 'Operation failed');
  throw new AppError('EXTERNAL_SERVICE_FAILED', 502, { cause: error });
}

export class AppError extends Error {
  constructor(
    public readonly code: string,
    public readonly statusCode: number,
    options?: { cause?: unknown; details?: Record<string, unknown> }
  ) {
    super(code, { cause: options?.cause });
    this.details = options?.details;
  }
  public readonly details?: Record<string, unknown>;
}
```

## Testing
- **AAA pattern**: Arrange, Act, Assert — independent and deterministic tests.
- Descriptive test names: `shouldReturn404WhenUserNotFound` or `returns error when invoice belongs to another tenant`.
- Test public behavior, not internal implementation details.
- Mock only external boundaries (third-party HTTP, clock); use **Testcontainers** or ephemeral real DBs for integration tests.

## Git Commits
```text
<type>(<scope>): <subject>

<body>

<footer>
```
Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `perf`, `security`.

## Project or Phase Completion Gate (Definition of Done)
No project or completed phase is done with passing code and tests alone. **Always** verify:
- [ ] Tests, lint, and typecheck pass with zero errors and no commented-out code or orphaned `TODO`s
- [ ] Root **`README.md`** created or updated (overview, stack, quick setup, commands, and links to `docs/`)
- [ ] **`docs/` folder** created or updated with all three manuals matching `context-bank/global/documentation-standards.md`:
  - `docs/technical-manual.md` (architecture, data model, contracts/APIs, ADRs, testing)
  - `docs/user-manual.md` (functional guide by roles/flows, common errors, FAQ)
  - `docs/deployment-manual.md` (infrastructure, env vars, CI/CD, migrations, smoke tests, rollback)
