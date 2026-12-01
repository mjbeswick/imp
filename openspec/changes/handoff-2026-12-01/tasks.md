# Tasks

## 1. Handoff

- [x] 1.1 Write `docs/handoff-2026-12-01.md` with: the change states, the commit list, the open tasks and decisions, the environment notes, the known failing tests and validation items, and how to re-run the checks. Every fact in it is checked against the repo or a command run in this session.
- [x] 1.2 Check that every commit hash and change name in the doc exists (`jj log`, `openspec list`), and that the doc does not contain the DeepSeek key or the user's email.
- [x] 1.3 Run `openspec validate --all --strict`; the four failures already in other changes are the only ones allowed.
