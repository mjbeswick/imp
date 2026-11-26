# Tasks

## 1. Tests first

- [x] 1.1 Test: the composer draws one strip row below its text, and the strip spans the box width. Confirm it fails before the change.
- [x] 1.2 Test: the strip is drawn in the default foreground, with no bar colour. Confirm it fails before the change.
- [x] 1.3 Test: in a narrow box the strip is cut at the edge and does not wrap. Confirm it fails before the change.
- [x] 1.4 Test: the bar `▌` appears on text rows only, not on the strip row. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Add the strip row after the last text row in `composer` (`src/tui.rs`).
- [ ] 2.2 Fill and cut the strip to display width in `paint_composer_row` or a helper beside it.

## 3. Existing tests and validation

- [ ] 3.1 Update composer tests that counted the composer's rows, to include the strip.
- [ ] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the strip's width and alignment in a real terminal, and record the result in design.md.
