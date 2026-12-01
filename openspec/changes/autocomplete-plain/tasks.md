# Tasks

## 1. Tests first

- [ ] 1.1 Test: no top edge row is drawn above the autocomplete's first item; the row above is the query line. Confirm it fails before the change.
- [ ] 1.2 Test: no row of the autocomplete sets a background colour, including the highlighted row. Confirm it fails before the change.
- [ ] 1.3 Test: the highlighted row begins with `>` and keeps the user text colour. Confirm it passes or fails as expected before the change.
- [ ] 1.4 Test: the query row at 80 columns with 37 of 37 matches is `─` from column 0 to `37/37` at the right edge, with no `>` and no filter text. Confirm it fails before the change.
- [ ] 1.5 Test: under `mono` the highlighted row stays reversed. Confirm it passes before the change and after it.

## 2. Implementation

- [ ] 2.1 Drop the top edge row and its reservation in `command_menu` (`src/tui.rs`).
- [ ] 2.2 Draw rows without a background; keep the `>` marker on the highlighted row (`src/tui.rs`).
- [ ] 2.3 Replace `query_line` with the thin line and the count (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update menu tests that assumed the top edge, the `>` query, or the row background.
- [ ] 3.2 Run `cargo test` and `openspec validate autocomplete-plain --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the autocomplete in a real terminal against the screenshot.
