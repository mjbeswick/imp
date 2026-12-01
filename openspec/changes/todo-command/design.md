# Design

## Context

- Session metadata is `Meta` in `src/store.rs` (around line 589). The goal is an
  optional field on it, read from the JSON file by `saved_goal` (around line
  758) and written in the same `serde_json::json!` block (around line 828). Old
  files have no key and read as `None`. The todo list follows that pattern.
- `/goal`, `/queue`, and the other value commands are handled in `run_command`
  (`src/tui.rs`). `/queue` already shows a list with add, pop, delete, and clear,
  so the todo subcommands use the same words.
- Pickers are `Picker` with a `PickKind`. Rows are built in `picker_row` (around
  line 2712). Descriptions wrap to at most two lines, then cut. Titles alone fit
  one row, so the list uses the existing picker.
- Composer newlines: Alt+Enter inserts one, so a multi-line item is typed in the
  composer and sent with `/todo add` as its first word. The slash command reads
  the whole draft, so the first line is the title.

## Decision

- Add to `Meta`: `todos: Vec<Todo>` and `next_todo: u64`, both with serde
  defaults so old files read as an empty list and number 1.
- `Todo { n: u64, title: String, description: String, done: bool }`.
  The text is split at the first newline when added, so the stored form is the
  title and the description separately.
- `next_todo` only grows. `clear` removes the items and keeps `next_todo`, so
  numbers are never reused.
- `/todo` with no argument opens a `PickKind::Todo` picker. Rows show `[x]`/`[ ]`,
  the number, and the title; never the description. Enter writes the item's state,
  title, and description into the transcript. This changed from a separate detail
  screen: the transcript already wraps long text, so no new layout code is needed.
- `/todo add`, `done`, `rm`, `clear` change the list and save the meta.
- `/fork` copies the list. The copy keeps the numbers and `next_todo`.
- Limits: title 1 to 120 characters, description up to 4000. Checked when added.

## Expected size

About +1.5 to 2 KB of release binary. The measured figure goes in the archive
commit message (`./scripts/size.sh --record`).

## Risks

- The detail is written to the transcript, not a new screen (see Decision).
- A list that grows without limit would make the saved file large. The item
  caps bound one item; there is no cap on the count. Revisit if that matters.
- `/todo done` on a numbered item must not change any other number.
