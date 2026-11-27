#!/usr/bin/env python3
"""Scaffold a new project context from context-bank/templates/project-template/."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEMPLATE_DIR = ROOT / "context-bank" / "templates" / "project-template"
PROJECTS_DIR = ROOT / "context-bank" / "projects"
INDEX_PATH = ROOT / "context-bank" / "index.json"


def slugify(name: str) -> str:
    """Validate kebab-case project name."""
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name):
        raise ValueError("Project name must be kebab-case (e.g., my-app).")
    return name


def replace_placeholders(path: Path, mapping: dict[str, str]) -> None:
    """Replace known {{PLACEHOLDER}} tokens in a text file."""
    text = path.read_text(encoding="utf-8")
    for key, value in mapping.items():
        text = text.replace(f"{{{{{key}}}}}", value)
    path.write_text(text, encoding="utf-8")


def register_project(name: str, description: str, proj_type: str, docs_profile: str) -> None:
    """Add project entry to context-bank/index.json if not already present."""
    data = json.loads(INDEX_PATH.read_text(encoding="utf-8"))
    projects = data.setdefault("projects", [])
    existing = {p if isinstance(p, str) else p.get("name") for p in projects}
    if name not in existing:
        projects.append(
            {
                "name": name,
                "description": description,
                "type": proj_type,
                "docsProfile": docs_profile,
                "path": f"projects/{name}/",
            }
        )
    data["updated"] = dt.date.today().isoformat()
    INDEX_PATH.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description="Create a new project context.")
    parser.add_argument("name", help="Project name in kebab-case (e.g., my-app)")
    parser.add_argument("--description", default="Project description", help="Short description")
    parser.add_argument(
        "--type",
        default="web-app",
        choices=["web-app", "api", "cli", "library", "mobile", "desktop"],
        help="Project type",
    )
    parser.add_argument(
        "--profile",
        default="full",
        choices=["full", "lite"],
        help="Documentation profile (full or lite)",
    )
    parser.add_argument("--language", default="TypeScript", help="Primary language")
    parser.add_argument("--framework", default="TBD", help="Primary framework")
    parser.add_argument("--repo", default="TBD", help="Repository URL")
    args = parser.parse_args()

    try:
        name = slugify(args.name)
    except ValueError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1

    target_dir = PROJECTS_DIR / name
    if target_dir.exists():
        print(f"ERROR: {target_dir.relative_to(ROOT)} already exists.", file=sys.stderr)
        return 1

    shutil.copytree(TEMPLATE_DIR, target_dir)
    today = dt.date.today().isoformat()
    mapping = {
        "PROJECT_NAME": name,
        "PROJECT_DESCRIPTION": args.description,
        "PROJECT_TYPE": args.type,
        "DOCS_PROFILE": args.profile,
        "LANGUAGE": args.language,
        "FRAMEWORK": args.framework,
        "DATABASE": "TBD",
        "ORM": "TBD",
        "TESTING": "TBD",
        "DEPLOYMENT": "TBD",
        "REPO_URL": args.repo,
        "DATE": today,
        "DEV_CMD": "TBD",
        "TEST_CMD": "TBD",
        "LINT_CMD": "TBD",
    }

    for file_path in target_dir.rglob("*"):
        if file_path.is_file():
            replace_placeholders(file_path, mapping)

    register_project(name, args.description, args.type, args.profile)
    print(f"Created context-bank/projects/{name}/ and registered in context-bank/index.json.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
