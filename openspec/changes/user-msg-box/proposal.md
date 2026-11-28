# User messages sit in a half-cell box

## Why

The messages the user types appear in the transcript as plain text. The user wants them in a box with the same half-cell
top and bottom edges as the prompt box, so the sent message reads as part of the same family.

## What Changes

- Each user message in the transcript is drawn in a box with a half-cell top edge and a half-cell bottom edge, using the
  shared box function.
- The `>` prefix stays.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the box around user messages.

## Impact

- Code: the user message drawing in the transcript in `src/tui.rs`, using the shared box in `src/tui/boxes.rs`, and its tests.
