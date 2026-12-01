# The autocomplete has no background, and its query row is a thin line

## Why

The autocomplete draws a grey band above its rows, a filled background behind every row, and a blue highlight on the
selected row. The query row shows a `>` in front of the typed filter. The user wants the menu plain: no top band, no
row backgrounds, and a thin line in place of the `>` row that runs to the match count.

## What Changes

- The half-cell top edge above the autocomplete is removed. This reverses the requirement of the unarchived change
  `menu-top-edge`.
- Rows draw no background. The selected row is shown by its `>` marker and its text colour, not a highlight fill.
- The query row no longer shows `>` or the filter text. It is a thin horizontal line in the border colour, running from
  the left edge to the match count at the right.
- The `Autocomplete rows show a description` requirement keeps its two columns and its filter rule, and drops the
  highlight fill from its selection rule.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: removes the autocomplete top edge, adds the plain rows and the thin query line, and changes the selection
  highlight in the description requirement.

## Impact

- Code: `command_menu`, `query_line`, and `paint_matches`/`fill` use in `src/tui.rs`, and the `boxes` edge helper if it
  has no other user, plus `src/tui/tests.rs`.
- Order: depends on `menu-top-edge`, which is unarchived. Archive `menu-top-edge` first, or archive this change after it;
  the REMOVED requirement needs its text in the main spec.
- Mono theme: the selected row stays reversed, as before.
