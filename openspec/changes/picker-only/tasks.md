# Tasks

## 1. Tests first

- [x] 1.1 Test: the session, model and theme pickers draw full-width rows directly under the top edge above the prompt, with no border, title row or `>` filter row. Confirm it fails before the change.
- [x] 1.2 Test: a picker's typed filter shows in the prompt row as `<title>: <filter>`, and the draft returns when the picker closes. Confirm it fails before the change.
- [x] 1.3 Test: while the session picker is open, the status line ends with `enter choose · esc close` and its row actions; when it closes, it ends with the cost. Confirm it fails before the change.
- [x] 1.4 Test: Ctrl+P on an empty composer opens nothing, and the status line does not contain `ctrl+p`. Confirm it fails before the change.
- [x] 1.5 Test: the provider form draws one full-width row per field above the prompt with no border, the caret in the current row, and its keys in the status line; ↑, ↓, Enter and Esc work as before. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Draw every picker through `command_menu`, and remove `modal_frame`, `modal_width`, `place_modal` and the frame code (`src/tui.rs`).
- [x] 2.2 Draw a picker's filter in the prompt row through `pending_row` (`src/tui.rs`).
- [x] 2.3 Show the open picker's keys at the right of the status line, and make the settings note a muted first row (`src/tui.rs`).
- [ ] 2.4 Remove Ctrl+P, the palette list and the `ctrl+p commands` hint (`src/tui.rs`, `src/help.rs`).
- [ ] 2.5 Draw the provider form's rows above the prompt with no frame, and move its keys to the status line (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Remove or update the tests for the modal frame, width, padding, title row, palette and provider form overlay.
- [ ] 3.2 Run `cargo test`, `openspec validate --all --strict` and `./scripts/size.sh`. Record the size in `design.md`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Open the session, model, settings and provider pickers in a real terminal with the run-imp skill, and record the result in `design.md`.
