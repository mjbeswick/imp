# Tasks

## 1. Tests first

- [x] 1.1 Test: `CSI 1;5A` and `CSI 1;5B` decode to CtrlUp and CtrlDown, and plain arrows are unchanged. Confirm it fails before the change.
- [x] 1.2 Test: Ctrl+Up goes to the newest message first, then steps back; Ctrl+Down steps forward and past the newest ends navigation. Confirm it fails before the change.
- [x] 1.3 Test: Enter on an empty draft while navigating opens the message actions for that message; with text in the draft it sends. Confirm it fails before the change.
- [x] 1.4 Test: Esc ends navigation without cancelling a turn; typing ends navigation. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Decode `1;5A` and `1;5B` as `Key::CtrlUp` and `Key::CtrlDown` (`src/tui.rs`).
- [x] 2.2 Add `prompt_nav` state and the Ctrl+Up / Ctrl+Down stepping (`src/tui.rs`).
- [x] 2.3 Enter, Esc, and typing rules for navigation (`src/tui.rs`).
- [x] 2.4 Status line shows `prompt n/m` while navigating (`src/tui.rs`).

## 3. Validation

- [x] 3.1 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.2 Run `./scripts/size.sh` and record the size in design.md.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Press Ctrl+Up and Ctrl+Down in a real terminal and record the result in design.md.

## 4. Review fixes

- [x] 4.1 Test: switching panes keeps each session's navigation; clear, revert and retry end it. Confirm it fails first.
- [x] 4.2 Test: Ctrl+Up and Ctrl+Down move a picker's selection. Confirm it fails first.
- [x] 4.3 Test: scrolling ends navigation, and Enter in the queued-message editor removes the emptied message. Confirm it fails first.
- [x] 4.4 Store `prompt_nav` per pane, and end it in `clear_entries`, `retry` and on `Ev::Reverted` (`src/tui.rs`).
- [x] 4.5 Map Ctrl+Up and Ctrl+Down to Up and Down while a picker or prompt is open (`src/tui.rs`).
- [x] 4.6 Any key but Ctrl+Up, Ctrl+Down and Enter on an empty draft ends navigation; skip the Enter arm while a queued message is open (`src/tui.rs`).

## 5. Mark the navigated message

- [ ] 5.1 Test: the navigated message's text rows start with `▌`, others do not, and the mark goes when navigation ends. Confirm it fails first.
- [ ] 5.2 Pass the navigated index into `entry_lines` and draw the accent bar in the user box's padding column; include it in the draw cache key (`src/tui.rs`).
