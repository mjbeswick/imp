# Per-session to-do list

## Why

A session often has a few small tasks that are neither a message to send
(`/queue`) nor a multi-round target (`/goal`). Today they live in the user's
head or in a scratch file. A list kept with the session gives them a place
that survives a restart, a resume, and a fork.

## What Changes

- `/todo` lists the session's items. A bare `/todo` opens a picker.
- `/todo add <text>` adds an item. Multi-line text opens the composer with
  Alt+Enter; the first line is the title, the rest is the description.
- `/todo done <n>` and `/todo rm <n>` act on item `n`. `/todo clear` removes
  every item.
- Items are numbered per session from 1. A number is never reused, even after
  removal.
- Items are saved in the session file, so they survive a restart and `-r`, and
  `/fork` copies them.
- The picker shows titles only, cut with `…`. Opening an item shows its full
  text.
- Title: 1 to 120 characters, not empty. Description: up to 4000 characters.

## Out of Scope

- An agent tool to read or change the list. Added later if asked for, since it
  adds a tool schema to every request.
- Linking the list to `/goal`.
- A count on the status line.
- A list shared through a project file.

## Impact

- New capability `todos` (spec added with this change).
- `src/store.rs`: an optional field in the session metadata, read as empty when
  missing, like the goal field.
- `src/tui.rs`: the command, the picker, and the detail view.
- README: the command in the commands section.
- Expected size: about +1.5 to 2 KB. Measured at archive.
