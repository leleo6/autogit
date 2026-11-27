# Skills Bank

Directory of reusable agent skills. Each skill is a Markdown file with YAML frontmatter.

## Structure

```text
skills-bank/
├── index.json          # Master index of all skills
├── README.md           # This file
├── categories/         # Skills organized by category (add devops/ or writing/ as needed)
│   ├── development/
│   ├── analysis/
│   └── automation/
└── templates/          # Templates for creating new skills
    └── skill-template.md
```

## Skill Format

Each skill must include YAML frontmatter:

```yaml
---
id: unique-skill-id
name: "Readable Name"
version: "1.0.0"
category: "development|devops|writing|analysis|automation"
tags: ["tag1", "tag2"]
description: "Short description of what this skill does"
author: "leleo6"
created: "2026-11-26"
updated: "2026-11-26"
requires: []  # List of required skill IDs
---
```

## Usage

1. Check `index.json` to browse all available skills
2. Read the skill `.md` file for full instructions
3. Reference the skill in prompts by its `id`
4. Create new skills with `python3 scripts/new-skill.py <id> --name "<Name>" --category <cat> --description "<Desc>"`
