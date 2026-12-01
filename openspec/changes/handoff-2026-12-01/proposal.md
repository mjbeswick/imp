# Handoff document for the walkthrough work

## Why

The walkthrough found bugs and UX problems, and four changes were opened
for them. One is archived, two more are archived in this batch, and one
is still open. The next session needs the state, the open decisions, and
the environment notes in one place, not spread over commit messages.

## What Changes

- A new file `docs/handoff-2026-12-01.md`: state of each change, the
  commits, the open tasks and decisions, verified facts, known failures,
  and how to re-run the checks.
- Nothing else. No source, no spec, no config.

## Out of Scope

- Fixing the open tasks in `modal-layout-clamp`.
- Committing the pty driver. It lives in the session scratchpad; the
  handoff says so and what would be needed to keep it.

## Impact

- One docs file. Marked `skip_specs: true`, so no spec delta is written.
  Binary size unchanged.
