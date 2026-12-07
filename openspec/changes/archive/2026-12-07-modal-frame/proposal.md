# Modals return to the bordered frame

## Why

The pickers and dialogs were redrawn on a filled panel with no border. The user wants the earlier bordered design back,
with the title and counter on the top border and the key hints on the bottom border.

## What Changes

- Every picker and dialog is a bordered frame again.
- The title and the position counter sit on the top border, and the key hints sit on the bottom border.
- The filter has a `>` prompt and a rule below it; the highlighted row has a `▶` marker and the select background.
- The provider form and the message actions use the same frame.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the bordered modal frame, superseding the panel-filled picker design.

## Out of Scope

- The autocomplete, which is not a modal and keeps its own design.
- The contents of each picker.

## Impact

- Code: the picker and dialog drawing in `src/tui.rs` and the shared frame in `src/tui/boxes.rs`, and their tests.
- Order: after `toast-style` and `prompt-divider`, which touch the same drawing code.
