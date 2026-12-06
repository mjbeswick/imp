# Tasks

## 1. Spec

- [x] 1.1 Rewrite "The status line reports tokens and cost" to match `App::status_line` and the pty capture.
- [x] 1.2 Check the existing status-line tests in `src/tui/tests.rs` cover the rewritten scenarios; add a test for any that is not covered. Confirm each passes.

## 2. Validation

- [x] 2.1 Run `cargo test` and `openspec validate --all --strict`.
