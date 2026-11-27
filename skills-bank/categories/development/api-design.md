---
id: api-design
name: "API Design & Contract Review"
version: "1.0.0"
category: "development"
tags: ["api", "rest", "graphql", "contracts", "openapi", "pagination", "idempotency"]
description: "Designs and evaluates consistent, backward-compatible REST, GraphQL, and RPC API contracts"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# API Design & Contract Review

## Purpose
Ensures APIs are predictable, secure, evolvable, and pleasant to consume—whether building new endpoints or reviewing existing contracts. Prevents breaking changes, inconsistent error payloads, unbounded list responses, and unsafe retries.

## Instructions

1. **Clarify Consumers, Operations & Invariants**:
   - Identify who calls the API (browser SPA, mobile app, internal service, external webhook/partner) and auth requirements.
   - List core resources/commands, expected traffic, and whether mutations must be **idempotent**.

2. **Model Clean Resources & Semantics (REST / HTTP)**:
   - Use plural nouns for collections (`/api/v1/orders`, `/api/v1/orders/{orderId}`) and standard HTTP methods (`GET` safe/idempotent, `POST` create/action, `PUT` full replace, `PATCH` partial update, `DELETE` remove).
   - Return accurate status codes: `200`, `201` (+ `Location`), `204`, `400`/`422` (validation), `401` (unauthenticated), `403` (forbidden), `404`, `409` (conflict/idempotency mismatch), `429` (rate limit), `5xx`.

3. **Standardize Errors (RFC 7807 Problem Details)**:
   - Use one consistent error envelope across all endpoints (`type`, `title`, `status`, `detail`, `instance`, plus safe `code` and field `errors[]` without leaking stack traces or internals).

4. **Enforce Pagination, Filtering & Bounds**:
   - Never return unbounded arrays from list endpoints.
   - Prefer **cursor-based pagination** (`?cursor=...&limit=20` with `maxLimit`, e.g., `100`) for large/dynamic datasets; use offset pagination only for small, static admin tables.
   - Document allowed sort/filter fields explicitly (reject unknown fields with `400`).

5. **Design for Safety, Retries & Evolution**:
   - Support `Idempotency-Key` on payment, order, or critical `POST` mutations.
   - Enforce schema validation (Zod / JSON Schema / Pydantic) on path params, query, headers, and body.
   - Avoid breaking changes: additive fields are backward-compatible; breaking changes require versioning (`/v2/` or content negotiation) and deprecation headers.

## API Review Checklist

- [ ] Resource naming, HTTP verbs, and status codes follow standard semantics
- [ ] All inputs validated with explicit size/length/enum bounds
- [ ] AuthN and server-side AuthZ/ownership checks defined for every endpoint
- [ ] Consistent error format (RFC 7807) with zero leaked stack traces
- [ ] List endpoints enforce pagination and bounded `limit`
- [ ] Critical mutations support idempotency and rate limiting

## Expected Inputs
- **Feature or Spec**: Domain operations, entities, or existing OpenAPI/router files
- **Consumers & Constraints**: Public vs. internal, auth model, SLA/latency targets

## Outputs
- **Endpoint / Schema Specification**: Routes, methods, request/response schemas, status codes
- **Error & Pagination Contract**: Standard error examples and pagination envelope
- **Security & Evolvability Notes**: AuthZ rules, idempotency, rate limits, and versioning plan

## Examples

### Example 1: Order Creation & Listing Contract
```markdown
POST /api/v1/orders
Headers: Authorization: Bearer <token>, Idempotency-Key: <uuid>
Request: { "items": [{ "productId": "prod_123", "quantity": 2 }] }
Responses:
- 201 Created: { "id": "ord_456", "status": "pending", "totalCents": 4000 }
- 409 Conflict: RFC 7807 { "code": "IDEMPOTENCY_CONFLICT", "status": 409, ... }
- 422 Unprocessable Entity: RFC 7807 { "code": "VALIDATION_ERROR", "errors": [...] }

GET /api/v1/orders?cursor=ord_456&limit=20
Response 200 OK: { "data": [...], "pageInfo": { "nextCursor": "ord_436", "hasMore": true } }
```

## Notes & Considerations
- Pair with `software-architecture` for system boundaries and `security-audit` for IDOR/BOLA and injection checks.
- Keep public contracts documented in `docs/technical-manual.md` (or OpenAPI spec).

## Changelog
| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2026-11-26 | Initial creation covering REST/HTTP semantics, RFC 7807 errors, pagination, and idempotency |
