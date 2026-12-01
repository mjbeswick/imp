# The command autocomplete lists commands alphabetically

## Why

The `/` menu lists commands in the order they were registered, so `/help` is first and `/quit` last, with no order a
user can scan. The user wants the menu sorted.

## What Changes

- The command menu lists the commands alphabetically, A to Z, ignoring case.
- Matches still rank prefix matches before substring matches. Within each group the commands are alphabetical.
- Other pickers keep their order.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the command menu's order.

## Impact

- Code: `Picker::matches` in `src/tui.rs` and its tests in `src/tui/tests.rs`.
- Judgement call: the `/help` list and the Ctrl+P palette keep their own order, which is the registration order. The
  command menu is the one the user asked about. Cost if wrong: the palette may also need the sort.
