# Chat task rendering: name the delegated work, and drop the thinking marker from the finish line

## Why

Two rows in the chat read wrongly. A `task` tool row shows only `task`, so the user cannot see which profile was
delegated or what it was asked. The finish line of a turn is drawn as a thinking row, so it carries the `~` marker that
means model thinking.

## What Changes

- The `task` tool row shows the profile name and the start of its prompt, for example `task reviewer: check the diff`.
- The finish line of a turn is drawn as a dim summary row with no `~` marker.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the finish-line row and for the `task` row summary.

## Impact

- Code: `src/agent.rs` (`describe` for `task`), `src/tui.rs` (a summary role for the finish line, its drawing), and
  `src/tui/tests.rs`.
- No change to the model, the tool schema, or the session file.
- Binary size: expected change under 1 KB; recorded with `./scripts/size.sh`.
