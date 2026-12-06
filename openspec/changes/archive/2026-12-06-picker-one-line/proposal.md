# Picker rows stay on one line

## Why

The provider picker wraps the highlighted row's description onto a second line, so the row takes two lines and the
list jumps. The `menu-rows` change keeps command and `@` menu rows on one line, but the general picker rule still
allows wrapping in the other pickers.

## What Changes

- Every picker row stays on one line, including the provider, model, and session pickers.
- A description that does not fit is cut with `…` on its row.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the description requirement applies to every picker, not only the command picker.

## Out of Scope

- Column widths and the scroll window.
- The command and `@` menus, which `menu-rows` already covers.

## Impact

- Code: the picker row layout in `src/tui.rs`, and its tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/picker/spec.md` through a MODIFIED requirement in this change. The header matches the
  requirement that `menu-rows` also modifies; archive `menu-rows` first, then this change.

## Merged (2026-12-06)

Merged into `menu-rows`, which modifies the same requirement for the command and `@` menus. Its requirement text and tasks moved there as section 4; no task here had started. Archived with `--skip-specs`.
