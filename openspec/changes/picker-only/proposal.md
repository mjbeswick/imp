# Every list is the picker above the prompt

## Why

imp has two list layouts. The slash, `@` and editor lists draw as full-width rows above the prompt. Every other
list (sessions, models, themes, settings, help, keys, background, message actions) and the provider form draw as
centred bordered modals with their own title row, filter row, rule, width rules and key-hint border. The two
layouts double the drawing code and its tests. imp is for low-power devices, and the user wants the most efficient
UI: one layout, no frame, and fewer keys to learn.

## What Changes

- Every picker draws as rows above the prompt, the same way as the slash list, with the half-cell top edge.
- The centred modal frame is removed: its title row, filter row, rule, width rules, padding and key-hint border.
- A picker's filter is shown in the prompt row as `<title>: <filter>`, the same way the rename and setting fields
  are already shown.
- The provider form draws its fields as picker rows. The field being edited is shown in the prompt row.
- The open picker's keys (`enter`, `esc` and row actions such as `delete ctrl+x`) show at the right of the status
  line, in place of the modal's bottom border.
- **BREAKING** Ctrl+P and the command palette are removed. The slash list reaches every command. The status line no
  longer ends with `ctrl+p commands`. A user can still bind `ctrl+p` to a command.
- Clicks on key hints are removed. Clicks on picker rows stay.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: one layout above the prompt; the filter in the prompt row; keys in the status line; the palette and
  every frame, width, padding and title-row requirement removed.
- `tui`: no centred overlay; no Ctrl+P; the status line ends with the cost or with the open picker's keys; the
  modal frame requirements removed.
- `keys`: bindings show in the slash list only.

## Out of Scope

- Inline output in the terminal's scrollback. That is the next change, `inline-screen`.
- What each list contains, and what Enter and the row actions do. Only the drawing and the filter's place change.
- Confirmations, questions and one-field prompts, which already draw in the prompt row.

## Impact

- Code: `src/tui.rs` (`overlay`, `modal_frame`, `modal_width`, `place_modal`, `provider_form_overlay`,
  `command_menu`, `pending_row`, `status_line`, the Ctrl+P handler and the palette list), `src/help.rs`, and the
  tests in `src/tui/tests.rs`.
- Binary: expected to shrink. See `design.md`.
- Order: applies after the archive of `modal-frame`, `modal-layout-clamp`, `provider-form-modal`,
  `background-view` and `sessions-modal`.
