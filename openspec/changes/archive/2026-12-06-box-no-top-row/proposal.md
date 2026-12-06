# Remove the blank row above the input in the prompt box

## Why

The prompt box has a blank body row between its top edge and its input. The user sees that row as wasted
space inside the box, and asked for it to go. The blank row below the input stays, so the input still has
breathing room before the footer.

## What Changes

- The prompt box draws its input directly under the top edge, with no blank row between them.
- One blank row still sits between the input and the footer.
- The footer and the bottom edge are unchanged, and the status row still follows the bottom edge.
- The composer's height budget counts the non-input rows of the box. One row fewer is non-input, so the budget
  drops by one, and the transcript keeps the row it gains.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the prompt box layout. This change supersedes the rule in `agent-accents` that one blank row sits above
  the input inside the block, and the layout that `box-half-edges` describes for the body rows. Both are not yet
  archived. The new requirement says what the box shows from the top edge down.

## Impact

- `src/tui.rs`: `prompt_box` drops its leading blank row, and `composer` lowers the non-input row count in its
  height budget by one.
- `src/tui/tests.rs`: the composer tests that counted the blank row above the input are updated, and new tests
  pin the row order.
- No change to the footer, the bottom edge, the picker, the command menu, or the status row.

## Superseded (2026-12-06)

Closed without applying its spec. `prompt-simple` removed the prompt box: the input sits under a rule with a `build>` label. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
