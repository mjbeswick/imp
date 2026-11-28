# A simpler prompt: a rule, the agent label, and the input

## Why

The prompt box has a panel fill, half-cell edges, and a footer. The user wants a simpler prompt: a coloured rule above
the input, and the agent name with a `>` prompt on the input's row.

## What Changes

- A full-width rule line in the agent's colour sits above the input.
- The input row begins with the agent name and `>`, both in the agent's colour.
- The panel fill and the half-cell edges are removed.
- The model, mode, and effort move from the footer to the status row below. The status row SHALL show them, after the path and the token count, so the footer line is removed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the simpler prompt, superseding the prompt box design.

## Out of Scope

- Modals and the autocomplete, which have their own changes.
- The status row contents, except that the model, mode, and effort are added to it.

## Impact

- Code: the prompt drawing in `src/tui.rs` (`prompt_box`, `composer`) and the shared box in `src/tui/boxes.rs`, and their tests.
- Order: after `modal-frame`, since both change the drawing code.
