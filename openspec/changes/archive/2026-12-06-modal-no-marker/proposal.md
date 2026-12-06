# The selected modal row has no triangle

## Why

The modal frame draws a `▶` in front of the selected row as well as the select background. The highlight already marks
the row, so the triangle is redundant. The user wants it removed.

## What Changes

- The `▶` marker is removed from the selected row of every picker and dialog.
- The select background across the row stays as the only mark.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the selected row is marked by its highlight only.

## Impact

- Code: the picker row marker in `src/tui.rs`, and its tests.
