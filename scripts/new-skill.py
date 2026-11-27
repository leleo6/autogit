#!/usr/bin/env python3
"""Scaffold a new skill from skills-bank/templates/skill-template.md."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEMPLATE_PATH = ROOT / "skills-bank" / "templates" / "skill-template.md"
CATEGORIES_DIR = ROOT / "skills-bank" / "categories"
INDEX_PATH = ROOT / "skills-bank" / "index.json"


def main() -> int:
    parser = argparse.ArgumentParser(description="Create a new skill in skills-bank.")
    parser.add_argument("id", help="Skill ID in kebab-case (e.g., testing-strategy)")
    parser.add_argument("--name", required=True, help="Human-readable skill name")
    parser.add_argument(
        "--category",
        required=True,
        choices=["development", "devops", "writing", "analysis", "automation"],
        help="Skill category",
    )
    parser.add_argument("--description", required=True, help="One-sentence description")
    parser.add_argument("--tags", default="", help="Comma-separated tags")
    parser.add_argument("--author", default="leleo6", help="Skill author")
    args = parser.parse_args()

    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", args.id):
        print("ERROR: Skill ID must be kebab-case.", file=sys.stderr)
        return 1

    target_dir = CATEGORIES_DIR / args.category
    target_dir.mkdir(parents=True, exist_ok=True)
    target_file = target_dir / f"{args.id}.md"
    if target_file.exists():
        print(f"ERROR: {target_file.relative_to(ROOT)} already exists.", file=sys.stderr)
        return 1

    today = dt.date.today().isoformat()
    tags_list = [t.strip() for t in args.tags.split(",") if t.strip()] or [args.category]
    tags_json = json.dumps(tags_list)

    content = TEMPLATE_PATH.read_text(encoding="utf-8")
    content = content.replace("id: skill-id-kebab-case", f"id: {args.id}")
    content = content.replace('name: "Skill Name"', f'name: "{args.name}"')
    content = content.replace(
        'category: "development|devops|writing|analysis|automation"',
        f'category: "{args.category}"',
    )
    content = content.replace('tags: ["tag1", "tag2"]', f"tags: {tags_json}")
    content = content.replace(
        'description: "Clear one-sentence description of what this skill does"',
        f'description: "{args.description}"',
    )
    content = content.replace('author: "leleo6"', f'author: "{args.author}"')
    content = content.replace("YYYY-MM-DD", today)
    content = content.replace("# Skill Name", f"# {args.name}")
    target_file.write_text(content, encoding="utf-8")

    data = json.loads(INDEX_PATH.read_text(encoding="utf-8"))
    if args.category not in data.get("categories", []):
        data.setdefault("categories", []).append(args.category)

    rel_file = f"categories/{args.category}/{args.id}.md"
    data.setdefault("skills", []).append(
        {
            "id": args.id,
            "name": args.name,
            "version": "1.0.0",
            "category": args.category,
            "tags": tags_list,
            "description": args.description,
            "file": rel_file,
        }
    )
    data["updated"] = today
    INDEX_PATH.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")

    print(f"Created skills-bank/{rel_file} and registered in skills-bank/index.json.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
