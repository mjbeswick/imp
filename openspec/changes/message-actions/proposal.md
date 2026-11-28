# Message actions: click a sent message for Jump, Revert, Copy, and Fork

## Why

A sent message has no actions. The user wants a click on a sent message to open the actions, and Revert needs a rollback
of the file changes made from that message onward.

## What Changes

- Clicking a sent message opens a modal with Jump, Revert, Copy, and Fork.
- Revert restores the files changed by the edit and write tools from that message onward, and removes those messages.
- Each edit and write records the file's content before the call, so Revert can restore it.
- Shell-command changes are not reverted, and the confirmation says so.
- Revert asks first and changes nothing on cancel.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the message actions modal and for Revert.

## Out of Scope

- Reverting shell-command changes.
- Reverting across a session fork or after a compaction that removed the messages.

## Impact

- Code: the mouse click on the transcript in `src/tui.rs`, the message actions picker, the edit and write tools in
  `src/agent.rs` (recording the pre-edit content), and the session log in `src/store.rs` for the records.
- Cost: one stored copy of each edited file's pre-edit content per tool call in the session log.
