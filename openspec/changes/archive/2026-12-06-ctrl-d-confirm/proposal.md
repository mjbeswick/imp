# Ctrl+D asks once before exiting

## Why

Ctrl+D on an empty composer exits at once. A stray press ends the session, and the user loses their place. Ctrl+C
already asks for a second press within two seconds. Ctrl+D should match it.

## What Changes

- Ctrl+D on an empty composer, with nothing running, shows the line `Ctrl+D again to quit`.
- A second Ctrl+D within two seconds exits.
- Any other key cancels the pending quit, and so does a draft, which keeps Ctrl+D's existing behaviour.
- Ctrl+D with a draft still keeps the draft and does nothing, as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the Ctrl+D quit scenario changes from an immediate exit to a two-press exit.

## Out of Scope

- Ctrl+C behaviour. It already asks once.
- Ctrl+D inside a picker, where it keeps its current behaviour.

## Impact

- Code: the Ctrl+D arm in `src/tui.rs` (around line 3739), next to the Ctrl+C handler, and its tests in `src/tui/tests.rs`.
- Tests: `tests/tty.rs` sends one Ctrl+D and waits for exit. It must send the second press. This is the same test that flaked.
- Specs: `openspec/specs/tui/spec.md` through a delta in this change.

## Superseded (2026-12-06)

Closed without applying its spec. `quit-keys` replaced it: Ctrl+D exits at once from an idle empty composer and asks once only while a turn runs, which is what the code does. Archived with `--skip-specs`.
