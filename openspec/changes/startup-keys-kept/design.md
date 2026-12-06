## Decisions

- A pure `split_osc_reply(bytes) -> (reply, rest)` finds `ESC ] 11 ;` up to BEL or `ESC \`. Without it, everything is
  `rest`. Bytes before and after the answer are kept in order.
- `run` sends `rest` into the key channel before the key-reader thread starts, so they come first.

## Size

Expected under 300 bytes.

## Measured (2026-12-06)

- Size: 1139440 bytes after todo-rename-fixes and startup-keys-kept. The release builds before and after measured 1139440 / 1139456 / 1139440, within linker padding.
- `cargo test`: 1148 unit, 7 line-mode and 5 tty tests pass. The two tty tests that failed before startup-keys-kept now pass.
- `openspec validate --all --strict`: this change is valid; 4 other open changes fail (composer-style, context-percent, ctrl-d-confirm, quit-keys) because their deltas no longer match the main tui spec. Task 3.1 stays open until they are fixed.

- 3.1 done 2026-12-06: `cargo test` green (1148 unit, 7 line-mode, 5 tty); `openspec validate --all --strict` 101/101 after the four other changes were split.
