## Why

A code review of the todo-command and rename-notice-once work found bugs: `/todo` shows the previous session's
items after resume, new session or fork in the same pane; `/rename` shows the new title even when saving it fails;
a session that only ever had to-dos cannot be opened after `/todo clear`; `/rename` and `/todo` print nothing while a
turn runs, inviting duplicates; `/todo` followed by Alt+Enter is not recognised; two doc comments sit on the wrong
functions. The todos spec also still has the placeholder Purpose left by the archive.

## What Changes

- The worker sends the session's to-do list after resume, new session, fork and fork-at.
- The top bar takes a `/rename` title only once the worker confirms the save.
- A session whose file shows it has had a to-do stays openable after `/todo clear`.
- `/rename` and `/todo` during a running turn say at once that they apply when the turn ends.
- `/todo` is recognised when any whitespace, a newline included, follows it.
- Doc comments move back to `saved_goal` and `send_replay`; the todos spec gets a real Purpose.

## Impact

- `src/tui.rs`, `src/store.rs`, `openspec/specs/todos/spec.md` (Purpose only).
