# Tasks

## 1. Tests first

- [x] 1.1 Test: Ctrl+C on an idle empty composer shows `Ctrl+D to quit`, does not exit, and repeats the line on each press. Confirm it fails before the change.
- [x] 1.2 Test: Ctrl+C with a draft clears it and does not exit. Confirm it fails before the change (the code then kept the draft, per ctrl-d-confirm) and passes after it.
- [x] 1.3 Test: Ctrl+C during a turn stops the turn and imp stays open. Confirm it passes before the change and after it.
- [x] 1.4 Test: Ctrl+D while a turn runs with an empty composer shows `Ctrl+D again to quit`, keeps the turn running, and exits on a second press within two seconds. Confirm it fails before the change.
- [x] 1.5 Test: Ctrl+D after the two-second window asks again and does not exit. Confirm it fails before the change.
- [x] 1.6 Test: Ctrl+D on an idle empty composer exits on one press. Confirm it fails before the change (the code then asked first, per ctrl-d-confirm) and passes after it.
- [x] 1.7 Test: Esc during a turn stops it, as now. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Remove the Ctrl+C quit path from the key handler in `src/tui.rs`, so Ctrl+C never sets the quit flag, and show `Ctrl+D to quit` when idle with an empty draft.
- [x] 2.2 Add the Ctrl+D pending-quit state for a running turn, with the two-second window checked on the next Ctrl+D (`src/tui.rs`). No timer.
- [x] 2.3 Leave Esc and the idle Ctrl+D exit unchanged.

## 3. Existing tests and validation

- [x] 3.1 Update the Ctrl+C quit tests in `src/tui/tests.rs` and `tests/tty.rs` to the new rule, and the Ctrl+D tests to the running-turn rule.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 In a real terminal, press Ctrl+C on an idle empty composer (it shows the hint and stays open), Ctrl+D while a turn runs (it asks once), and Ctrl+D again within two seconds (it exits). Record the result in design.md.
