# Tasks

## 1. Tests first

- [x] 1.1 Test: `split_osc_reply` keeps keys before and after the answer, and keeps all bytes when there is no answer. Confirm it fails first.

## 2. Implementation

- [x] 2.1 Add `split_osc_reply`; `query_light` returns the kept bytes and `run` queues them for the key reader (`src/tui.rs`).

## 3. Validation

- [x] 3.1 `cargo test` passes, `tests/tty.rs` included; `openspec validate --all --strict`; `./scripts/size.sh`, recorded in design.md.
- [x] 3.2 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
