# Proposal

## Why

Opening a file in the GUI currently requires typing its path from memory.
Directory navigation already has its own command.

## What Changes

- Replace the GUI-opening slash command `/open` with `/editor` in the TUI and line mode.
- Offer file and directory completion for `/editor ` in the TUI. Tab completes the draft and Enter opens the target.
- Keep the current-directory default and existing target checks.

## Capabilities

### Modified Capabilities

- `tui` governs the GUI editor command and path completion.

## Impact

Command dispatch, help, TUI path suggestions, and their tests.
