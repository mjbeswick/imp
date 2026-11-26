# Tasks

## 1. Tests first

- [x] 1.1 Test: every composer box row (blank top, input, footer) carries the panel background across the full width, and the window background does not show through any box row. Confirm it fails before the change.
- [x] 1.2 Test: the composer bar is `▏` on every composer row, in the active agent's colour. Confirm it fails before the change.
- [x] 1.3 Test: an agent with `color: tool` uses the tool colour; agents without a setting take the slot from a fixed hash of their name, the same in every run, and keep it when the list changes; an unknown name takes the positional colour and reports it. Confirm it fails before the change.
- [x] 1.4 Test: switching agents changes the bar and footer name to the new agent's colour, and each agent keeps its colour.
- [x] 1.5 Test: the status row directly follows the box with no separate edge row between them, and the thin `▏` bar sits on the box's left edge on every box row. Confirm it fails before the change.
- [x] 1.6 Test: in yolo the composer bar on every box row and the footer agent name use the error colour, whichever agent is active. Confirm it fails before the change.
- [x] 1.7 Test: a shell draft (input begins with `!`) uses the success colour for the bar on every box row and for the footer name `Shell`, whichever agent is active, and yolo wins over a shell draft. Confirm it fails before the change.
- [x] 1.8 Test: in normal mode the bar and footer agent name keep the active agent's colour. This is a guard: it passes before the change and must still pass after.

## 2. Implementation

- [x] 2.1 Parse the optional `color` in the agent profile and assign each agent without one a colour from a fixed FNV-1a hash of its name (`src/agent.rs`).
- [x] 2.2 Restore the composer's full-width panel fill on every box row, and keep the thin agent-coloured bar on the left of each row (`composer`, `bar_row`, `paint_composer_row`, `fill`, `src/tui.rs`).
- [x] 2.3 Colour the footer agent name and the agent picker rows from the same mapping (`src/tui.rs`).
- [x] 2.4 Remove the edge row below the box and the `fill_strip` helper, so the status row follows the box directly (`composer`, `fill_strip`, `src/tui.rs`).
- [x] 2.5 Fixed colours: yolo uses the error slot and a shell draft uses the success slot for the bar and the footer name, ahead of the agent colour (`bar_paint`, `accent_slot`, `src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update composer block tests that assert the panel fill or the `▌` bar.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check two agents in a real terminal and record the result in design.md.

## 4. Centre-line bar glyph

- [x] 4.1 Test: the composer bar is `┃` (U+2503) on every composer box row, one cell wide, in the active agent's colour, and the input stays in its column. The test asserts `┃` on the bar rows in `src/tui/tests.rs` and fails before the change.
- [x] 4.2 Implement: `bar_paint` and `bar_row` in `src/tui.rs` draw `┃` in place of `▏`, and the composer rows that start with the bar use `┃`. Verify with `cargo test` and tmux.

## 5. Half row below the box

- [x] 5.1 Test: directly below the footer and above the status row there is one row whose first cell is `╹` (U+2579) in the bar colour and whose other cells are `▀` (U+2580) with the panel fill colour as the foreground, on a background that is not the panel fill, no `┃` bar is on it, and every box row above it keeps the fill and the heavy bar. Confirm it fails before the change.
- [x] 5.2 Implement: `half_row` in `src/tui.rs` is added to the composer after `prompt_box` and before the status row, so the composer grows by one row. Verify with `cargo test` and a tmux capture at 80 by 24.

## 6. Pinned built-in colours

- [x] 6.1 Test: `default_colour("build")` is `user` (blue in the default theme), `default_colour("plan")` is `accent`, a `color: tool` setting on `build` still gives `tool`, and an agent named `explore` still takes its hash. Confirm it fails before the change.
- [x] 6.2 Implement: `default_colour` in `src/store.rs` returns the pinned slot for `build` and `plan` before the FNV-1a hash, and the tests that assumed `build` takes `info` are updated to `user`. Verify with `cargo test` and a tmux capture at 80 by 24 that the Build bar is blue and Plan is amber.
