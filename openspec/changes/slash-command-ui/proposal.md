# Slash commands: modal, argument autocomplete, or immediate action

## Why

Slash commands use different interactions with no shared rule. Some open a picker, some take a typed argument with no
help, and some print their output into the transcript. The user wants one rule, applied per command.

## What Changes

- Each command has one of three styles: a modal, an argument autocomplete, or an immediate action with a toast.
- `/effort`, `/verbosity`, `/mode`, `/change`, `/skill`, `/agent`, `/theme`, and `/provider use|edit|delete` autocomplete their argument.
- `/help` opens in a scrollable modal, and `/diff` opens in a modal when long and stays in the transcript when short.
- Commands that take no argument act at once and confirm with a toast.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the three slash command styles, the argument autocomplete, and the help and diff viewer.

## Out of Scope

- `/goal` text, and `/bind` and `/unbind` key capture.
- The contents of each modal.

## Impact

- Code: the slash command dispatch in `src/tui.rs` (`run_command`, `argument_picker`), the argument autocomplete, and the help and diff viewers.
- Order: after `toast-style` and `model-no-bar`, which touch the same drawing code.
