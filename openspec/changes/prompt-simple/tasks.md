# Tasks

## 1. Tests first

- [x] 1.1 Test: a full-width rule line in the agent colour sits above the input. Confirm it fails before the change.
- [x] 1.2 Test: the input row begins with `build >` in the agent colour. Confirm it fails before the change.
- [x] 1.3 Test: no panel fill and no half-cell edge row are drawn around the prompt. Confirm it fails before the change.
- [x] 1.4 Test: the model, mode, and effort appear in the status row. Confirm it passes before the change and after it.
- [x] 1.5 Test: the status row shows the model, the mode, and the effort after the path and the token count, and is cut to its width. Confirm it fails before the change.

## 2. Implementation

- [x] 2.0 Add the model, the mode, and the effort to the status row, after the path and the token count (`src/tui.rs`, `status_line`).
- [x] 2.1 Draw the rule, the agent label, and the input in place of the prompt box (`src/tui.rs`, `src/tui/boxes.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update prompt and box tests that asserted the panel fill, the edges, or the footer.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the prompt in a real terminal, and record the result in design.md.
