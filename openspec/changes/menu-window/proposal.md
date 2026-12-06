# The command menu shows as many rows as its window

## Why

The command menu always draws 8 item rows (`PICK_ROWS`), but its scroll window is sized from the terminal height
(`picker_window`, 13 rows at 24 terminal rows). At 24 rows, selections 8 to 12 are never drawn, so the highlight and
scroll thumb disappear while the selection moves through them.

## What Changes

- The command menu draws the item rows its window holds for the current terminal height.
- The scroll window and the drawn rows are the same number, so every selectable row is visible when the menu scrolls.
- Below the window size, the menu still shows only what fits, with the scroll track on the rail.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement that the command menu's drawn rows match its scroll window.

## Out of Scope

- The `@` menu window and other pickers, unless they share the same bug. Report if they do.
- The window sizing rule in `picker_window`.

## Impact

- Code: the command menu drawing in `src/tui.rs` (around `PICK_ROWS`, `picker_lines`, and the command menu call), and its tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/tui/spec.md` through an ADDED requirement in this change.

## Narrowed (2026-12-06)

Dropped "keep the scroll track on the rail": menu-no-left removed the track. Found in the open-change audit against a pty capture of the installed build.
