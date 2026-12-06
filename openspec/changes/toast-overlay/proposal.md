# Toasts as a top-right overlay with variants and a queue

## Why

imp shows one toast in the status line for three seconds, and a new toast replaces the one before it. A message
can be missed, a failure has no clear colour, and two messages at once lose the first. The reference behaviour in
OpenCode shows toasts as an overlay with variant colours and a queue. This change gives imp the same behaviour,
written from our own specification.

## What Changes

- A toast draws as an overlay at the top right of the screen, not in the status line.
- Each toast has a variant (`info`, `success`, `warning`, or `error`) that sets the colour of its left border.
- One toast is visible at a time. Later toasts wait in a queue and show in order.
- A toast stays for five seconds, then leaves. A toast that the user has not seen yet keeps its full time.
- A click on a toast dismisses it.
- A failed action raises an `error` toast with the error's message.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the toast overlay, its variants, its queue, and its timer.

## Out of Scope

- Toast actions with a button, beyond dismiss.
- Toasts for background sessions, which `notification-toasts` covers.
- Changing which messages raise toasts, apart from the variant of error messages.

## Impact

- Code: the toast state and drawing in `src/tui.rs` (around `TOAST`, `fn toast`, `expire_toast`), and the overlay
  drawing next to the other overlays.
- Tests: the toast tests in `src/tui/tests.rs`.
- Cost: the timer uses the existing event loop. No extra redraws while idle, so idle CPU does not rise.

## Narrowed (2026-12-06)

The toast takes its variant colour without the left border; toast-frame draws the bordered frame. Found in the open-change audit against a pty capture of the installed build.
