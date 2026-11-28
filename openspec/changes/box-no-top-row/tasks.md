# Tasks

## 1. Tests first

- [ ] 1.1 Test: the row directly after the top edge of the prompt box is the input row, not a blank row. Confirm it fails before the change.
- [ ] 1.2 Test: exactly one blank row sits between the last input row and the footer, and the footer is directly above the bottom edge. Confirm it fails before the change.
- [ ] 1.3 Test: the footer and the bottom edge are unchanged at 80 columns. Confirm it passes before the change and after it.

## 2. Implementation

- [ ] 2.1 Implement: `prompt_box` in `src/tui.rs` drops its leading blank row. Verify with the tests in section 1 and `cargo test`.
- [ ] 2.2 Implement: `composer` lowers the non-input row count in its height budget from 5 to 4, because the removed blank row no longer counts. Verify with `cargo test`.
- [ ] 2.3 Update the existing composer tests that counted the blank row above the input, keeping each assertion's intent. Verify with `cargo test`.

## 3. Validation

- [ ] 3.1 Run `cargo test` in full and record the test count and the result.
- [ ] 3.2 Run `openspec validate box-no-top-row --strict` and `openspec validate --all --strict`, and read the full output.
- [ ] 3.3 Run `cargo build --release` (no install) and check the rows with tmux at 80x30 using `capture-pane -e -N -p`.
