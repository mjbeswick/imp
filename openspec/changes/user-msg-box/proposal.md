# User messages sit in a half-cell box, with no prefix

## Why

The messages the user types appear in the transcript as plain text with a `>` prefix. The user wants them in a box with
the same half-cell top and bottom edges as the prompt box, and without the prefix.

## What Changes

- Each user message in the transcript is drawn in a box with a half-cell top edge and a half-cell bottom edge, using the
  shared box function.
- The `>` prefix is removed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the box around user messages, with no prefix.

## Impact

- Code: the user message drawing in the transcript in `src/tui.rs`, using the shared box in `src/tui/boxes.rs`, and its tests.
