# The autocomplete menu has no left border and no scroll track

## Why

The slash command and `@` menus draw a grey line down their left edge and a scroll track on it. The user wants both
removed.

## What Changes

- The left border line is removed from the command and `@` menus.
- The scroll track is removed. The menu still scrolls, so every item stays reachable.
- The right border line stays.
- The selected row keeps its highlight.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement that the autocomplete menu has no left border and no scroll track. It supersedes the left
  rail and scroll track requirements of the menu change.

## Out of Scope

- The right border, the description layout, and the prompt box.

## Impact

- Code: the rail and track drawing in `command_menu` in `src/tui.rs`, and its tests in `src/tui/tests.rs`.
