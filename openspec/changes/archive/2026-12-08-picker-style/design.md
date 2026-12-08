# Design: picker-style

## Row layout

One function draws every list row:

```
> label         description or value
  longer-label  description
```

- Gutter: 2 columns. `>` and a space on the highlighted row, two spaces on the others. The highlighted row also
  takes the select background, so it is visible with and without colour.
- Label column `L`: the longest label among the rows that are not headings, at most `max(12, inner * 2 / 5)`. A
  longer label is cut with `…`. Names are never cut: for commands, models, providers, agents, themes and modes,
  `L` is the longest label, and in the `@` menu it is at least the longest skill name.
- Description: starts at column `2 + L + 2` and is cut with `…`. A picker with no descriptions draws labels only.
- Headings: one plain row, indented one column, as now.
- Kept as they are: the session picker's directory on the highlighted row only, its change tags, the provider
  state styling, and the `@` skill labels.

The settings note is a heading, so it no longer widens the label column, and the values sit next to their labels.

## Prompt row

- The rule above the input goes. The agent name in the prompt keeps its colour, red in yolo and green for a shell
  draft, so the rule's colour signal stays.
- A picker with its own filter draws `{agent prompt}{title}: {filter}` with the caret, as `build> settings: ver`.
  The `▌` lead goes.
- The keys of the open picker, or a notice while the status row is hidden, end the first prompt row, right
  aligned, with two spaces before them. When they do not fit, `enter choose` and `esc close` go first, since
  every picker has them; when the row actions alone do not fit, all go.

## Status row

`status` in the config is a comma-separated list. Fields:

| Field | Shows |
|---|---|
| `dir` | the session directory |
| `state` | goal, sessions, unread, running turn, task figures, think, queue editing, waiting |
| `context` | tokens and share of the window |
| `model` | the model name |
| `mode` | the permission mode |
| `effort` | the effort as bare `/effort` names it |
| `cost` | the cost, where it is known |

`dir` and `state` stay at the left; the figures sit at the right in the order listed. The default is every field, in this order, which draws the row as it is now. `status = off` hides the row, and the
transcript takes its row. An unknown field name is reported like an unknown key and ignored. The notices (mouse
released, retry, shell draft, queue navigation) are not fields: they take the status row when it is shown, as now,
and move to the prompt row while it is hidden.

## Size

Expected: between 1 KB smaller and 2 KB larger. The top edge, the rule, the `■` gutter and several column rules
go; the `status` parser and the field filter come in.

Measured: 1122896 bytes, 48 bytes larger than 1122848. `cargo test` passes: 1146 unit, 10 line-mode and 5
terminal tests. `openspec validate --all --strict` passes.

Real terminal, tmux at 100×30, 2026-12-08: the slash list, `/settings`, `/theme`, `/sessions` and `/skill ` draw
`>` rows with no edge and no rule, and the prompt row reads `build> <title>: ` with the keys at its right end.
With `status = off` no status row is drawn, the prompt is the last row, and a `!ls` draft ends the prompt row with
`shell · local · not sent to the model`.
