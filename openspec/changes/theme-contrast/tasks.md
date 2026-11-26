# Tasks

## 1. Contrast check first

- [x] 1.1 Test: for every theme except `mono`, the label text and the muted text reach 4.5:1 against the panel colour `panel_rgb` derives, and the select text reaches 4.5:1 against the select background. Confirm the test FAILS for at least `default-light` before the change.
- [x] 1.2 Test: each picker label is drawn in the text colour, each description and the `current` word in the muted colour, and the `■` and `▎` in the accent colour. Confirm it fails before the change.
- [x] 1.3 Test: with an empty filter, no terminal cursor is shown and the placeholder's first letter is not covered; typing shows the cursor after the text. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Paint picker label, description, title, filter, and marker runs with `Palette::paint` roles in `picker_row`, `boxed`, and the overlay (`src/tui.rs`).
- [x] 2.2 Hide the cursor while the filter is empty; show it on the first character (`overlay`).
- [x] 2.3 Adjust any theme whose text or muted colour fails the contrast check, one row per theme in `src/theme.rs`, and list each change in the commit message.

## 3. Existing tests and validation

- [x] 3.1 Update picker tests that assert the uncoloured label text, the cursor on open, or the marker's default colour.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check every theme in `/theme` in a real terminal, dark and light, and record the result in design.md.
