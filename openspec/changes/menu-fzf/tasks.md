# Tasks

## 1. Tests first

- [x] 1.1 Test: the top line reads `> <query>` with the count `n/m` at its right. Confirm it fails before the change.
- [x] 1.2 Test: the letters of each row that match the query are drawn in the accent colour. Confirm it fails before the change.
- [x] 1.3 Test: the selected row shows `>` and the select background across its width. Confirm it fails before the change.
- [x] 1.4 Test: no vertical line is drawn at the autocomplete's left or right edge. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Draw the query line, the count, the matched-letter colour, and the selected marker (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update menu tests that asserted the old rows and the highlight bar.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Type a query in the autocomplete in a real terminal, and record the result in design.md.

## 4. No query line

- [x] 4.1 Test: no query line or match count is drawn, and the first result sits directly under the top edge. Confirm it fails before the change.
- [ ] 4.2 Remove the query line and the count from `command_menu`, and match the edge to the first result row (`src/tui.rs`).
- [ ] 4.3 Update the top-edge tests that assumed the query row, run `cargo test` and `openspec validate --all --strict`, and reinstall.
