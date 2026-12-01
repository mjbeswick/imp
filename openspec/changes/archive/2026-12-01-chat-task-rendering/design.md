# Design

## Task row summary

`describe` in `src/agent.rs` has no arm for `task`, so the row falls through to the tool name. Add an arm that reads the
`agent` and `prompt` arguments:

- `task <agent>: <prompt>`, with the prompt flattened to one line and cut at 60 characters with `…`.
- With no `agent`, `task: <prompt>`. With no prompt, `task <agent>`.

The row keeps the existing tool-row path, so Ctrl+E shows the full arguments as it does for other tools.

## Finish line

`task_line` output is pushed with `Role::Thinking`, and the row drawer prefixes the first row of thinking with `~ `. Add
`Role::Summary`, painted with the muted slot as thinking is, and draw it without a prefix. Other roles stay unchanged.

The finish line keeps its text, its verbosity gate, and its line-mode output on stderr.

## Not in scope

Child tool row naming and drill-in on the `task` row (subagents change, section 5) stay in the subagents change.

## Rejected

- Keeping `Role::Thinking` and stripping the marker by text match: fragile, and a model reply can start with the same text.
