---
id: code-review
name: "Code Review"
version: "1.0.0"
category: "development"
tags: ["review", "quality", "best-practices", "pull-request"]
description: "Performs systematic code reviews following a comprehensive quality checklist"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# Code Review

## Purpose
Provides a consistent and thorough framework for reviewing Pull Requests, ensuring quality, maintainability, and absence of obvious bugs before merging.

## Instructions

1. **Understand the context**: Read the PR description, related issues, and proposed changes
2. **Check tests**: Verify that new/updated tests exist and pass
3. **Static analysis**: Look for style, typing, and complexity issues
4. **Business logic**: Validate that the implementation meets requirements
5. **Security**: Look for common vulnerabilities (injection, auth, secrets)
6. **Performance**: Identify N+1 queries, inefficient loops, and memory issues
7. **Documentation**: Check that README, comments, and changelog are updated
8. **Structured feedback**: Comment using conventions (`nit:`, `suggestion:`, `question:`, `blocker:`)

## Review Checklist

### Functionality
- [ ] The code does what it is supposed to do
- [ ] Edge cases handled (null, empty, bounds, concurrency)
- [ ] Appropriate error handling (try/catch, result types, status codes)

### Code Quality
- [ ] Clear and consistent naming (variables, functions, classes)
- [ ] Small, single-responsibility functions
- [ ] No duplicated code (DRY)
- [ ] Reasonable cyclomatic complexity (< 10 per function)
- [ ] No dead code or commented-out code

### Testing
- [ ] Unit tests for new logic
- [ ] Integration tests for critical flows
- [ ] Coverage ≥ 80% on new code
- [ ] Deterministic and fast tests

### Security
- [ ] Input validation and sanitization
- [ ] No hardcoded secrets (API keys, passwords)
- [ ] Proper AuthZ/AuthN on endpoints
- [ ] Injection protection (SQL, XSS, command)
- [ ] Rate limiting on public APIs

### Performance
- [ ] Optimized DB queries (indexes, no N+1)
- [ ] No memory leaks (event listeners, subscriptions)
- [ ] Pagination on large lists
- [ ] Appropriate caching

### Architecture
- [ ] Separation of concerns respected
- [ ] Dependencies point inward (clean architecture)
- [ ] No unnecessary coupling
- [ ] Patterns consistent with the codebase

## Comment Conventions

| Prefix | Meaning |
|--------|---------|
| `blocker:` | Must be fixed before merge (bug, security, breaking change) |
| `suggestion:` | Recommended improvement, non-blocking |
| `nit:` | Minor detail (style, typo, naming) |
| `question:` | Question about implementation, asks for clarification |
| `praise:` | Good pattern, elegant solution |

## Feedback Example

```markdown
## Summary
Nice work refactoring the payments service. Splitting `PaymentProcessor` and `RefundHandler` improves testability.

### Comments

**blocker:** `src/payments/stripe.ts:45` - The webhook does not verify the Stripe signature. This allows event spoofing. Add `stripe.webhooks.constructEvent()`.

**suggestion:** `src/payments/service.ts:12` - Consider returning `Result<T, E>` instead of throwing exceptions for expected validation errors.

**nit:** `src/payments/types.ts:8` - `userId` should be `UserId` (branded type) for consistency with the rest of the codebase.

**question:** `src/payments/refund.ts:30` - Why a 30-day refund limit? Is this a business requirement or configuration?

**praise:** `tests/payments/integration.test.ts` - Great edge case coverage (partial refund, idempotency, currency mismatch).
```

## Expected Inputs
- **PR URL / diff**: Link to the Pull Request or direct diff
- **Context**: Feature/fix description, related issues
- **Tech stack**: Language, framework, database (for specific context)

## Outputs
- **Executive summary**: Overall status (Approved / Changes Requested / Comment)
- **Comment list**: Categorized by severity
- **Completed checklist**: What was reviewed and what does not apply

## Notes
- Prioritize blockers > suggestions > nits
- If there are many nits, group them into a single general comment
- Ask before assuming: `question:` prevents misunderstandings
- Approve with confidence only if tests ran locally or CI passed
