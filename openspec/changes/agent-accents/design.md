# Design

## Context

Citations are to `main` at `0511dc47`.

- The composer block is drawn in `composer` (`src/tui.rs`). Its fill is `Palette::panel_bg`, which
  `composer` calls on each block row, and its left bar is the accent `▌` (`Role::Info`).
- `paint_composer_row` paints the prompt glyph in the user role.
- Agent profiles are loaded in `src/agent.rs`. The profile has a name and a description. There is no colour
  field, so every agent gets the same bar and footer colour.
- The agent picker rows are built by `agent_items` in `src/tui.rs`.
- The theme slots (`Slot::Accent`, `Slot::User`, `Slot::Success`, `Slot::Tool`, `Slot::Code`) already give
  distinct colours in the default theme, and they are readable against the window background. The theme has
  no info slot: `Role::Info` paints `Slot::Accent`.

## Decisions

1. **Window background.** The composer block has no fill. Its rows draw on the terminal background.
   Judgement call: removing the panel fill from the composer only. The picker keeps its panel. Cost if wrong:
   the composer and the picker look different.
2. **Thin bar.** `▏` replaces `▌`. Judgement call: `▏` is the thin block that the composer spec's examples
   show. Cost if wrong: a glyph change in one place.
3. **Agent colour.** An agent's `color` setting names a theme slot (`accent`, `user`, `success`, `tool`, `info`).
   If it is absent, the agent takes the slot given by a fixed hash of its name, modulo five. The hash is a plain function of the name bytes (for example FNV-1a), not Rust's randomised default hasher, so the slot is the same in every run and on every machine. Judgement call: slot
   names, not raw hex, so every theme keeps its own colours. Cost if wrong: an agent that wants an exact colour
   needs a theme change. Judgement call: `info` names `Slot::Code`, since the theme has no info slot and the code
   slot is the most distinct of the rest in the default theme. Cost if wrong: `info` reads like code text, and a
   theme change or a new slot would fix it.
4. **Persistence.** An agent keeps its colour for the session. Changing the agent list reassigns only the agents
   without a `color` setting.
5. **Yolo keeps its red bar.** The `Yolo shows in colour` requirement of the tui spec is not modified by this
   change, so yolo still paints the bar in the error colour, and the agent colour applies in every other mode.
   Judgement call: the existing requirement wins over the agent colour in yolo, so the mode stays visible by
   colour. Cost if wrong: in yolo the bar shows the error colour, not the agent's; a MODIFIED delta would be
   needed to drop that.
6. **Unknown colour.** An unknown `color` name takes the agent's position colour, and start-up prints one line
   naming the agent and the bad value before the screen opens.

## Risks

- Risk: with no fill, the input text sits on the terminal background, which may not match a theme's text colour
  on some terminals. The contrast test covers the theme text against the window background for every theme.
- Risk: two agents can share a colour when five slots run out. Accepted; the name still shows.

## Expected bytes

The change removes one fill and adds one colour lookup. The size change is measured with `./scripts/size.sh`
after implementation. No fixed figure is claimed.
