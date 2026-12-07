# Design

## Context

- `Meta` in `src/store.rs` (around line 400) has `change: Option<String>`. It is read from the sidecar (around line 492)
  and written as `None` on creation (around lines 453 and 1385). Nothing sets it.
- `src/tui.rs` routes slash commands (around line 4834 and 5950, for example `"sessions"`). `/change` joins them.
- `src/agent.rs` runs bash calls in `dispatch_inner` (around line 1594, the `"bash"` arm).

## Decisions

1. **Two ways to set the name.** `/change <name>` is explicit. The `openspec` detection reads the bash command's
   words and matches a word against folder names under `openspec/changes/`. Judgement call: detection by matching a
   word to a real change folder, not by parsing the subcommand. Cost if wrong: a word that happens to match a change
   name sets the change. Matching only real folders keeps it rare.
2. **Refuse unknown names in `/change`.** The command lists the valid names instead of saving a typo. Judgement call:
   the explicit command is strict, the detection is lenient. Cost if wrong: a user with a new change must create the
   folder first.
3. **Saved in the sidecar.** The field already exists, so no new file is needed. Judgement call: store the name, not
   the change folder path, so a moved project keeps its label. Cost if wrong: a renamed change shows the old name.
4. **No guessing.** A session with no explicit or detected name keeps none.

## Risks

- Risk: a bash command that names a change without meaning it sets the label. The detection only sets a name, and
  `/change` clears it.
- Risk: the change list is read on each command, which costs a directory read. It is small and happens only on
  `/change` and on an `openspec` bash command.

## Expected bytes

A small command and a few lines in the store and agent. The size change is measured after implementation with
`./scripts/size.sh`. No fixed figure is claimed.

## Real-terminal check

Run on 2026-12-08 in tmux at 100×30 with the installed release build, from a scratch folder with `openspec/changes/demo-change/`.

- `/change demo-change`, then `/sessions`: the current session's row shows `demo-change` at the right, after the directory.
