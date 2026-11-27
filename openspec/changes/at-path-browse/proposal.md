# A typed folder path browses that folder in the @ menu

## Why

The `@` menu climbs with `..`, but a typed folder path does not browse it. Typing `@./` or `@src/` filters the
session root listing by that text, so the folder's own files never appear. Autocomplete for `@./` therefore shows
only the `../` row, and a user cannot reach a file in a subfolder without typing its full name.

## What Changes

- A typed path that names a folder under the session root browses that folder, as `..` already does. `./` names
  the session root and `src/` names the folder `src` under it.
- The text after the last `/` filters the folder's entries. `@./sr` lists the root entries that match `sr`.
- The `../` climb keeps its current behaviour and reach.
- A path that leaves the session root names nothing, as now.
- Choosing an entry inserts its reference relative to the session root, for example `./src/main.rs`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for browsing a typed folder path in the `@` menu.

## Out of Scope

- Browsing above the parent of the session root.
- Changing skills, hidden-file rules, or the path jail.

## Impact

- Code: `mention_climb`, `mention_dir`, and `go_to` in `src/tui.rs` (around lines 3094 to 3125 and 2918 to 2926),
  and the `@` menu update around line 5080.
- Tests: the `@` menu tests in `src/tui/tests.rs`.
