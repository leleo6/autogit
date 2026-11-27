# Architecture Decision Records (ADR)

Log of significant architectural decisions for this project.

## Format

Each ADR follows this structure:

```markdown
## ADR-<NNN>: <Short Title>

**Date**: YYYY-MM-DD
**Status**: Proposed | Accepted | Rejected | Superseded by ADR-<NNN>
**Context**: What problem are we facing
**Decision**: What we decided to do
**Consequences**: Pros, cons, risks
**Alternatives Considered**: What else we evaluated
```

---

## ADR-001: Example - ORM Selection

**Date**: 2026-11-26
**Status**: Accepted
**Context**: We need a PostgreSQL ORM for TypeScript. Options: Prisma, Drizzle, TypeORM, Kysely.
**Decision**: Use Prisma for end-to-end type-safety, built-in migrations, Prisma Studio, and strong DX.
**Consequences**:
- ✅ Auto-generated types
- ✅ Versioned migrations
- ⚠️ Larger bundle size in serverless
- ⚠️ Slightly higher cold start
**Alternatives Considered**:
- Drizzle: lighter, but less mature ecosystem
- Kysely: pure query builder, no built-in migrations

---

## ADR-002: Example - Authentication

**Date**: 2026-11-26
**Status**: Proposed
**Context**: The project requires auth (login, register, password reset, OAuth).
**Decision**: Use NextAuth.js (Auth.js) with Prisma adapter and providers: Credentials, Google, GitHub.
**Consequences**:
- ✅ Native Next.js integration
- ✅ JWT + DB sessions
- ✅ Extensible
**Alternatives Considered**:
- Clerk: managed, but recurring cost and vendor lock-in
- Lucia: lightweight, but more boilerplate
- Custom JWT: full control, but reinventing the wheel
