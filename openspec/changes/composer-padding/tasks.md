# Tasks

## 1. Tests first

- [ ] 1.1 Test: the strip row sits directly above the status row and directly below the composer block's footer row, and spans the box width. Confirm it fails before the change.
- [ ] 1.2 Test: the strip's glyphs take the fill colour as the foreground, and the strip row has no panel background. Confirm it fails before the change.
- [ ] 1.3 Test: in a narrow box the strip is cut at the edge and does not wrap. Confirm it fails before the change.
- [ ] 1.4 Test: the bar `▌` appears on the block's rows only, not on the strip row. Confirm it fails before the change.
- [ ] 1.5 Test: the composer block keeps its four rows (blank, input, blank, footer), so the strip adds exactly one row. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Append the strip after `block` in the draft path of `composer` (`src/tui.rs`), outside the block.
- [ ] 2.2 Paint the strip's glyphs in the fill colour as the foreground, with no background, cut to the display width.

## 3. Existing tests and validation

- [ ] 3.1 Update composer tests that counted the composer's rows or assumed the strip inside the block, to match the new layout.
- [ ] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the strip's width and alignment in a real terminal, and record the result in design.md.
