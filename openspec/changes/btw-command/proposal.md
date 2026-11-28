# /btw: a side question that does not join the conversation

## Why

A quick question during a long session either joins the conversation and changes its history, or needs a new session.
The user wants a way to ask a side question without either.

## What Changes

- `/btw <question>` sends one request with the session's context, shows the answer in a modal, and leaves the
  conversation history unchanged.
- A main turn keeps running while the side answer is in flight.
- `/btw` sends no tools, so it cannot change files or run commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-loop`: a new requirement for the side question path.

## Out of Scope

- Keeping a side conversation going across several questions.
- Saving side answers to the session log.

## Impact

- Code: the `/btw` command in `src/tui.rs`, a side request in `src/agent.rs` with no tools and no history write, and a
  modal for the answer.
- Cost: one extra model request per `/btw`, sent only when the user asks.
