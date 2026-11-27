# AI Agent Instructions

This repository is a personal AI engineering template built around two banks:
- `context-bank/`: global engineering standards, preferences, and per-project context.
- `skills-bank/`: reusable, task-specific agent workflows.

## 1. Session Startup & Token Optimization (Progressive Loading)

Always load context in tiers to minimize token waste:
- **Tier 0 (Discovery)**: Read `context-bank/index.json`, `context-bank/global/user-preferences.json`, and `skills-bank/index.json`. Do not bulk-load all skills or project docs.
- **Tier 1 (Active Task)**: Read `context-bank/projects/<project>/SESSION.md` (if present), `project.json`, and only the specific skill file(s) needed for the task.
- **Tier 2 (On Demand)**: Load `decisions.md`, `conventions.md`, `stack.md`, or `glossary.md` only when making architectural, naming, stack, or domain-specific changes.

## 2. Language & Communication Preferences

Follow `context-bank/global/user-preferences.json`:
- Respond to the user in `userResponseLanguage` (`es` by default).
- Write code, comments, documentation, skills, and context files in `contextAndSkillsLanguage` (`en` by default) unless the project overrides it.
- Keep responses concise, structured, and verified against actual files and command output.

## 3. Code Reading & Editing Discipline

- Locate before reading (`rg -n`, `fd`) and read targeted line ranges rather than whole files.
- Never re-read unmodified ranges already in context.
- Apply minimal, clean edits consistent with `context-bank/global/coding-style.md`.

## 4. Definition of Done & Session Handoff

- Verify tests, lint, and type checks pass before declaring work complete.
- Follow the required documentation profile (`Full` or `Lite`) in `context-bank/global/documentation-standards.md`.
- Before ending a long session or compacting context, follow `skills-bank/categories/automation/context-handoff.md` to update `SESSION.md` (`<= 120` lines) and provide a 1-line Resume Prompt.
