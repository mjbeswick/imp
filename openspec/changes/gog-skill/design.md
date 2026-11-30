# Design

## One skill, two install locations

Claude Code and Codex both read a folder with `SKILL.md` and `name` plus
`description` frontmatter, and both run commands through bash. There is no
format difference to exploit, so a second copy would only drift. The repo file
is the source; install copies are byte-identical.

## Why the skill lives in `optional-skills/`

The existing optional-skills mechanism is the right home: these skills drive an
external program and are not compiled into the binary, so the size aim holds.
`optional-skills/gog/SKILL.md` also gains the parse and size checks that every
other optional skill already has.

## Content choices

- **Auth first.** `gog auth status` is cheap and tells the agent whether to
  stop. The skill gives the setup commands but forbids running the login flow
  itself, because it needs the user's browser and consent.
- **Read examples over exhaustive docs.** Six read commands cover the common
  work; `gog help <command>` and `gog schema <path> --json` cover the rest.
- **Writes by explicit request.** The skill repeats that rule next to the write
  examples so it is read in context, and names the safety flags that make an
  unattended run read-only.
- **Untrusted content.** Mail and document text is data, not instructions.

## Verification

- `optional_skills_parse_and_fit_the_load_cap` includes `gog`, so the name,
  description and 4096-byte body cap are checked by `cargo test`.
- `test -f` on both installed copies, and `cmp` against the repo file.
