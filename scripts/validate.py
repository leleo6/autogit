#!/usr/bin/env python3
"""Validate integrity of context-bank and skills-bank."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_SESSION_LINES = 120


def parse_frontmatter(path: Path) -> dict[str, str]:
    """Extract simple key: value pairs from YAML frontmatter."""
    text = path.read_text(encoding="utf-8")
    match = re.match(r"^---\n(.*?)\n---", text, re.DOTALL)
    if not match:
        raise ValueError(f"Missing YAML frontmatter in {path.relative_to(ROOT)}")
    fields: dict[str, str] = {}
    for line in match.group(1).splitlines():
        if ":" not in line or line.lstrip().startswith("#"):
            continue
        key, val = line.split(":", 1)
        fields[key.strip()] = val.strip().strip('"').strip("'")
    return fields


def validate_all_json(errors: list[str]) -> None:
    """Ensure every .json file in the repository parses cleanly."""
    for path in sorted(ROOT.rglob("*.json")):
        if ".git" in path.parts:
            continue
        try:
            json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"Invalid JSON in {path.relative_to(ROOT)}: {exc}")


def validate_skills(errors: list[str]) -> None:
    """Verify 1:1 sync between skills-bank/index.json and skill markdown files."""
    skills_dir = ROOT / "skills-bank"
    index_path = skills_dir / "index.json"
    data = json.loads(index_path.read_text(encoding="utf-8"))

    indexed_files: set[Path] = set()
    seen_ids: set[str] = set()
    categories = set(data.get("categories", []))

    for entry in data.get("skills", []):
        skill_id = entry.get("id", "")
        rel_file = entry.get("file", "")
        category = entry.get("category", "")
        target = (skills_dir / rel_file).resolve()

        if skill_id in seen_ids:
            errors.append(f"Duplicate skill id in skills-bank/index.json: {skill_id}")
        seen_ids.add(skill_id)

        if category not in categories:
            errors.append(f"Skill '{skill_id}' category '{category}' not in categories list")

        if not target.is_file():
            errors.append(f"Skill '{skill_id}' points to missing file: {rel_file}")
            continue

        indexed_files.add(target)
        try:
            fm = parse_frontmatter(target)
        except ValueError as exc:
            errors.append(str(exc))
            continue

        if fm.get("id") != skill_id:
            errors.append(f"Frontmatter id '{fm.get('id')}' != index id '{skill_id}' in {rel_file}")
        if fm.get("category") != category:
            errors.append(
                f"Frontmatter category '{fm.get('category')}' != index '{category}' in {rel_file}"
            )
        if not re.fullmatch(r"\d+\.\d+\.\d+", fm.get("version", "")):
            errors.append(f"Invalid SemVer version '{fm.get('version')}' in {rel_file}")
        for date_key in ("created", "updated"):
            if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", fm.get(date_key, "")):
                errors.append(f"Invalid {date_key} date '{fm.get(date_key)}' in {rel_file}")

    disk_files = {p.resolve() for p in (skills_dir / "categories").rglob("*.md")}
    for extra in sorted(disk_files - indexed_files):
        errors.append(f"Unindexed skill file on disk: {extra.relative_to(ROOT)}")


def validate_context(errors: list[str]) -> None:
    """Verify context-bank/index.json paths and SESSION.md line limits."""
    ctx_dir = ROOT / "context-bank"
    data = json.loads((ctx_dir / "index.json").read_text(encoding="utf-8"))

    for section in ("global", "templates"):
        for key, rel_path in data.get(section, {}).items():
            target = ctx_dir / rel_path
            if not target.exists():
                errors.append(f"Missing {section}.{key} target: context-bank/{rel_path}")

    for project in data.get("projects", []):
        proj_name = project if isinstance(project, str) else project.get("name", "")
        proj_dir = ctx_dir / "projects" / proj_name
        if not proj_dir.is_dir():
            errors.append(f"Indexed project directory missing: context-bank/projects/{proj_name}")
            continue
        proj_json = proj_dir / "project.json"
        if proj_json.is_file():
            raw = proj_json.read_text(encoding="utf-8")
            if "{{" in raw and "}}" in raw:
                errors.append(f"Unreplaced template placeholder in {proj_json.relative_to(ROOT)}")
            meta = json.loads(raw)
            profile = meta.get("docsProfile")
            if profile and profile not in ("full", "lite"):
                errors.append(f"Invalid docsProfile '{profile}' in {proj_json.relative_to(ROOT)}")

    for session_file in (ctx_dir / "projects").rglob("SESSION.md"):
        raw_session = session_file.read_text(encoding="utf-8")
        if "{{" in raw_session and "}}" in raw_session:
            errors.append(f"Unreplaced template placeholder in {session_file.relative_to(ROOT)}")
        line_count = len(raw_session.splitlines())
        if line_count > MAX_SESSION_LINES:
            errors.append(
                f"{session_file.relative_to(ROOT)} exceeds {MAX_SESSION_LINES} lines ({line_count})"
            )


def main() -> int:
    errors: list[str] = []
    validate_all_json(errors)
    validate_skills(errors)
    validate_context(errors)

    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    print("OK: All JSON files, skills-bank index/frontmatter, and context-bank paths are valid.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
