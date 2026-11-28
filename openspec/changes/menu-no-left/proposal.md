# The autocomplete menu has no left border

## Why

The slash command and `@` menus draw a grey line down their left edge. The user wants the left border removed.

## What Changes

- The left border line is removed from the command and `@` menus.
- The right border line stays.
- The scroll track stays in the left column, with no line beside it.
- The selected row keeps its highlight.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement that the autocomplete menu has no left border. It supersedes the left rail requirements of
  the menu change.

## Out of Scope

- The right border, the description layout, and the prompt box.

## Impact

- Code: the menu rail drawing in `src/tui.rs` (`command_menu`, the rail and track drawing), and its tests in `src/tui/tests.rs`.
