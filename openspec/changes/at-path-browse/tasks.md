# Tasks

## 1. Tests first

- [x] 1.1 Test: `@./` lists the session root's entries. Confirm it fails before the change.
- [x] 1.2 Test: `@src/` lists the entries of `src`. Confirm it fails before the change.
- [x] 1.3 Test: `@./sr` filters the root entries by `sr`. Confirm it fails before the change.
- [x] 1.4 Test: a chosen entry inserts `./src/main.rs`. Confirm it fails before the change, if it inserts another form.
- [x] 1.5 Test: a path outside the root leaves the listing unchanged. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Browse a typed folder path, not only `..`, in `mention_climb` and `mention_dir` (`src/tui.rs`).
- [x] 2.2 Filter the browsed folder by the text after its last `/` (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update `@` menu tests that assumed a typed path only filters.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Type `@./` and `@src/` in a real terminal and record the result in design.md.
