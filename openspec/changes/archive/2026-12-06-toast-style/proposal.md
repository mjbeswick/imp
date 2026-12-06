# Toasts one row down, with no border and a variant fill

## Why

The toast overlay sits on the top row, draws a left border line in its variant colour, and only colours that line. The
user wants it one row down, with no border, and the whole toast filled with its variant colour.

## What Changes

- The toast starts one row below the top of the screen, at the top right.
- The left border line is removed.
- The toast's background is the variant colour (info, success, warning, error), and its text reads on that colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the toast position and fill, superseding the toast overlay's position and border.

## Out of Scope

- Toast timing, queueing, click dismiss, and which messages raise toasts.

## Impact

- Code: the toast drawing in `src/tui.rs` (the toast overlay drawing near `TOAST` and `expire_toast`), and the toast tests.

## Superseded (2026-12-06)

Closed without applying its spec. Its filled, borderless toast was replaced by `toast-frame`, a three-row bordered frame in the code. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
