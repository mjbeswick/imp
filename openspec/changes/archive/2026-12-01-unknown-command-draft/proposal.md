# Make the draft after an unknown command visible

## Why

Typing `/bogus` and pressing Enter reports `unknown command /bogus; try /help`
and keeps `/bogus` in the composer. The code does this on purpose
(`src/tui.rs` around line 7533: "keep the draft"). The kept text is not marked
in any way, so the next thing the user types is appended to it: after a few
attempts the composer read `/bogus/model/provider/cd`, and none of those
commands ran.

## What Changes

- After an unknown command, the draft stays but is selected, so the next
  keystroke replaces it. Backspace or Delete clears it. Enter still does nothing
  until the user types.
- The error line still names the nearest command, as now.

## Decision for the owner

Two options. I recommend the first.

1. Select the kept draft (recommended). Keeps the "keep the draft" intent, so a
   typo can be fixed, and stops the append trap.
2. Clear the draft on an unknown command. Simpler, but a long typo is lost.

## Out of Scope

- Changing which commands exist or the nearest-command suggestion.
- Draft handling for known commands.

## Impact

- `src/tui.rs` (the Enter handler near line 7533 and the unknown-command reply
  near line 6910), with a test for the selection state.
- TUI spec: one requirement modified with a scenario for an unknown typed command.
