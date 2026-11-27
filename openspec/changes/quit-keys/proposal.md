# Ctrl+D is the only quit key

## Why

Ctrl+C quits imp today when the session is idle and the composer is empty: the first press shows `Ctrl+C again to quit`, and a second press within two seconds exits. Ctrl+C is also the key people press to stop a turn or clear a draft, so a habitual double press ends the session by accident. Ctrl+D already exits from an empty composer and is the conventional end-of-input key. Making Ctrl+D the only quit key removes the accidental exit.

## What Changes

- Ctrl+C never quits imp.
- Ctrl+C with a non-empty draft clears it, as now. While a turn runs, Ctrl+C stops the turn, as now.
- Ctrl+C when idle with an empty draft shows the line `Ctrl+D to quit` and does not exit. Repeated presses show the same line.
- Ctrl+D on an empty composer, with nothing running, exits on the press.
- Ctrl+D on an empty composer while a turn runs shows `Ctrl+D again to quit` and does not stop the turn. A second Ctrl+D within two seconds exits. After two seconds the pending quit lapses, and the next press asks again.
- Ctrl+D with a non-empty draft keeps the draft and does nothing, as now.
- Esc keeps stopping a running turn. This is a decision, not a change.
- The `tui` main spec's "The interface is keyboard first" requirement and its quit scenarios change. The session-id requirement's "Chat exit" scenario changes from Ctrl+C to Ctrl+D, because Ctrl+C no longer quits.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the keyboard-first requirement, its Ctrl+C quit scenarios, and the Ctrl+D quit scenarios change. The session-id requirement's "Chat exit" scenario changes its quit key.

## Out of Scope

- Esc behaviour, which stays as it is.
- Ctrl+C inside pickers, confirmations, and the queued-message editor. Those keep their current behaviour, which never quits.
- Ctrl+D inside a picker, which keeps deleting the highlighted row.
- The `/quit` command and its session-id line. Both stay as they are.
- Any polling or timer thread. The two-second window is checked when the next Ctrl+D arrives.

## Impact

- Code: the Ctrl+C and Ctrl+D arms of the key handler in `src/tui.rs`, and the tests in `src/tui/tests.rs` and `tests/tty.rs`. These come after this change is approved and are not part of this planning step.
- Tests: `tests/tty.rs` covers the real-terminal path for Ctrl+C and Ctrl+D quit. Its expectations change.
- Specs: `openspec/specs/tui/spec.md` through the delta in this change. The `ctrl-d-confirm` change, which is not yet archived, also edits the Ctrl+D quit scenario. Its idle two-press rule conflicts with this change, so the two must be reconciled before either is archived. See design.md.
- Users: anyone who used Ctrl+C twice to leave must press Ctrl+D instead. The hint line tells them so.
