# Tasks

## 1. Tests first

- [ ] 1.1 Test: the command menu draws no vertical line at the left edge of its rows. Confirm it fails before the change.
- [ ] 1.2 Test: the right border line is still drawn on every row. Confirm it passes before the change and after it.
- [ ] 1.3 Test: the scroll track is in the left column with no line beside it. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Remove the left border line from the command and `@` menus, and move the scroll track into the left column (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update menu tests that asserted the left rail.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the menu in a real terminal and record the result in design.md.
