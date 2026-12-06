# Design

## Context

- `prompt_box` in `src/tui.rs` builds the body of the prompt box. It starts with one blank row, then the input
  rows, then one blank row, then the footer. `boxes::draw_box` adds the top edge above the body and the bottom
  edge below it.
- So the box today draws: top edge, blank, input, blank, footer, bottom edge. The change removes the first blank.
- `composer` holds the height budget. The input budget is `(space / 2).clamp(1, 8)`, capped by
  `space.saturating_sub(5).max(1)`. The `5` counts the non-input rows of the box at the time `box-half-edges`
  was written: top edge, leading blank, trailing blank, footer, bottom edge.

## Decisions

- Remove the leading blank in `prompt_box`. The body becomes the input rows, a blank row, and the footer.
- Lower the cap from `saturating_sub(5)` to `saturating_sub(4)`. The non-input rows are now top edge, trailing
  blank, footer, and bottom edge, which is four. The transcript keeps at least one row as before, and no row is
  lost to a budget that counts a row the box no longer draws.

Judgement call: the budget cap changes from 5 to 4 — the cap is the box's non-input row count, and it counted the
removed blank row — cost if wrong: the transcript loses one row at the smallest terminal heights, and the cap is
one number to revert.

- The `clamp(1, 8)` on the input budget and the `space / 2` share are unchanged.
- The footer's position and the bottom edge are unchanged.

## Risks

- A test that reads the row above the input as a blank row will fail. Those tests are updated to read the row
  directly under the top edge as the input.
- A terminal height at which the budget change alters the transcript row count shows one more transcript row.
  The tests that pin the transcript at fixed heights are checked in the full test run.
