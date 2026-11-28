# Toasts look like small modals

## Why

The toast is a filled box with no border, and it does not look like the modals. The user wants a small version of the
modal frame: a border with the variant as its title, and the message inside.

## What Changes

- Each toast is a small bordered frame, one row down at the top right.
- The variant name is its title on the top border, in the variant colour, and the border is the variant colour.
- The inside has the window background, with no fill.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the toast frame, superseding the filled variant toast.

## Out of Scope

- Toast timing, queueing, and click dismiss.
- The modal frame itself, which has the modal-frame change.

## Impact

- Code: the toast drawing in `src/tui.rs` (`toast_overlay` and its tests).
- Order: after `modal-frame`, since the toast reuses its frame.
