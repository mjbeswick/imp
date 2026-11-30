# Tasks

## 1. Skill file

- [ ] 1.1 Add `gog` to the name list in `optional_skills_parse_and_fit_the_load_cap` (`src/store.rs`) and confirm the test fails before the file exists.
- [ ] 1.2 Write `optional-skills/gog/SKILL.md`: auth check and setup, read commands for Gmail, Calendar, Drive, Docs, Sheets, Tasks and Contacts, JSON output rules, write rules, safety flags. Test 1.1 passes.
- [ ] 1.3 Update the README optional-skills section: four skills, and the `brew install openclaw/tap/gogcli` hint. Check: `grep -n "Three skills" README.md` finds nothing.
- [ ] 1.4 Install copies to `~/.claude/skills/gog/` and `~/.codex/skills/gog/`; check both exist and match the repo file with `cmp`.
