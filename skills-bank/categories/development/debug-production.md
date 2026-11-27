---
id: debug-production
name: "Debug Production Issues"
version: "1.0.0"
category: "development"
tags: ["debugging", "production", "troubleshooting", "root-cause", "incidents"]
description: "Structured root-cause methodology for diagnosing and resolving production and runtime issues"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# Debug Production Issues

## Purpose
Prevents guesswork and symptom-patching during incidents or tough bugs. Enforces a disciplined loop—**triage -> isolate -> reproduce -> root cause -> minimal fix -> regression test**—while protecting sensitive production data and preserving service stability.

## Instructions

1. **Triage & Stabilize First**:
   - Identify **impact & blast radius**: affected endpoints/jobs, user subset, error rate, and when it started (correlate with recent deploys, config/env changes, migrations, or dependency updates).
   - If production is actively degraded, prioritize mitigation (rollback, feature flag disable, rate limit) before deep refactoring.

2. **Gather Hard Evidence (Never Guess)**:
   - Inspect exact error messages, stack traces, `correlationId` / request IDs, HTTP status codes, and structured logs.
   - Check resource signals: DB connection pools, timeouts, memory/CPU spikes, queue depth, or third-party status.
   - Redact PII, tokens, and secrets from any logs or findings shared in chat.

3. **Isolate & Reproduce**:
   - Narrow down the failing boundary (`presentation` -> `application` -> `domain` -> `infrastructure`).
   - Create a **minimal deterministic reproduction** (failing unit/integration test or exact curl/input payload) before editing production code.

4. **Form & Test Hypotheses**:
   - List top 2–3 plausible causes and check one variable at a time.
   - Inspect recent diffs (`git log -n 10 --oneline`, `git diff`) around the failing symbol.
   - Look for classic failure modes: unhandled `null`/`undefined`, timezone/DST drift, race conditions, N+1/timeouts, missing env vars, stale cache, or schema mismatch.

5. **Apply Minimal Fix & Verify**:
   - Fix the **root cause** (not just silencing the error with `try/catch` or fallbacks).
   - Keep the failing test in place and verify it passes after the fix alongside the full test, lint, and typecheck suite.
   - If the bug revealed an architectural constraint or operational trap, record a brief note in `decisions.md` or `SESSION.md`.

## Debugging Checklist

- [ ] Blast radius and recent changes (`deploy`/`config`/`migration`) checked
- [ ] Exact error, stack trace, or log line observed (zero assumptions)
- [ ] Minimal failing test or deterministic reproduction created before fixing
- [ ] Root cause explained clearly (why it happened, not just where)
- [ ] Regression test added and full test/typecheck suite passes

## Expected Inputs
- **Symptom**: Error message, stack trace, HTTP status, or unexpected behavior
- **Environment**: Local, staging, or production + runtime/recent changes
- **Logs / Code pointers** *(optional)*: `correlationId`, failing route/function, or recent commit hash

## Outputs
- **Root Cause Analysis**: Exact trigger, failing code path, and contributing factors
- **Minimal Patch**: Targeted fix with zero unrelated edits
- **Regression Test**: Deterministic test preventing recurrence
- **Prevention Note** *(for significant incidents)*: Monitoring, validation, or ADR update

## Examples

### Example 1: Intermittent 502 on Webhook Handler
```markdown
Input: "POST /webhooks/billing returns 502 after deploy v1.4.2 when payloads exceed ~120 KB."
Output:
1. Triage: Correlated with v1.4.2 where signature verification began reading raw body stream twice.
2. Reproduction: Integration test sending a 150 KB signed payload reproduces stream hang/502.
3. Root Cause: Middleware parsed JSON before the raw-body verifier, leaving the stream consumed.
4. Fix: Capture raw buffer once in route-scoped parser; verify HMAC with `timingSafeEqual`.
5. Verification: Regression test with 256 KB payload passes (`pnpm test:run`).
```

## Notes & Considerations
- Never disable TLS verification, auth checks, or input validation as a "quick fix".
- Never fabricate log lines or root causes without verifying them in files or tool output.

## Changelog
| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2026-11-26 | Initial creation with structured triage, reproduction, root-cause, and regression verification |
