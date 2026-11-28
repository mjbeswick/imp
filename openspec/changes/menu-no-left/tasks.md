# Tasks

## 1. Tests first

- [x] 1.1 Test: the command menu draws no vertical line at the left edge of its rows. Confirm it fails before the change.
- [x] 1.2 Test: the command menu draws no vertical line at the right edge of its rows. Confirm it fails before the change.
- [x] 1.3 Test: no scroll track is drawn, and the selection can reach the last item of a long list. Confirm it fails before the change.
- [x] 1.4 Test: the selected row's highlight spans the full width of the menu, from the left edge to the right edge. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Remove the left border line, the right border line, and the scroll track from the command and `@` menus (`src/tui.rs`).
- [x] 2.2 Extend the selected row's highlight to the full width of the menu.

## 3. Existing tests and validation

- [x] 3.1 Update menu tests that asserted the left rail, the right border, or the scroll track.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the menu in a real terminal and record the result in design.md.
