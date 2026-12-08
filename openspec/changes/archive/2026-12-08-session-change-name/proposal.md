# Record the change a session works on

## Why

The session picker now draws a muted change name at the right of each row (`sessions-modal`), and the session store
already has an optional `change` field. Nothing writes that field, so no row shows a name in real use. A user who
works on an OpenSpec change cannot see which sessions belong to it.

## What Changes

- A session's change name is set in two ways:
  - `/change <name>` sets it, and `/change` with no name clears it. The name must be a folder under
    `openspec/changes/` of the project, or the command refuses it with the list of changes it could name.
  - When a bash command is `openspec` with a change name as its argument, and the name is a folder under
    `openspec/changes/`, the session's change name is set to that name.
- The name is saved in the session's sidecar, so it survives a restart and a resume.
- A session with no change name keeps none. Nothing is guessed from the title or the text of messages.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `session`: a new requirement for recording a session's change name.

## Out of Scope

- Changing how the picker draws the name. That is already specified in `sessions-modal`.
- Relating sessions to changes by their text or title.
- Archiving a change or moving sessions between changes.

## Impact

- Code: the sidecar write in `src/store.rs`, the `/change` command in `src/tui.rs`, and the bash result path in
  `src/agent.rs` that sees the `openspec` command.
- Tests: the store round-trip, the command, and the detection of the bash command.
- Specs: `openspec/specs/session/spec.md` through a delta in this change.
