# Design

## Context

Citations are to `main` at `ad89e6ea`, pushed to origin.

- The picker panel fill is `Palette::panel` (`src/tui.rs`, around line 526), which derives its colour from the
  theme's `Text` slot: a dark text colour gives a near-white panel, a light one gives a near-black panel.
  `panel_rgb` is the shared derivation, and `panel_bg` uses it for the composer block.
- The picker item rows are drawn by `picker_row` and then `boxed` (`src/tui.rs` around lines 2480 and 7846). Neither
  wraps the text in a theme colour. The overlay's row loop (around line 7728) calls
  `styled_state(state, self.boxed(...))`, which adds only strike or dim for provider states. Plain row text
  therefore takes the terminal's default foreground.
- Role colours are set by `Palette::paint` (around line 598): `User` maps to `Slot::User`, `Thinking` and
  `Context` to `Slot::Muted`, `Info` to `Slot::Accent`, and `Border` to `Slot::Border`.
- The theme tables are in `src/theme.rs`. `default-light` has text `#1f2328` and select `#ddf4ff`, so its panel
  is near-white (text luma is dark). `default` has text `#e6e6e6` and a near-black panel.
- The reference screenshot shows light labels on a light panel under `default-light`, in a dark terminal.
- The filter cursor is the terminal's own block cursor, placed by `\x1b[{y};{x}H` and `\x1b[?25h` at the end of
  the filter text (`overlay`). With an empty filter it sits on the first placeholder letter.

## Decisions

1. **Explicit text colours.** Each picker text run is wrapped with `Palette::paint`: labels in `Role::User`
   (`Slot::User`), the description and the `current` word in `Role::Thinking` (muted), the title placeholder in
   muted, and the filter text in `Role::User`. The highlighted row keeps `Palette::select`, which already sets
   its own background and text colour.
2. **Marker colours.** The `■` current marker and the `▎` accent bar are painted in `Role::Info` (the accent slot).
   Both were default-coloured before.
3. **Contrast test.** A test iterates every theme in `THEMES` (except `mono`) and checks the contrast of
   `Slot::User` and `Slot::Thinking` against the panel colour, and of the select text against the select
   background, at 4.5:1 or better. Judgement call: the check uses the panel that `panel_rgb` derives, so it tests
   the colours a user sees. Cost if wrong: a theme that passes here may still look weak in a terminal's own
   palette.
4. **Failing themes.** If the check fails for a theme, its `User` or `Thinking` value is adjusted toward the
   panel's opposite until it passes, one row per theme. Judgement call: change the table value rather than the
   panel formula, so each theme keeps its own look.
5. **Cursor on an empty filter.** The terminal cursor is not shown while the filter is empty, and shows on the
   first typed character. Judgement call: hiding the caret keeps the placeholder legible; the alternative is
   moving the caret after the placeholder. Cost if wrong: the open picker has no visible cursor until typing.

## Risks and assumptions

- Assumption: the terminal's palette does not override the theme's colours for these slots. True for truecolour;
  the 256-colour fallback goes through `to_256`, and the contrast check runs on the truecolour values, so the
  256-colour rounding may shift a value slightly. The check also covers the fallback values.
- Risk: some themes may fail the contrast test and need table edits. Those edits change the theme's look, so
  each is listed in the report.
- Risk: the cursor requirement changes an existing picker scenario. The spec delta replaces it.

## Expected bytes

The change adds colour wrapping to the picker text and a contrast test. The size change is measured with
`./scripts/size.sh` after implementation; no fixed figure is claimed.
