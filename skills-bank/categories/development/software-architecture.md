---
id: software-architecture
name: "Software Architecture & System Design"
version: "1.0.0"
category: "development"
tags: ["architecture", "system-design", "c4", "adr", "clean-architecture", "trade-offs"]
description: "Designs scalable architectures using quality drivers, C4 modeling, trade-off matrices, Clean Architecture, and ADRs"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# Software Architecture & System Design

## Purpose
Guides the agent to act as a **Principal Software Architect** before writing complex code or making hard-to-reverse structural choices. Prevents premature complexity (unnecessary microservices, hollow abstractions) and unclear boundaries through quality attribute analysis, Mermaid C4 modeling, explicit trade-off comparison, and formal ADRs.

## Instructions

1. **Problem Framing & Architectural Drivers**:
   - Extract or infer critical functional requirements and **quality attributes (NFRs)**:
     - **Scale**: Read/Write RPS, traffic spikes, data volume and annual growth.
     - **Performance & Availability**: Latency SLOs (p95/p99), SLA (e.g., 99.9%), RTO/RPO.
     - **Consistency**: Strong (ACID) vs. eventual (PACELC / CAP).
     - **Constraints**: Budget, team size, regulatory compliance, current stack.
   - If key scale or constraint figures are missing, state explicit assumptions before designing.

2. **Architectural Style & Domain Boundaries**:
   - Apply **KISS and evolutionary design**: start with a **Modular Monolith** with strict domain boundaries unless there is a verifiable reason to distribute (extreme independent scaling, fault/security isolation, or large autonomous teams).
   - Enforce layer and dependency direction (**Clean / Hexagonal Architecture**):
     - `domain/` (entities, value objects, pure business rules — zero external dependencies)
     - `application/` (use cases, ports/interfaces, orchestration)
     - `infrastructure/` (DB, HTTP, queues, third-party adapters)
     - `presentation/` (controllers, resolvers, UI/CLI)
   - Identify transactional boundaries, module contracts, and domain events.

3. **C4 Modeling in Mermaid (Progressive Abstraction)**:
   - **Level 1 (`C4Context`)**: human actors, primary system boundary, and external systems.
   - **Level 2 (`C4Container`)**: web apps, APIs, workers, databases, caches, and message brokers with protocols.
   - **Level 3 (`C4Component`)**: only for the most complex or critical container, showing internal modules and interfaces.

4. **Comparative Trade-off Analysis**:
   - Evaluate at least **2–3 viable options** (e.g., Modular Monolith vs. Microservices; Polling vs. Webhooks vs. Event Bus; SQL vs. NoSQL).
   - Compare options in a table across: operational complexity, latency, consistency, cost, testability, and **reversibility** (*two-way door* vs. *one-way door*).

5. **Failure Modes, Resilience & Operability**:
   - Identify single points of failure (SPOFs) and graceful degradation paths.
   - Specify explicit controls: **idempotency** on mutations/webhooks, strict **timeouts**, **retries with exponential backoff + jitter**, **circuit breakers**, **rate limiting/backpressure**, and zero-downtime migration/rollback strategy.
   - Define minimum observability: structured logs with `correlationId`, RED/USE metrics, and distributed tracing.

6. **Document in ADRs (Architecture Decision Records)**:
   - For every significant structural choice, produce an ADR compatible with `context-bank/templates/project-template/decisions.md` (`ADR-NNN`, Date, Status, Context, Decision, Positive/Negative Consequences, Alternatives Considered).

## Architecture Review Checklist

### Domain & Coupling
- [ ] Dependencies point inward (`infrastructure` -> `application` -> `domain`)
- [ ] Each module/service owns its data (no shared tables coupling separate domains)
- [ ] Explicit boundary contracts (DTOs, validated schemas, versioned events)
- [ ] Complexity justified by real drivers (no premature distribution)

### Data, Resilience & Scale
- [ ] Consistency and idempotency strategy defined for critical operations
- [ ] All external calls enforce timeouts, bounded retries, and partial-failure handling
- [ ] Caching and invalidation strategy documented (where applicable)
- [ ] Bottlenecks and SPOFs identified with mitigation plans

### Evolution & Governance
- [ ] C4 diagrams match the proposed codebase/stack
- [ ] Trade-offs and risks captured in ADRs
- [ ] Testing strategy defined (pure domain unit tests, Testcontainers/fake integration, contract tests)

## Expected Inputs
- **System or change goal**: What is being built, refactored, or scaled
- **Technical context**: Stack, team size, current infrastructure (check `context-bank` if available)
- **Drivers / Constraints**: Expected traffic, SLAs, budget, compliance, or deadlines

## Outputs
- **Drivers & Assumptions Summary**: Quantified NFRs and key constraints
- **C4 Diagrams (Mermaid)**: `C4Context`, `C4Container` (and `C4Component` if valuable)
- **Trade-off Matrix**: Clear comparison of alternatives and justification
- **ADRs**: Records ready to store in `decisions.md` or `docs/adr/`
- **Failure & Resilience Plan**: Failure modes, mitigations, and suggested directory layout

## Examples

### Example 1: Payment & Webhook Processing Architecture
```markdown
Input: "We need to process Stripe payments and send invoices/notifications without blocking checkout. 50 req/s peak."

Output (excerpt):
1. Drivers: 50 RPS peak (low/medium scale), strong consistency on payment state, zero lost webhooks, mandatory idempotency.
2. Decision: Modular Monolith (API + async Worker) using Transactional Outbox in PostgreSQL instead of Kafka + 4 microservices.
3. C4 Diagram:
```
```mermaid
C4Container
    title Containers - Payments Module
    Person(user, "Customer", "Completes checkout")
    Container(api, "Core API", "TypeScript / Fastify", "Validates order and initiates checkout")
    ContainerDb(db, "PostgreSQL", "PostgreSQL 16", "Orders, payments, and outbox table")
    Container(worker, "Outbox Worker", "Node Worker", "Publishes events and generates invoices")
    System_Ext(stripe, "Stripe", "Payment gateway and webhooks")

    Rel(user, api, "POST /checkout", "HTTPS")
    Rel(api, db, "Persists order + outbox (ACID)", "SQL")
    Rel(stripe, api, "Webhook payment_intent.succeeded", "HTTPS")
    Rel(worker, db, "Polls pending events and marks processed", "SQL")
```
```markdown
4. ADR-003: Use PostgreSQL Outbox table instead of a distributed broker initially (high reversibility; avoids dual-write without operating Kafka).
```

## Notes & Considerations
- Integrates directly with `context-bank/templates/project-template/decisions.md` and `context-bank/global/coding-style.md` (`domain/`, `application/`, `infrastructure/`, `presentation/`).
- For detailed endpoint contracts after defining architecture, chain with `api-design` and document them in `docs/technical-manual.md` per `context-bank/global/documentation-standards.md`.
- Good architecture maximizes the number of decisions that can be deferred or reversed cheaply.

## Changelog
| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2026-11-26 | Initial creation with quality drivers, Mermaid C4, Clean Architecture, trade-offs, and ADRs |
