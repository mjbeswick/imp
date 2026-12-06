# Tasks

## 1. Tests first

- [x] 1.1 Test: a menu item starts right after the rail with no two-space gutter. Confirm it fails before the change.
- [x] 1.2 Test: the scroll track is drawn in the rail column over the vertical line, and no item text is covered. Confirm it fails before the change.
- [x] 1.3 Test: the highlighted description is cut with `…` on one line and never wraps. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Remove the two-space gutter from command and `@` menu items (`src/tui.rs`).
- [x] 2.2 Draw the scroll track in the rail column (`src/tui.rs`).
- [x] 2.3 Stop wrapping the highlighted description; cut it on one line (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update menu tests that assumed the gutter, the track position, or the second description line.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the command and `@` menus and the provider picker in a real terminal, and record the result in design.md.

## 4. Every picker (merged from picker-one-line)

- [x] 4.1 Test: a highlighted provider row whose description is too long stays on one line and ends in `…`; so do the model and session pickers. Confirm it fails first.
- [x] 4.2 Stop wrapping the highlighted description in every picker; cut it with `…` on its row (`src/tui.rs`).
- [ ] 4.3 Update picker tests that assumed a wrapped second line; run `cargo test`, `openspec validate --all --strict`, `./scripts/size.sh`, and reinstall.
