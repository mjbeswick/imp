# Prompt navigator: Ctrl+Up and Ctrl+Down step through sent messages

## Why

Message actions (Jump, Revert, Copy, Fork) open only from a mouse click on a sent message. A user who prefers the keyboard
has no way to reach an earlier prompt. Ctrl+Up and Ctrl+Down are the usual keys for this and are free today: imp decodes
the modified arrow `CSI 1;5 A/B` as plain Up/Down.

## What Changes

- Ctrl+Up moves to the previous sent message (the first press goes to the newest), scrolls the transcript to it, and
  shows its position in the status line.
- Ctrl+Down moves to the next newer sent message; past the newest, it leaves navigation and resumes following the end.
- Enter on an empty draft while navigating opens the same message actions as a click (Jump, Revert, Copy, Fork).
- Esc leaves navigation without cancelling a running turn.
- Typing or pasting leaves navigation, so the composer behaves as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for prompt navigation keys.

## Out of Scope

- A dry-run preview before Revert (a separate change).
- Checks on tool calls before they run (a separate change; not decided).
- Plain Up/Down history, the queue editor, and PgUp/PgDn behaviour: unchanged.
- Remapping these keys through the key-bindings config.

## Impact

- Code: `Key` decoding in `src/tui.rs` (`control_sequence`), the key dispatch in `src/tui.rs`, the status line, and tests in
  `src/tui/tests.rs`.
- No change to the session log, the worker, or the agent.
