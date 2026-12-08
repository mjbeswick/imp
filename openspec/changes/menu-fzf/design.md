# Design

## No query line

The query line repeated the composer's text two rows lower. Its only new fact was the `n/m` count. Remove it, with
the count, so the menu gives that row to a result. The top edge stays, and it takes the colour of the first result
row under it: the select colour when that row is selected, the panel colour otherwise.

Expected release binary change: a decrease of under 1 KiB, from deleting `query_line` and its branch in
`command_menu`.

## Real-terminal check

Run on 2026-12-08 in tmux at 100×30 with the installed release build. Typing `/he` lists `/help`, `/theme` and
`/shell` with no query line. `/help` carries `>` and the select background; the matched `he` in each row is in the
accent colour.
