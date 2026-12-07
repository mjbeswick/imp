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

## Status after the first pass

- Reproduced in the unit harness and fixed: the keys modal at 48 columns
  dropped every description. The key column is now capped (task 1.4).
- Not reproduced in the unit harness: the `/help` row wrap and the mode picker
  overlapping the status row. Both were seen only in the pty. Their tasks stay
  open until a pty capture shows the cause (task 1.6).
- The help rows in the harness wrap with an aligned second line, which is the
  designed behaviour; the pty capture shows a cut `…` plus a continuation, which
  is a different output. Settle which is correct before changing either.

## Help fix (2026-12-06)

The help text was wrapped to the terminal width less two (98 at 100 columns), but the modal is at most 90% of the screen, so the viewer cut each long row with `…` while its wrapped rest still showed below. `/help` in the chat now builds its table unwrapped (`help::chat_commands`) and wraps only the closing note, to the modal text width. Re-captured `03-help-100.txt` after the fix. Size 1139424 bytes, unchanged.
