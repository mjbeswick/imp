# Design

## Principle

Remove, do not port. Each modal feature either maps onto something the command menu already draws, or it goes.
No new layout code is written.

## One renderer

`overlay` sends every `Pending::Pick` to `command_menu`. `command_menu` already draws full-width rows, the top
edge, the description column, matched letters, the selection highlight and the scroll window. The other pickers
use the same window height as the command menu, and scroll.

Removed: `modal_frame`, `modal_width`, `place_modal`, the width and clamp rules, the title row, the `>` filter
row, the rule, the padding rows, the panel fill and the hint border. Kinds that only the modal used, such as the
session tag column, keep their row content because `picker_lines_from` builds it, not the frame.

## The filter

The command, `@` and editor menus filter on the composer text, as now. Every other picker keeps its own
`picker.filter`, and `pending_row` draws it in the prompt row as `<title>: <filter>` with the caret, the same way
`Pending::Prompt` and `Pending::SettingField` are drawn. The draft in the composer is not changed, so it returns
when the picker closes.

## The provider form

`provider_form_overlay` keeps its field rows and loses its frame. The rows draw full-width above the prompt,
under the top edge, with the caret in the current field's row, as now. Its title, `provider <name>`, moves to
the prompt row, and its keys line moves to the status line.
Moving the caret to the prompt row was rejected: the `dialect` choice, the masked key and Tab completion would each
need new prompt-row code.

## Keys in the status line

While a picker is open, the right of the status line shows its keys, `enter choose · esc close`, then each row
action, in place of the figures. When the picker closes, the figures return. Hints are text only, with no click
targets. The settings picker's note that names the config file becomes its first row, muted and not selectable, so it
is in view when the picker opens.

## Ctrl+P

The Ctrl+P handler, the palette list of key actions and the `ctrl+p commands` hint are removed. `Key::Ctrl('p')`
falls through to user bindings. The keys card and `/help` lose the Ctrl+P row. The test that checks every listed
key acts no longer has palette rows to check.

## Expected bytes

A decrease. The modal frame, the width rules, the provider form overlay and the palette go, and no drawing code is
added.

Measured after task 3.1 with `./scripts/size.sh`: 1122880 bytes, a decrease of 16560 bytes from 1139440 bytes.

## Risks

- The other pickers lose their title. The prompt row's `<title>:` label replaces it.
- A long description is cut to one row, as in the slash list. The highlighted row no longer continues it on a
  second row.

## Real-terminal check

Run on 2026-12-07 in tmux at 100×30 with the installed release build, from an empty scratch folder.

- `/theme` then `gru`: the top edge, then `gruvbox-dark` and `gruvbox-light` on the two rows above the prompt. The
  prompt row reads `▌ theme: gru`. The status line ends with `enter choose · esc close`.
- `/settings`: the note row `auth, render, pass_env, allow: in the config file, ~/.config/imp/config` is first, and
  the highlight starts on `start mode`. Every row is full width, with no border.
- `/provider`: five provider rows above `▌ provider:`. The status line ends with
  `enter choose · esc close · use ctrl+u · configure ctrl+e · delete ctrl+x · new ctrl+n`.
- Ctrl+E on a provider: seven field rows with the caret in the `base` row. The prompt row reads
  `▌ provider deepseek-custom`, and the status line reads `↑↓ field · ←→ caret · Enter next · Esc cancel`.
- `/sessions`: the rows end on the row above `▌ sessions:`. The status line lists
  `current directory ctrl+a · delete ctrl+x · rename ctrl+r`.
- Ctrl+P on an empty prompt: nothing opens, and the status line ends with the cost.
