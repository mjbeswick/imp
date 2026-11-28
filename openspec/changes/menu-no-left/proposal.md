# The autocomplete menu has no side borders and no scroll track

## Why

The slash command and `@` menus draw a grey line down their left edge and their right edge, and a scroll track on
the left. The user wants the menu to have no vertical lines at all, and the scroll track removed.

## What Changes

- The left border line is removed from the command and `@` menus.
- The right border line is removed from the command and `@` menus.
- The scroll track is removed. The menu still scrolls, so every item stays reachable.
- The selected row keeps its highlight across the full width of the menu, from the left edge to the right edge.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement that the autocomplete menu has no left border, no right border, and no scroll track. It
  supersedes the left rail, right border, and scroll track requirements of the menu change.

## Out of Scope

- The description layout and the prompt box.

## Impact

- Code: the rail, border, and track drawing in `command_menu` in `src/tui.rs`, and its tests in `src/tui/tests.rs`.
