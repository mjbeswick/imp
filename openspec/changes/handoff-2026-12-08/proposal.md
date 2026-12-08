# Handoff document for the command trim and picker style work

## Why

Since `handoff-2026-12-06` the slash commands were cut to 31, every picker got one layout, the status row became
configurable, and `scripts/archive.sh` got `--base`. The next session needs the state, the open decisions and the
next change in one place.

## What Changes

- A new file `docs/handoff-2026-12-08.md`: what was done, the archives, the open changes and what each waits on,
  the open decisions, and how to re-run the checks.
- Nothing else. No source, no spec, no config.

## Impact

- One docs file. Marked `skip_specs: true`. Binary size unchanged.
