# Agent colours and a thin composer bar

## Why

The composer draws a filled block with an accent-coloured bar, and every agent looks the same. A user
switching between agents with Tab cannot see which one is active at a glance. The reference design uses
a thin bar on the window's own background, with a colour per agent.

## What Changes

- The composer draws on the window background. The filled panel behind the input and footer is removed.
- The composer's left bar becomes a heavy `┃` (U+2503, heavy vertical box-drawing) in the active agent's colour, on every row of the composer.
- The box extends by half a row: one row sits directly below the footer, above the status row. Its first cell is `╹` (U+2579, heavy up) in the bar colour, matching the box's bottom-left corner, and its other cells are `▀` (U+2580, upper half block) in the panel fill colour on the window background. It carries no `┃` bar.
- Each agent has a colour. An agent profile may set `color` in its frontmatter. Agents without one take the
  colour from a fixed hash of the agent's name, so the same name always gets the same colour.
- The footer's agent name uses the same colour as the bar.
- The agent picker shows each agent's colour on its row.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the composer block requirement, for the background and the thin bar.
- `agents`: a new requirement for an agent's colour.

## Out of Scope

- Pickers other than the agent picker, the command menu, the status bar, and diff colours.
- The theme tables. Agent colours come from the existing theme accent slots.

## Impact

- Code: `composer` and `paint_composer_row` in `src/tui.rs`, the composer's panel fill, the agent picker rows,
  and the agent profile loader in `src/agent.rs`.
- Tests: the composer block tests and the agent picker tests.
- Specs: `openspec/specs/tui/spec.md` and `openspec/specs/agents/spec.md`, through deltas.

## Sequencing

- The composer requirement this change modifies, "The composer is a filled block with an accent bar", is
  added by the unarchived `composer-style` change. Archive `composer-style` first, or the MODIFIED header is
  not found in the main spec.

## Narrowed (2026-12-06)

Dropped "The composer is a filled block with an accent bar" (no such requirement remains; prompt-simple removed the block) and "The composer ends in a half row". Agent colours now apply to the prompt label and the rule above the input, as the code does. Found in the open-change audit against a pty capture of the installed build.
