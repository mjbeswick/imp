# Design

## Top edge

`command_menu` draws the top edge when `edged` is true, and reserves its row in `room`. Drop the edge row and its
reservation. The query row takes the first row above the items, so the menu keeps the same height rules.

## Query row

`query_line` returns `> ` + filter + gap + count. Replace it with: a run of `─` in the border slot from column 0 up to
the count, then a space and the count in the muted slot. The filter text is not drawn: the composer below shows it.
The count keeps its `matches/items` form.

If the terminal is narrower than the count, the line shows the count alone.

## Rows

- Unselected rows: `fill` pads with the panel background. Replace it with a plain pad to the width, so no background is
  set.
- Selected row: `select_styled` paints the `select` background. Replace it with the row text as drawn, keeping the `>`
  marker and the user text colour. Under `mono` the selected row stays reversed.

## Rejected

- Keeping the filter text beside the line: the composer already shows it, and the line would read as two things.
- A new role for the line: the border slot already paints rules.
