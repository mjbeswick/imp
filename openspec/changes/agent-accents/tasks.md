# Tasks

## 1. Tests first

- [ ] 1.1 Test: the composer has no panel background and the window background shows through every composer row. Confirm it fails before the change.
- [ ] 1.2 Test: the composer bar is `▏` on every composer row, in the active agent's colour. Confirm it fails before the change.
- [ ] 1.3 Test: an agent with `color: tool` uses the tool colour; agents without a setting take the slot from a fixed hash of their name, the same in every run, and keep it when the list changes; an unknown name takes the positional colour and reports it. Confirm it fails before the change.
- [ ] 1.4 Test: switching agents changes the bar and footer name to the new agent's colour, and each agent keeps its colour.
- [ ] 1.5 Test: the composer's bottom edge is one row directly below the box, filled with `▀` in the composer's fill colour from the left bar to the right edge with no gaps, and the `▏` bar sits on that row in the active agent's colour. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Parse the optional `color` in the agent profile and assign each agent without one a colour from a fixed FNV-1a hash of its name (`src/agent.rs`).
- [ ] 2.2 Remove the composer panel fill and draw the thin agent-coloured bar (`composer`, `paint_composer_row`, `src/tui.rs`).
- [ ] 2.3 Colour the footer agent name and the agent picker rows from the same mapping (`src/tui.rs`).
- [ ] 2.4 Replace the glyph strip under the composer with the solid `▀` edge row and the agent-coloured `▏` bar on it (`composer`, `fill_strip`, `src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update composer block tests that assert the panel fill or the `▌` bar.
- [ ] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check two agents in a real terminal and record the result in design.md.
