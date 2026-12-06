# Design

## Key decoding

`control_sequence` in `src/tui.rs` already reads the modifier parameter. Parameter `1;5` (Ctrl) currently falls through to the plain
arrow. Add two `Key` variants, `CtrlUp` and `CtrlDown`, for `1;5A` and `1;5B`. Other modifiers keep their current meaning.

## State

One field on the app: `prompt_nav: Option<usize>`, the transcript index of the highlighted user entry. Storing the entry index (not a
position among prompts) keeps it valid when messages are added. Each step recomputes the user-entry indices from `entries`, so a
navigation pointing past a cut transcript (Revert, compaction) is dropped rather than shown wrongly.

## Behaviour

- Ctrl+Up: prompts = indices of user entries. Next target = last prompt before the current one, else the newest prompt when
  navigation is off. Set `prompt_nav`, call `jump_to(target)`.
- Ctrl+Down: next prompt after the current one. If none, clear `prompt_nav` and set `follow = true`.
- Enter: if `prompt_nav` is set, the draft is empty, and no picker is open, call `open_message_actions(i)`. Otherwise existing Enter.
- Esc: if `prompt_nav` is set, clear it and consume the key. Otherwise existing Esc.
- Char and Paste keys clear `prompt_nav` before the existing handling.

## Cost

Two enum variants and one `Option<usize>`. Expected added binary size: under 2 KB; measured with `./scripts/size.sh` at archive time.

## Verification

Manual check in a real terminal (task 3.3): Ctrl+Up and Ctrl+Down in Terminal.app and iTerm2 send `CSI 1;5A/B`. Record the result here.

## Measured

- `./scripts/size.sh`: 1139440 bytes, +16528 since the last recorded 1122912. The design expected under 2 KB. The last
  recorded size predates other work since the last archive, so the navigator's own share is not isolated. Treat the
  figure as unexplained until `./scripts/size.sh --record` is run at archive time with a baseline.
- `cargo test`: 1139 unit tests and 7 line-mode tests pass. Two tests in `tests/tty.rs` fail on this change
  (`tui_pushes_and_pops_the_keyboard_protocol`, `tui_restores_the_terminal_on_exit`). They fail the same way on the
  base commit, so they predate this change.
- Manual terminal check (task 3.4) not yet done.

## Review fixes (2026-12-06)

- Navigation per pane, ended on cuts and on any other key; Ctrl+arrows move pickers. Size unchanged within padding (1139440 bytes).
- `cargo test` is green now that startup-keys-kept fixed the two tty tests. `openspec validate --all --strict` still fails in 4 unrelated open changes, so 3.1 stays open.

- 3.1 done 2026-12-06: `cargo test` green (1148 unit, 7 line-mode, 5 tty); `openspec validate --all --strict` 101/101 after the four other changes were split.

## Pseudo-terminal capture (2026-12-06)

The installed build in a 100x30 pty, rendered with pyte, against a local stub model. Not a substitute for 3.4.
Three sent messages: Ctrl+Up showed `prompt 3/3`, `2/3`, `1/3`; Ctrl+Down `2/3`. Enter on the empty draft opened
the message actions with Jump highlighted; Esc closed them; Ctrl+Up then Esc left navigation. In `/model`, Ctrl+Down
moved the highlight from the first row to the second.
Finding: the navigated message has no mark in the transcript. When the transcript fits the screen nothing scrolls,
so only the status line says which message is selected.

## Mark (2026-12-06)

The pty capture showed nothing in the transcript marks the navigated message when the transcript fits on screen.
The user box has a one-column padding (`boxes::PAD`); the mark replaces that cell with `▌` in the accent colour, so no
text moves. The navigated flag joins the draw cache key, so only the two affected entries redraw. Expected: under 300 bytes.
