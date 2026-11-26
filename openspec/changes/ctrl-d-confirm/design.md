# Design

## Context

- The Ctrl+C handler already implements a two-press quit with a two-second window and the line `Ctrl+C again to quit`
  (spec scenario "Quitting takes two").
- Ctrl+D quits in `src/tui.rs` around line 3739, as `Key::Ctrl('d') if self.input.is_empty() => self.quit = true`.
- `tests/tty.rs` sends one Ctrl+D (`\x04`) and waits up to 10 seconds for the process to exit. The flake we
  diagnosed was in that test: the child was still running at 10 seconds, so the restore never ran.

## Decisions

1. **Reuse the Ctrl+C pattern.** The first Ctrl+D sets a pending-quit time and shows the line. A second Ctrl+D within
   two seconds exits. Judgement call: the same two-second window as Ctrl+C, so the two keys behave alike. Cost if
   wrong: a user who expects a faster exit waits one extra press.
2. **Any other key cancels.** A pending quit clears on the next key press, so a stray Ctrl+D followed by typing does
   not exit later. Judgement call: cancel on any key, not only on a draft change. Cost if wrong: a user who presses
   Ctrl+D, then waits, must press it again.
3. **Draft and pickers unchanged.** Ctrl+D with a draft keeps the draft, and Ctrl+D in a picker keeps its behaviour.
4. **Test update.** `tests/tty.rs` sends the second press, so the test exercises the new path. This also gives the
   flaky test a clear wait: it no longer depends on one Ctrl+D being enough.

## Risks

- Risk: an existing test expects one Ctrl+D to exit. Task 3.1 updates it.
- Risk: the pending-quit line must not hide the composer. It uses the same status position as the Ctrl+C line.

## Expected bytes

A few lines in the key handler. The size change is measured with `./scripts/size.sh` after implementation. No fixed
figure is claimed.
