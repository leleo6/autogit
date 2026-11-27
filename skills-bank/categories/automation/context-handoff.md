---
id: context-handoff
name: "Token Optimization & Session Handoff"
version: "1.0.0"
category: "automation"
tags: ["tokens", "context", "memory", "handoff", "session", "efficiency"]
description: "Minimizes token consumption via tiered context loading and preserves full task state across new sessions using compact SESSION.md handoffs"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []
---

# Token Optimization & Session Handoff

## Purpose
Solves two major AI workflow bottlenecks simultaneously: **token bloat** (re-reading huge files, loading irrelevant docs, verbose outputs) and **context loss** when starting a fresh session or compacting conversation history. Enforces **progressive context loading** during active work and maintains a ultra-compact **`SESSION.md`** state file for instant cold starts in new sessions.

## Instructions

### Part A — Saving Tokens During Active Work (Tiered Loading)

1. **Follow Progressive Disclosure (Load Only What You Need)**:
   - **Tier 0 (~150 tokens)**: Read `skills-bank/index.json` and `context-bank/index.json` only to locate relevant IDs and paths. Never bulk-load all skills or project files.
   - **Tier 1 (~600 tokens)**: Read `context-bank/projects/<project>/SESSION.md` (if present), `project.json`, and the single skill required for the current task.
   - **Tier 2 (On-demand only)**: Load `decisions.md`, `conventions.md`, `stack.md`, or `glossary.md` only when making architectural, naming, or domain-specific changes.

2. **Read Code Economically**:
   - Always **locate before reading**: run `rg -n` or `fd` first to find exact file paths, symbols, and line numbers.
   - Read **targeted line ranges** (`StartLine`/`EndLine`, ≤ 150 lines) instead of entire files unless the file is small (< 200 lines).
   - **Never re-read** files or line ranges already present in context unless they were modified.
   - Use **compact CLI outputs**: `git status -sb`, `git diff --stat`, `rg -l`, `--max-count`, `head`/`tail`.

3. **Keep Edits & Outputs Lean**:
   - Use targeted diffs/edits rather than rewriting whole files for small changes.
   - Offload broad multi-file exploration to subagents when available so raw search output does not pollute the main context window.
   - Reference `path/to/file.ts#L10-L35` in summaries instead of pasting large code blocks back into chat.

---

### Part B — Preserving Context Across New Sessions (`SESSION.md`)

Maintain one compact handoff file per active project at `context-bank/projects/<project>/SESSION.md` (or `<repo>/.ai/SESSION.md` if standalone).

#### Strict Size & Hygiene Rules
- **Hard cap: ≤ 120 lines (~800 tokens max)**. If it grows past 120 lines, prune finished minor steps and promote durable facts.
- **No code dumps or raw logs**: store exact file paths, symbol names, and line ranges instead.
- **Promote durable knowledge**:
  - Architectural choices -> `decisions.md`
  - New domain terms -> `glossary.md`
  - Finished phase/project deliverables -> `README.md` + `docs/{technical,user,deployment}-manual.md`

#### Required `SESSION.md` Structure

```markdown
# Session Handoff: <project-name>

- **Updated**: YYYY-MM-DD HH:MM
- **Branch**: <git-branch>
- **Phase / Milestone**: <e.g., Phase 2 - Auth & Billing>
- **Status**: <In Progress | Blocked | Ready for Review | Phase Complete>

## Current Goal
1-2 sentences describing the exact objective right now.

## Completed (Verified)
- [x] What was completed + exact test/build checks passed (e.g., `pnpm test:run` 42/42 passed)

## Next Steps (Ordered)
1. Exact next action + target file/symbol
2. Following action
3. Verification command to run

## Active Decisions & Gotchas (Session Delta)
- Non-obvious constraints, edge cases, or temporary workarounds discovered this session

## Hot Files (Read Only These First)
- `src/path/to/file.ts#L15-L60` — why it matters
- `tests/path/to/file.test.ts` — test coverage target

## Blockers / Open Questions
- None (or exact pending decision)

## Resume Prompt (Copy into New Session)
> Load `context-bank/projects/<project>/SESSION.md` and skill `<skill-id>`. Continue from Step 1 of Next Steps without re-scanning unrelated files.
```

---

### Part C — Session Start & Session End Protocols

#### 1. Starting a New Session (Cold Start in < 1,000 Tokens)
1. Read **only** `context-bank/projects/<project>/SESSION.md` first.
2. Read **only** the `Hot Files` line ranges listed there.
3. Start immediately on Step 1 of `Next Steps`—do not re-explore already mapped directories.

#### 2. Closing a Session or Before Compaction
Trigger this whenever: (a) the user is ending the session, (b) a milestone/phase wraps up, or (c) context usage grows large (e.g., before running `/compact`).
1. Update `SESSION.md` with verified progress, exact next steps, hot file pointers, and any blockers.
2. Prune stale items so `SESSION.md` stays under 120 lines.
3. Provide the **1-line Resume Prompt** to the user so they can open a clean session with zero context loss.

## Token-Saving Checklist
- [ ] Checked `index.json` before opening full skill/context files
- [ ] Used `rg`/`fd` before `read_file` and read only targeted line ranges
- [ ] Avoided pasting large files or verbose command logs into chat
- [ ] `SESSION.md` updated and kept ≤ 120 lines before ending/compacting
- [ ] Durable decisions promoted to `decisions.md` (not left cluttering `SESSION.md`)

## Expected Inputs
- **Mode**: `bootstrap` (start new session), `checkpoint` (save mid-session state), `handoff` (end session cleanly), or `audit` (reduce token usage in current workflow)
- **Project**: Project name in `context-bank/projects/` (or repo path)
- **Current state / changes** *(for checkpoint/handoff)*: What was just completed, tested, and what comes next

## Outputs
- **Updated `SESSION.md`**: Concise, <= 120-line state snapshot ready for a new session
- **Resume Prompt**: Ready-to-use prompt to bootstrap the next session with minimal tokens
- **Promotion Notes** *(if applicable)*: Reminders of durable facts moved to `decisions.md` or `docs/`

## Examples

### Example 1: End-of-Session Handoff
```markdown
Input: "Save our current progress so I can continue in a fresh session tomorrow."

Output:
1. Updates `context-bank/projects/my-app/SESSION.md` (68 lines):
   - Completed: `calculateTotals` + 14 Vitest unit tests passing (`pnpm test:run`).
   - Next Steps: (1) Wire `createOrderUseCase` in `src/application/commands/create-order.ts#L1-L40`, (2) Add integration test, (3) Update `docs/technical-manual.md`.
   - Hot Files: `src/domain/order/order-calculations.ts#L45-L98`, `src/application/commands/create-order.ts`.
2. Returns Resume Prompt:
   > Load `context-bank/projects/my-app/SESSION.md` and continue from Step 1 of Next Steps.
```

### Example 2: Cold Start in a Fresh Session
```markdown
Input: "Load `context-bank/projects/my-app/SESSION.md` and continue from Step 1."

Agent Behavior:
- Reads ONLY `SESSION.md` (~500 tokens) + `src/application/commands/create-order.ts` (~120 tokens).
- Skips reading `glossary.md`, `decisions.md`, and unrelated `src/presentation/` files.
- Begins implementing Step 1 immediately, saving ~80%+ initial context tokens.
```

## Notes & Considerations
- Pairs naturally with `/compact` when continuing inside the same long conversation, or with a fresh chat session using the generated Resume Prompt for maximum token savings.
- Keep `SESSION.md` ephemeral and operational; long-term architecture belongs in `decisions.md`, and end-of-phase user/tech/deploy docs belong in `README.md` + `docs/`.

## Changelog
| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2026-11-26 | Initial creation covering tiered context loading, economical reading, and `SESSION.md` cross-session handoff |
