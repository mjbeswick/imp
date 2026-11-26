# Tab cycles the agent

## Why

The spec says Tab cycles the agent when the draft is empty and no picker is open, and Shift+Tab cycles the
permission mode. The code does not match. Shift+Tab cycles the agent, Ctrl+B cycles the mode, and Tab only
completes slash commands. A user who presses Tab expecting the agent to change gets nothing.

## What Changes

- Tab cycles the agent when the draft is empty and no picker is open, as the spec says.
- A draft that begins with `/` still completes slash commands on Tab. Other drafts are unchanged by Tab.
- Shift+Tab cycles the permission mode, as the spec says. Ctrl+B also keeps cycling the mode.
- Shift+Tab no longer changes the agent. **BREAKING** for Shift+Tab users who relied on it for the agent.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the Tab and Shift+Tab requirement, for the keys each one cycles.

## Out of Scope

- The agent profiles, their order, or how a switch applies mid-turn. Those keep their current behaviour.
- The Tab key inside pickers, which already chooses or moves within the picker.

## Impact

- Code: the Tab and BackTab arms in `src/tui.rs` (around lines 3861 to 3863), `cycle_agent`, and the
  permission-mode cycle.
- Tests: the agent and mode key tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/tui/spec.md` through a delta in this change.
