# One picker style, no rule, and a configurable status row

## Why

The slash list and the other pickers look different. The slash list has a 1-column indent, the others a 3-column
gutter, and the settings values sit at the right edge because the settings note counts as the longest label. The
prompt row also changes: the slash list keeps `build> /` under a rule, and the other pickers replace the row with
`▌ settings:`. The half-cell top edge and the rule each take a row to separate what the panel colour already
separates. The status row cannot be hidden.

## What Changes

- Every picker draws its rows one way: a 2-column gutter with `>` on the highlighted row, the label, then the
  description or value in one aligned column. The label column fits the longest label, up to two fifths of the
  width; a longer label is cut with `…`. Command names stay whole. Heading rows do not count.
- The current entry is marked by `current` in its description only. The `■` goes.
- No half-cell top edge above a picker or the provider form, and no rule above the prompt.
- The prompt row always starts with the agent prompt, such as `build> `. A picker with its own filter adds its
  title: `build> settings: ver`.
- The open picker's keys move from the status row to the right end of the prompt row. They are dropped when the
  draft leaves no room.
- A new config key, `status`, lists the status row's fields in order: `dir`, `state`, `context`, `model`, `mode`,
  `effort`, `cost`. `status = off` hides the row. While the row is hidden, its notices (mouse released, retry,
  shell draft, queue navigation) show at the right end of the prompt row.
- The skill list keeps a switched-off skill's description.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the row layout, the current mark, the filter in the prompt row, the keys, and no top edge.
- `tui`: no rule, the selected-row mark, the autocomplete edge, and the status row fields.

## Out of Scope

- The transcript, the user message box and its edges.
- `inline-screen`.

## Impact

- Code: the picker rows, the prompt rows, the status line and the overlay in `src/tui.rs`; the `status` key in
  `src/config.rs`; the skill items.
- Tests: picker layout, prompt row, status row, and config parsing.
