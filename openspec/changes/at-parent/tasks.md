# Tasks

## 1. Tests first

- [x] 1.1 Test: typing `@/..` lists the parent's entries, hidden files omitted and hidden directories listed. Confirm it fails before the change.
- [x] 1.2 Test: the `../` row at the root lists the parent. Confirm it fails before the change.
- [x] 1.3 Test: `@/../..` lists nothing above the parent. It passes before the change too, where the menu never left the root; it guards the new limit.
- [x] 1.4 Test: choosing a path outside the root inserts nothing and shows the root in one line. Confirm it fails before the change.
- [x] 1.5 Test: choosing a path inside the root still inserts the reference. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Allow the `@` menu's listing one level above the session root, and add the `../` row at the root (`src/tui.rs`).
- [x] 2.2 Refuse insertion outside the session root with the one-line message, using the canonical path check.

## 3. Existing tests and validation

- [x] 3.1 Update `@` menu tests that assumed the listing never leaves the root.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Type `@/..` in a real terminal from a session in a subfolder, and record the result in design.md.
