---
id: frontend-design
name: "Frontend Design & Engineering"
version: "1.0.0"
category: "development"
tags: ["frontend", "ui-ux", "react", "nextjs", "css", "accessibility", "performance"]
description: "Designs and implements frontend interfaces with intentional aesthetic direction, React/Next.js performance, and WCAG accessibility"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# Frontend Design & Engineering

## Purpose
Eliminates generic "AI slop" interfaces (repetitive card grids, default blue-purple gradients, uninspired default fonts, and network waterfalls) by combining **intentional design direction** (Anthropic `frontend-design` standard) with **production performance and accessibility engineering** (Vercel `vercel-react-best-practices` and `web-design-guidelines`). Use when building or refactoring screens, design systems, landing pages, dashboards, or interactive components.

## Instructions

1. **Grounding & Aesthetic Direction (before writing code)**:
   - Identify the target user, primary screen job, and an explicit visual tone (e.g., *editorial minimal*, *precision technical*, *refined SaaS*, *clean brutalist*, *warm organic*).
   - Define **what visual anchor will make the interface memorable** and commit to a cohesive direction.
   - **Avoid default clichés**: generic blue/purple gradients on white, default `Inter`/`Roboto`/`Arial` without brand justification, identical centered 3-card grids, `→` arrows on every button, or decorative `ALL CAPS` eyebrow labels everywhere.

2. **Design Blueprint (Tokens + Layout)**:
   - Define 4–6 semantic color tokens using CSS Custom Properties (`--bg`, `--surface`, `--text`, `--muted`, `--accent`, `--border`) with verified WCAG AA contrast (≥ 4.5:1 for normal text, ≥ 3:1 for large text and icons).
   - Pick a deliberate typography pairing (display/headings + body/UI + mono where applicable) and a clear modular scale.
   - Sketch the spatial composition (controlled asymmetry, clear focal hierarchy, intentional whitespace or density) and specify required states: `default`, `hover/focus`, `loading` (zero-CLS skeleton), `empty`, `error`, and `disabled`.

3. **Self-Critique the Blueprint**:
   - Review the plan against the brief: purge generic defaults, ensure visual hierarchy guides the user to the primary CTA or key metric in < 3 seconds, and verify mobile-first behavior.

4. **Production Performance Implementation (React / Next.js / Web)**:
   - **CRITICAL Priority — Eliminate Waterfalls (`async-`)**: parallelize independent requests with `Promise.all()`, start promises before conditional `await`s, and use granular `Suspense` boundaries for streaming.
   - **CRITICAL Priority — Bundle Size (`bundle-`)**: avoid importing heavy libraries wholesale on the client; use direct imports and lazy loading (`dynamic()` / `React.lazy`) for modals, editors, or charts loaded on demand.
   - **HIGH Priority — Server/Client Boundaries (`server-`)**: default to React Server Components (RSC); add `'use client'` only on leaf components requiring state, effects, or browser event APIs. Deduplicate per-request reads with `React.cache()` and serialize only minimal fields to the client.
   - **MEDIUM Priority — Re-renders & State (`rerender-`)**: colocate state as close as possible to where it is consumed; avoid `useEffect` for derived state or redundant client fetching when server/query cache applies.
   - **MEDIUM Priority — Layout & Paint (`rendering-`)**: reserve dimensions on images/containers to guarantee zero Cumulative Layout Shift (CLS = 0), animate only compositor properties (`transform`, `opacity`), and respect `@media (prefers-reduced-motion: reduce)`.

5. **Accessibility (a11y) & UX Audit**:
   - Use semantic HTML (`<header>`, `<main>`, `<nav>`, `<button>`, `<label>`), never `<div onClick>` without proper semantics and keyboard support.
   - Ensure full keyboard operability (`Tab`, `Enter`, `Space`, `Escape`, arrow keys in menus/tabs) and visible focus rings via `:focus-visible`.
   - Verify forms have associated `<label>`s, `aria-invalid`, `aria-describedby` for errors, and double-submit protection.

## Frontend Quality Checklist

### Aesthetics & Visual Design
- [ ] Clear, committed aesthetic direction (no generic template clichés)
- [ ] CSS tokens defined (`--bg`, `--surface`, `--text`, `--accent`, etc.) with light/dark support if applicable
- [ ] Characterful typography, clear hierarchy, and readable `line-height`
- [ ] Consistent spacing (4px/8px scale) and balanced spatial composition

### Web & React Performance
- [ ] Zero sequential waterfalls (`Promise.all` / parallel server prefetching)
- [ ] `'use client'` boundary minimized to interactive leaves
- [ ] Heavy imports deferred via `dynamic` / `lazy`
- [ ] Zero unnecessary `useEffect` for derived state or redundant fetching
- [ ] Images sized with explicit `width`/`height` or `aspect-ratio` (zero CLS)

### Accessibility & States
- [ ] Contrast ≥ 4.5:1 (text) and ≥ 3:1 (UI components)
- [ ] 100% keyboard navigable with visible `:focus-visible` indicator
- [ ] Proper ARIA attributes only where native HTML semantics fall short
- [ ] All states covered: loading, empty, actionable error, success, and mobile (360px+)

## Expected Inputs
- **Goal / Feature**: Screen, flow, or component to build or audit
- **Audience & Tone**: Brand or domain context (B2B, fintech, editorial, devtools, etc.)
- **Stack**: Framework (Next.js, React, Vue, Astro, HTML/CSS), styling system (Tailwind, CSS Modules), and existing UI primitives
- **Existing code or design** *(optional)*: Current files or screenshots/references to improve

## Outputs
- **Design Blueprint**: Chosen tone, CSS tokens (palette + typography), and layout concept
- **Clean, modular code**: Semantic, strongly typed (no `any`), accessible, waterfall-free components
- **Verification summary**: Checklist covering performance, a11y, and UI states

## Examples

### Example 1: Blueprint + Waterfall-Free RSC Component
```markdown
Input: "Build a SaaS billing dashboard in Next.js App Router + Tailwind."

Output (Blueprint):
- Direction: "Precision Financial Editorial" — warm stone background (#F7F6F2), crisp white surface (#FFFFFF), ink text (#141413), forest green accent (#1B5E42), hairline border (#E4E2DC).
- Typography: `Instrument Serif` or `Plus Jakarta Sans` for KPIs and headings, `IBM Plex Mono` with `tabular-nums` for amounts and dates.
- RSC Architecture:
  - `BillingPage` (Server Component) runs `Promise.all([getInvoices(), getSubscriptionSummary()])`.
  - `<InvoiceTable />` (Server) renders semantic table markup; only `<DownloadReceiptButton />` and `<PlanUpgradeDialog />` use `'use client'`.
```

### Example 2: Existing Component Audit
```markdown
Input: Component with chained `useEffect` fetches, `<div onClick>` modal trigger, and icon-only button without label.
Output:
1. [CRITICAL - Waterfall/RSC] Move initial fetch to Server Component or parallel query; remove `useEffect` derived state.
2. [CRITICAL - A11y] Replace `<div onClick>` with `<button type="button">`, add `aria-label="Close dialog"`, `Escape` handling, and focus trap.
3. [MEDIUM - UX] Add fixed-height loading skeleton and retryable error state.
```

## Notes & Considerations
- Grounded in `anthropics/skills` (`frontend-design`), `vercel-labs/agent-skills` (`vercel-react-best-practices`, `web-design-guidelines`), and WCAG 2.2 AA.
- Always respect existing project design systems and conventions before introducing new UI dependencies.
- In TypeScript projects, adhere to `context-bank/global/coding-style.md` (no `any`, clear naming, small components).

## Changelog
| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2026-11-26 | Initial creation combining intentional design direction, React/Next.js performance, and WCAG audit |
