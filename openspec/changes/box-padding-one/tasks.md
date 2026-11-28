# Tasks

## 1. Tests first

- [ ] 1.1 Test: the input row's first text character is in column one, and column zero is panel fill. Confirm it fails before the change.
- [ ] 1.2 Test: the footer's first character is in column one, the same column as the input. Confirm it fails before the change.
- [ ] 1.3 Test: the last column of each body row is panel fill, and input text never reaches it. Confirm it fails or is not yet satisfied before the change.

## 2. Implementation

- [ ] 2.1 Implement: add `PAD: usize = 1` in `src/tui/boxes.rs`, replace `INDENT` with `indent()` returning `" ".repeat(PAD)`, and make `prompt_width` return `boxes::PAD`. Verify with the tests in section 1 and `cargo test`.
- [ ] 2.2 Update the existing tests that asserted column 2 or the two-space prefix for the prompt box in `src/tui/tests.rs`, keeping each assertion's intent. Verify with `cargo test`.

## 3. Validation

- [ ] 3.1 Run `cargo test` in full and record the test count and the result.
- [ ] 3.2 Run `openspec validate box-padding-one --strict` and `openspec validate --all --strict`, and read the full output.
- [ ] 3.3 Run `cargo build --release` without installing into `~/.local/bin`, and check the input and footer columns with tmux at 80x30.
