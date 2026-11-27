---
id: security-audit
name: "Security Audit & Threat Modeling"
version: "2.0.0"
category: "analysis"
tags: ["security", "owasp", "threat-modeling", "stride", "cvss", "appsec", "sast"]
description: "Executes deep security audits with context mapping, OWASP, STRIDE threat modeling, SAST, and verification"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# Security Audit & Threat Modeling

## Purpose
Executes rigorous, low-false-positive security audits combining **Trail of Bits** methodologies (`audit-context-building`, `insecure-defaults`, `differential-review`), **OWASP Top 10 / ASVS**, **STRIDE threat modeling**, **CVSS v4.0 scoring**, and **agentic/LLM security**. Enforces building real architectural security context before hunting bugs and requires reproducible evidence for every reported vulnerability.

## Instructions

1. **Phase 1 — Build Security Context (`audit-context-building`)**:
   - **Do not report vulnerabilities yet.** First map out:
     - **Critical assets**: PII, credentials, tokens, financial balances, secrets.
     - **Attack surface & Entry Points**: HTTP routes, GraphQL, WebSockets, webhooks, queues, CLI, uploads, parsers.
     - **Trust Boundaries**: where privilege levels change (public -> authenticated -> admin -> internal service).
     - **Security invariants**: rules that must *always* hold (e.g., "a user can only access resources within their `tenantId`", "every webhook signature is verified before parsing").

2. **Phase 2 — Insecure Defaults Sweep (`insecure-defaults`)**:
   - Hunt for **fail-open** patterns where an omission or default value disables security:
     - Endpoints missing explicit AuthN/AuthZ middleware (permit-all by default).
     - Missing timeouts, `rejectUnauthorized: false` / disabled TLS verification, commented-out or conditional signature checks.
     - CORS `origin: "*"` combined with `credentials: true`, cookies missing `HttpOnly`/`Secure`/`SameSite`.
     - Hardcoded secrets, default keys, `DEBUG=true` flags, or stack traces exposed in production.
   - Verify every candidate in context to eliminate false positives before reporting.

3. **Phase 3 — Differential Review & Vulnerability Analysis (`differential-review` + OWASP)**:
   - When auditing a PR/diff, assess the **blast radius** across authentication, authorization, payments, and parsers.
   - Audit systematically against **OWASP Top 10 / ASVS**:
     - **Broken Access Control (IDOR / BOLA)**: are ownership and tenant checks enforced server-side on *every* query and mutation, not just in UI or JWT claims?
     - **Injection**: SQL/NoSQL (parameterized queries/safe ORM), OS command (`exec`/`spawn` with shell), SSTI, XSS (DOM sinks like `dangerouslySetInnerHTML`/`innerHTML`), Path Traversal.
     - **Authentication, Sessions & Cryptography**: password hashing (`argon2id`/`bcrypt`), JWT (`alg` pinned, short expiry, refresh token rotation), constant-time comparison (`timingSafeEqual`), CSPRNG (`crypto.randomBytes`).
     - **SSRF & Deserialization**: strict validation of user-supplied URLs against private/metadata IPs (`169.254.169.254`), upload size limits and magic-byte validation.
     - **Supply Chain & CI/CD**: outdated vulnerable packages, missing lockfile integrity, workflows with excessive permissions (`permissions: write-all`), or secrets leaked in logs.
     - **Agentic / AI Security (if applicable)**: check for the **"Lethal Trifecta"** (private data access + untrusted content/prompt injection exposure + external egress/actions without isolation or confirmation).

4. **Phase 4 — STRIDE Threat Modeling (for designs or critical modules)**:
   - Evaluate each trust boundary for:
     - **S**poofing (identity/webhook impersonation)
     - **T**ampering (payload, parameter, or DB manipulation)
     - **R**epudiation (missing immutable audit logs on sensitive actions)
     - **I**nformation Disclosure (PII leaks, tokens in URLs/logs, verbose errors)
     - **D**enial of Service (ReDoS, unbounded payloads, missing rate limits/pagination)
     - **E**levation of Privilege (IDOR, mass assignment, horizontal/vertical escalation)

5. **Phase 5 — Deterministic Tooling (SAST/SCA) & Verification**:
   - When the environment allows, run deterministic scanners before concluding:
     - SAST: `semgrep --config=auto` or targeted rulesets
     - Secrets: `gitleaks detect --no-git`
     - Dependencies: `pnpm audit` / `npm audit` / `trivy fs .`
   - **Verification Rule**: for every Critical or High finding, provide the exact exploitation path (PoC or regression test that fails before the patch and passes after).

6. **Phase 6 — CVSS v4.0 Triage & Remediation**:
   - Classify each confirmed finding as **Critical / High / Medium / Low / Informational** (with CWE/OWASP reference and impact/exploitability rationale).
   - Provide minimal, secure remediation code and verification steps.

## Quick Audit Checklist

### Authentication, Authorization & Data
- [ ] Deny-by-default across all routes and resolvers
- [ ] Server-side `tenantId` / `ownerId` validation (never trust client-supplied IDs)
- [ ] Zero secrets, tokens, or PII in code, git history, or logs
- [ ] Passwords hashed with `argon2id`/`bcrypt`; tokens and HMACs compared with `timingSafeEqual`

### Inputs, Network & Configuration
- [ ] Strict schema validation on all inputs (Zod/Valibot/JSON Schema) with length bounds
- [ ] 100% parameterized queries; zero string interpolation in SQL or shell commands
- [ ] SSRF protection on user-triggered fetches + strict timeouts on HTTP clients
- [ ] Security headers (CSP, HSTS, X-Content-Type-Options) and rate limiting on auth/public APIs
- [ ] Dependency and secret scans free of open critical findings

## Expected Inputs
- **Scope**: Repository, module, PR/diff, or architecture design to audit
- **Stack & Environment**: Language, framework, DB, cloud provider, exposure (public/internal)
- **Critical Assets**: Which data or actions carry the highest impact if compromised

## Outputs
- **Context & Threat Map**: Entry points, trust boundaries, invariants, and STRIDE table
- **Verified Findings Report**: Ordered by severity (Critical -> Low), with `file:line`, CWE/OWASP, attack vector, impact, suggested patch, and verification test
- **SAST/SCA Results** *(if tools were executed)*: Clean summary stripped of false positives

## Examples

### Example 1: Verified Finding (IDOR + Fail-Open)
```markdown
### [CRITICAL] BOLA / IDOR on invoice download (`src/routes/invoices.ts:42`)
- **Category**: OWASP API1:2023 / CWE-639 | **STRIDE**: Information Disclosure / Elevation of Privilege
- **Context / Evidence**: `GET /api/invoices/:id` queries `prisma.invoice.findUnique({ where: { id } })` after checking only that a session exists, without enforcing `organizationId === session.orgId`.
- **Impact**: Any authenticated user can enumerate and download PDF invoices belonging to other organizations.
- **Remediation**:
  ```typescript
  const invoice = await prisma.invoice.findFirst({
    where: { id, organizationId: session.orgId },
  });
  if (!invoice) return reply.code(404).send({ error: 'NOT_FOUND' });
  ```
- **Verification**: Add an integration test where `userB` (org B) requests `invoiceA` (org A) and receives `404`.
```

### Example 2: Agentic Security Review
```markdown
Input: "Agent that reads incoming emails and executes SQL queries + outbound webhooks."
Output: Lethal Trifecta alert (private data + untrusted input + external egress).
Required controls: isolate the email reader into a read-only/low-privilege role, enforce parameterized read-only SQL allowlists, and require human confirmation or domain allowlisting before outbound webhook calls.
```

## Notes & Considerations
- Never fabricate file lines, CVEs, or scan results that you did not directly read or run.
- Prioritize **precision over volume**: 3 verified real findings are worth more than 20 speculative guesses.
- References: Trail of Bits Skills (`audit-context-building`, `insecure-defaults`, `differential-review`), OWASP Top 10 / ASVS, OWASP Agentic Skills Top 10, CVSS v4.0.

## Changelog
| Version | Date | Changes |
|---------|------|---------|
| 2.0.0 | 2026-11-26 | Upgraded to comprehensive audit: Trail of Bits (context-building, insecure-defaults, diff review), OWASP/ASVS, STRIDE, agentic security, and verification |
| 1.0.0 | 2026-11-26 | Initial catalog entry |
