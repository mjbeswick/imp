# Tasks

## 1. Tests first

- [ ] 1.1 Test: a menu item starts right after the rail with no two-space gutter. Confirm it fails before the change.
- [ ] 1.2 Test: the scroll track is drawn in the rail column over the vertical line, and no item text is covered. Confirm it fails before the change.
- [ ] 1.3 Test: the highlighted description is cut with `…` on one line and never wraps. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Remove the two-space gutter from command and `@` menu items (`src/tui.rs`).
- [ ] 2.2 Draw the scroll track in the rail column (`src/tui.rs`).
- [ ] 2.3 Stop wrapping the highlighted description; cut it on one line (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update menu tests that assumed the gutter, the track position, or the second description line.
- [ ] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the command and `@` menus in a real terminal, and record the result in design.md.
