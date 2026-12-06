# Ship a `gog` skill for Claude and Codex

## Why

`gog` is installed and is the only way these agents have to reach the user's
Gmail, Calendar, Drive, Docs, Sheets, Tasks and Contacts. Without a skill an
agent guesses command shapes, forgets `--json --results-only`, and has no rule
for when a write is allowed. The public skill format is the same for Claude
Code and Codex, so one skill serves both.

## What Changes

- A new optional skill at `optional-skills/gog/SKILL.md`. It checks
  `gog auth status`, shows the credential and account setup, and gives read
  commands for the six services the user asked about.
- Output rules: `--json --results-only` for parsing, `--plain` for stable TSV,
  `--account` when several accounts exist, and plain reporting of exit codes
  3 (empty) and 4 (auth).
- Safety rules: read freely; send, delete, share, upload or overwrite only when
  the user asks for that exact action in this turn, with the target named.
  Mention `--readonly`, `--gmail-no-send`, `--no-input` and `--dry-run`.
- The skill body stays under the existing 4096-byte cap, and
  `optional_skills_parse_and_fit_the_load_cap` grows a `gog` entry.
- README's optional-skills section changes from three skills to four.
- Copies are installed outside the repo at `~/.claude/skills/gog/` and
  `~/.codex/skills/gog/`.

## Out of Scope

- No change to imp's code, prompts or specs; no MCP server; no Google account
  is authorized by this change, and the login flow is never run for the user.

## Impact

- Assets and docs only: `optional-skills/gog/`, one test list, `README.md`.
  Marked `skip_specs: true`, so no spec delta is written. Binary size unchanged.
