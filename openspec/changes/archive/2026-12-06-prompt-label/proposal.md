# The prompt label has no space before its arrow

## Why

The prompt label reads `build >`. The user wants the space after the agent name removed.

## What Changes

- The label is the agent name followed directly by `>`, for example `build>`.
- The input still follows the label after one space.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the prompt label is the agent name directly followed by `>`.

## Impact

- Code: the prompt label drawing in `src/tui.rs`, and its tests.
