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

1. **Panel fill restored (reverses the earlier window-background decision).** The user's target screenshot shows
   the prompt box as a full-width filled panel, so the composer block is filled with `Palette::panel_bg` on every
   row again: the blank top row, the input rows, and the footer row, which sits inside the box. The window
   background decision made earlier is withdrawn. The picker keeps its panel as before. Judgement call: the
   screenshot overrides the earlier window-background spec. Cost if wrong: the composer fill would have to be
   removed again, which is the change this decision reverses.
8. **No edge row (reverses the earlier solid-edge decision).** The box's own fill ends the box, so no separate
   `▀` strip or edge row is drawn below it, and the status row sits directly under the box. The `fill_strip`
   helper is removed. Judgement call: the box fill replaces the edge, as the screenshot shows. Cost if wrong: a
   visible gap or a missing edge under the box, fixed by restoring one row after `prompt_box`.
9. **Half row (reverses note 8's no-edge decision).** One row is drawn
   directly below the footer and above the status row, across the full width. Its first cell is `╹` (U+2579, heavy up) in the bar colour, which matches the box's bottom-left corner (`╹▀▀▀`). Its other cells are `▀` (U+2580, upper half block), and their foreground is the panel fill
   colour and its background is the window background, so the fill occupies the row's top half and the box
   extends by half a row. The row carries no `┃` bar, so the bar ends at the footer row, and it is not a
   filled block row. The composer is one row taller, and the input budget is unchanged. Judgement call:
   `▀` over `▄` (U+2584, lower half block), because `▀` with the fill as its foreground puts the fill in the
   row's top half, directly under the footer; `▄` would leave a gap of window colour beside the footer. Cost if
   wrong: the glyph changes in one place, `half_row` in `src/tui.rs`. Judgement call: `╹` in the first cell, in the bar colour, because the user asked for the box's bottom-left corner. It keeps the left edge on the bar's column. Cost if wrong: the corner glyph and its colour change in `half_row` only. Judgement call: the fill is the
   foreground, not the background, so the row's bottom half shows the window colour. Cost if wrong: the row
   reads as a stripe under the box rather than an extension, and the colours swap.
10. **Pinned built-ins (refines note 3 for `build` and `plan`).** `default_colour` returns a fixed slot for the
    names `build` and `plan` before it falls back to the FNV-1a hash. `build` takes `user`, the theme slot the
    user-message bar uses, which is `#8fbfff` in the default theme and the nearest blue to the `#7699fe` in the
    target image. `plan` takes `accent`, amber `#d7a65a`. A `color` setting still wins, because the setting is
    read before the default applies. The pin is by name, so a user file named `build.md` or `plan.md` with no
    `color` keeps the pin. Judgement call: `build` takes `user`, not a new blue slot, because the theme has one
    blue and it already carries the user message. Cost if wrong: `build` and user messages share a colour, and a
    new slot would split them. Judgement call: `plan` takes `accent`, because amber is distinct from `user`'s blue,
    yolo's error red, and the shell's success green. Cost if wrong: amber is also the warning and accent colour in
    places, so `plan` can read like a highlight; a new slot would fix it.
2. **Heavy bar.** `┃` (U+2503, heavy vertical) replaces `▏` (U+258F), which replaced `▌`. The user chose the heavy
   vertical over the thin block. Judgement call: `┃` is one cell wide, the same as `▏`, so the bar's gap and the
   input's column do not move. Cost if wrong: a glyph change in one place, `bar_paint` in `src/tui.rs`.
3. **Agent colour.** An agent's `color` setting names a theme slot (`accent`, `user`, `success`, `tool`, `info`).
   If it is absent, the agent takes the slot given by a fixed hash of its name, modulo five. The hash is a plain function of the name bytes (for example FNV-1a), not Rust's randomised default hasher, so the slot is the same in every run and on every machine. Judgement call: slot
   names, not raw hex, so every theme keeps its own colours. Cost if wrong: an agent that wants an exact colour
   needs a theme change. Judgement call: `info` names `Slot::Code`, since the theme has no info slot and the code
   slot is the most distinct of the rest in the default theme. Cost if wrong: `info` reads like code text, and a
   theme change or a new slot would fix it.
4. **Persistence.** An agent keeps its colour for the session. Changing the agent list reassigns only the agents
   without a `color` setting.
5. **Yolo uses fixed red.** In yolo the composer bar on every block row and the footer agent name use the
   theme's error slot, whichever agent is active. The agent colour is not used in yolo. The `Yolo shows in
   colour` requirement of the tui spec agrees. Judgement call: the user decided that the mode must stay visible
   by colour, so yolo's fixed red overrides the agent colour. Cost if wrong: a yolo session shows no agent colour.
7. **Shell draft uses fixed success.** While the input begins with `!`, the composer bar on every block row and
   the footer name `Shell` use the theme's success slot, whichever agent is active. This replaces the
   next-agent colour the shell draft took before. Judgement call: success is the slot that is distinct from the
   agent accents and from yolo's error red. Cost if wrong: a different slot is one line in `shell_slot` (`src/tui.rs`).
   Yolo wins over a shell draft, so the red shows in yolo whatever the input holds.
6. **Unknown colour.** An unknown `color` name takes the agent's position colour, and start-up prints one line
   naming the agent and the bad value before the screen opens.

## Risks

- Risk: the input text sits on the panel fill, so it must keep its contrast in every theme. The contrast test
  covers the theme text against the panel background for every theme.
- Risk: two agents can share a colour when five slots run out. Accepted; the name still shows.

## Expected bytes

The change restores the box fill, removes the edge row and its helper, and adds one colour lookup. The size change is measured with `./scripts/size.sh`
after implementation. No fixed figure is claimed.
