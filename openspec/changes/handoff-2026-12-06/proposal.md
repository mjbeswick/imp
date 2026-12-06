# Handoff document for the navigator and OpenSpec clean-up work

## Why

Since `handoff-2026-12-01` the prompt navigator was built, a code review was
fixed, the open OpenSpec changes were audited (many closed, narrowed or
archived), and a terminal checklist was written for the tasks only a person
can check. The next session needs the state, the open decisions and the
re-run notes in one place.

## What Changes

- A new file `docs/handoff-2026-12-06.md`: what was done, the commits, the
  open changes and what each waits on, known problems, and how to re-run the
  checks.
- A new file `docs/terminal-checklist-2026-12-06.md`: the real-terminal checks
  for the open changes, with the lines already checked in a pty marked.
- Nothing else. No source, no spec, no config.

## Out of Scope

- Running the real-terminal checks.
- Committing the pty capture scripts; they stay in the session scratchpad.

## Impact

- Two docs files. Marked `skip_specs: true`. Binary size unchanged.
