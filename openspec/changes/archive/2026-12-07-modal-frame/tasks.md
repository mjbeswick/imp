# Tasks

## 1. Tests first

- [x] 1.1 Test: the command picker's top border reads the title at the left and the counter (`1/27`) at the right. Confirm it fails before the change.
- [x] 1.2 Test: the filter has a `>` prompt, and a rule separates it from the rows. Confirm it fails before the change.
- [x] 1.3 Test: the highlighted row shows `▶` with the select background, and the bottom border reads the key hints. Confirm it fails before the change.
- [x] 1.4 Test: the provider form and the message actions use the same frame. Before the change the message actions did not exist yet (the test does not compile on `405ac332-`); both are pinned now.

## 2. Implementation

- [x] 2.1 Draw pickers and dialogs in the bordered frame, with the title, counter, and hints on the border (`src/tui.rs`, `src/tui/boxes.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update picker and dialog tests that asserted the panel fill or the old rows.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Open the command picker and a dialog in a real terminal, and record the result in design.md. Superseded by `picker-only`, which removes this modal; not done.
