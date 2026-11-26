# Design

## Context

Citations are to `main` at `ae68f6f1`, where the composer-polish stack has landed.

- `Key::Tab => self.sync_menu()` and `Key::BackTab => self.cycle_agent(tx)` are in the composer key match in
  `src/tui.rs` (around lines 3861 to 3863). The comment there says Shift+Tab changes the agent, with or without
  a draft.
- Ctrl+B steps the permission mode (around line 3864).
- Terminals send Tab as byte 0x09 (decoded at line 869, and as CSI 9 at line 990). Shift+Tab is CSI Z (line 925).
- `cycle_agent` (around line 4558) returns when fewer than two agents exist. It sends `Cmd::SetAgent`. During a
  streaming turn it sets `agent_next`, and otherwise it sets `agent`.
- The main spec, requirement "Tab cycles the agent and Shift+Tab the mode" (`openspec/specs/tui/spec.md`, line
  1828), says Tab cycles the agent with an empty draft and no picker, Shift+Tab cycles the mode, and a draft
  that holds text leaves Tab doing nothing.
- The requirement "Tab completes slash commands" (line 1246) requires Tab to complete a typed `/` command.
- Pickers handle Tab themselves (around line 6081).

## Decisions

1. **Tab routing.** With no picker open: a draft that begins with `/` completes the command, as today; an empty
   draft cycles the agent; any other draft is left alone. With a picker open, Tab keeps its picker meaning.
   Judgement call: a slash draft gives Tab to completion, not to the agent, because both behaviours are in the
   spec and completion is the more specific one. Cost if wrong: Tab on a `/` draft never switches the agent.
2. **Shift+Tab.** Shift+Tab cycles the permission mode, as the spec says. Judgement call: Ctrl+B also keeps
   cycling the mode, so no existing shortcut is lost. Cost if wrong: Ctrl+B is an extra key the spec does not list.
3. **Agent switch behaviour.** Unchanged: the switch applies at once when idle and at turn end when streaming,
   with no transcript line.

## Risks

- Risk: some terminals send Shift+Tab as Tab with a modifier that the decoder reads as Tab. The terminal check
  covers this.
- Risk: users who used Shift+Tab for the agent need to learn the new key.

## Expected bytes

The change swaps two key arms and adds one guard. The size change is measured with `./scripts/size.sh` after
implementation. No fixed figure is claimed.
