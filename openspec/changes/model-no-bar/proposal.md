# The model picker's selected row has no left border

## Why

The model picker's selected row has a left accent bar. The user wants that border removed from the model picker.

## What Changes

- The selected row of the model picker loses its left accent bar. Its highlight spans the full width.
- The current-model marker and the other rows are unchanged.
- Other pickers keep their bar.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: a new requirement for the model picker's selected row.

## Impact

- Code: the picker row drawing in `src/tui.rs` for the model picker only, and its tests.
