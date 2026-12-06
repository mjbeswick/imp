# Design

## Context

- The main `tui` spec (`openspec/specs/tui/spec.md`) says Ctrl+C asks once and exits on a second press when idle with an empty draft (scenario "Quitting takes two"). It says Ctrl+D exits at once from an empty draft (scenario "Ctrl+D quits").
- The `ctrl-d-confirm` change in `openspec/changes/ctrl-d-confirm/` is not archived, so its delta has not reached the main spec. It makes an idle Ctrl+D ask first. This change does not follow that. See Decision 5.
- The Ctrl+C quit path lives in the key handler in `src/tui.rs`. The real-terminal test in `tests/tty.rs` sends a quit key and waits for exit.

## Key table

| Key | Idle, empty draft | Idle, non-empty draft | Turn running, empty draft | Turn running, non-empty draft |
|---|---|---|---|---|
| Esc | Nothing to cancel | Nothing to cancel | Stops the turn; the partial answer stays | Stops the turn; the draft stays |
| Ctrl+C | Shows `Ctrl+D to quit`; never exits | Clears the draft; never exits | Stops the turn; never exits | Clears the draft; the turn goes on |
| Ctrl+D | Exits on the press | Keeps the draft; nothing happens | Shows `Ctrl+D again to quit`; a second press within two seconds exits | Keeps the draft; nothing happens |

Pickers, confirmations, and the queued-message editor keep their existing Ctrl+C rules. None of them quits.

## Decisions

1. **Ctrl+C never quits.** Ctrl+C keeps its jobs (decline, close, clear, stop) and loses the quit path. Judgement call: a single rule for Ctrl+C, instead of a timed double press that users trigger by habit. Cost if wrong: a user who wants Ctrl+C to exit has to use Ctrl+D.
2. **Ctrl+D is the only quit key.** On an empty composer with nothing running it exits at once, as now. Judgement call: the user's decision reads "on an empty composer it exits", so idle Ctrl+D does not ask first. Cost if wrong: a stray idle Ctrl+D still ends the session. This is the case the `ctrl-d-confirm` change addresses; see Decision 5.
3. **Ctrl+D during a turn asks once.** The first press shows `Ctrl+D again to quit` and leaves the turn running. A second press within two seconds exits, and the turn ends with the app. Judgement call: the first press does not stop the turn, because Ctrl+C already stops it and the two keys should stay distinct. Cost if wrong: a user who expects Ctrl+D to stop the turn must press Ctrl+C, then Ctrl+D.
4. **The window is checked on the next press, with no timer.** The pending quit stores the time of the first Ctrl+D. A later Ctrl+D within two seconds exits; a later Ctrl+D after two seconds asks again. Cost of polling: none. No thread or timer is added to the event loop, so there is no new idle wake-up. The line stays on screen until the next key press, because nothing redraws on a timer; the window is judged only when that key arrives.
5. **Conflict with `ctrl-d-confirm`.** That unarchived change asks once for an idle Ctrl+D as well. This change keeps the user's decision (idle Ctrl+D exits) and gives the two-press rule only to a running turn. Judgement call: follow the explicit decision, and report the conflict. Cost if wrong: if `ctrl-d-confirm` is kept as written, its idle rule must be merged back into the requirement, and the "Ctrl+D quits" scenario here must change to match. Resolve before either change is archived.
6. **Esc unchanged.** Esc stops a running turn and does nothing else. It is listed for completeness, as the user decided.
7. **Session-id "Chat exit".** The scenario names Ctrl+C as the quit key. It changes to Ctrl+D from an empty composer, because Ctrl+C no longer quits. Judgement call: this is a consequence of the decision, so it is in the same change. Cost if wrong: none for behaviour; the scenario would otherwise describe a path that no longer exists.

## Risks

- Risk: users who double-press Ctrl+C to leave are surprised. The hint `Ctrl+D to quit` is shown on the first press, so they learn the key.
- Risk: a Ctrl+D during a turn is pressed by mistake and the turn is lost on the second press. The two-second window limits this.
- Risk: the real-terminal test in `tests/tty.rs` expects Ctrl+C to exit. Its expectation changes to Ctrl+D.

## Expected bytes

A few lines in the key handler, and a small amount of test code. The size change is measured with `./scripts/size.sh` after implementation. No fixed figure is claimed here.

## Tests 1.2, 1.6, 1.7 (2026-12-06)

Run on the parent of `e8e7c012` ("tui: Ctrl+C never quits"), the code before this change, in a separate jj workspace:

- 1.2 `ctrl_c_clears_an_idle_draft_and_never_quits`: fails before (Ctrl+C kept the draft), passes after.
- 1.6 `an_idle_ctrl_d_quits_at_once`: fails before (an idle Ctrl+D asked, from ctrl-d-confirm), passes after.
- 1.7 `esc_stops_a_running_turn_and_stays_open`: passes before and after.

1.2 and 1.6 said "as now", but the code then followed ctrl-d-confirm, since closed as superseded by this change.
Both behaviours are this change's, so the tasks now say they fail before and pass after.

## Pseudo-terminal capture (2026-12-06)

The installed build in a pty, against a local server that never answers. Idle Ctrl+C printed `Ctrl+D to quit` and
imp stayed open. During the running turn, Ctrl+D printed `Ctrl+D again to quit` and the turn kept running; a second
Ctrl+D within two seconds exited the process. Task 3.4 still needs the check in a real terminal.
