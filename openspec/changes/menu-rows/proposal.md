# Command and @ menu rows: no gutter, rail track, no wrapped descriptions

## Why

The command and `@` menus add a two-space gutter before each item, so their names sit away from the rail. The scroll
track is drawn in the item text area, not on the rail. The highlighted description wraps onto a second line, which
makes the menu taller and breaks the one-line rows the user expects.

## What Changes

- Each menu item starts right after the rail, with no two-space gutter.
- The scroll track is drawn in the rail column, over the vertical line.
- Descriptions never wrap. A description that does not fit is cut with `…` on its one line, for the highlighted row
  and the others.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the description requirement changes from continuing the highlighted description on a second line to
  cutting it on one line.
- `tui`: new requirements for the item gutter and the scroll track on the rail.

## Out of Scope

- The column widths and the description column position.
- Other pickers, such as sessions, models, and the directory browser.

## Impact

- Code: the command and `@` menu drawing in `src/tui.rs`, and their tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/picker/spec.md` through a MODIFIED block, and `openspec/specs/tui/spec.md` through ADDED
  requirements, both in this change.

## Narrowed (2026-12-06)

Dropped the rail, gutter and scroll-track requirements: menu-no-left removed the rail and the track. One-line rows cut with `…` stay. Found in the open-change audit against a pty capture of the installed build.
