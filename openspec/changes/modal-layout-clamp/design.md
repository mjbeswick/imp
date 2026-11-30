# Design

## Context

- Modal drawing lives in src/tui.rs; the boxes helpers are in src/tui/boxes.rs.
- The help rows come from the command table in src/help.rs.
- The status line is drawn on the last row; the picker height is computed from the
  number of entries, so a picker can reach the status row.

## Decision

- Cut long text rather than wrap it. Wrapping a row adds a row the height
  calculation does not count, which is the cause of the overlap.
- Reserve the status row when computing a modal's height.
- At narrow widths, give the key column a maximum width and the rest to the
  description.

## Expected size

Small. Measured at archive.

## Risks

- Changing the picker height changes the layout of every picker. Tests must
  cover the theme, model, and keys modals, not only the ones seen in the walkthrough.
