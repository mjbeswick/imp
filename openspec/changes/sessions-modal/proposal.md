# Sessions modal layout

## Why

The session picker's title shows a count, its footer lists four actions with keys that clash with other keys, and its
rows carry no context beyond the session title. The reference layout the user supplied shows a search prompt as the
title row, a footer with three actions, and a muted change name on the right of rows that have one. The day headings
and directory filter already match the reference and stay as they are.

## What Changes

- The title row reads `search sessions` with a cursor at the left and `esc` at the right, replacing the `sessions · N of M` title.
- The footer lists `current directory ctrl+a` at the left and `delete ctrl+x`, `rename ctrl+r` at the right. `new` leaves the footer. Ctrl+N still starts a new session.
- Delete moves to Ctrl+X. Ctrl+D stays reserved for exit, as in `ctrl-d-exit`.
- A session row with a change name shows it muted at the right edge. A live status label, when present, takes the rightmost position.
- Live sessions show a right-aligned status label on the title row of each session. Approval requests take priority when space is tight.
- The title row, headings, footer, and highlight use theme slots, so each theme keeps its colours.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the footer requirement's session scenario, and new requirements for the session title row, change label, and live status.

## Out of Scope

- Day headings. The existing per-day headings already match the reference, so they keep their full-date form.
- The palette layout. That belongs to `opencode-layout`.
- Changing the delete confirmation or the rename flow.

## Impact

- Code: the session picker in `src/tui.rs` (`session_picker`, `session_items`, `SESSION_ACTIONS`), and the Ctrl+X key path.
- Tests: the picker footer and session picker tests in `src/tui/tests.rs`.
- Data: a session's change name, read from the session store. If the store has no such field, the apply adds it as an optional field.
- Specs: `openspec/specs/picker/spec.md` through a delta in this change.
