# The @ menu reaches the parent of the session root

## Why

The `@` menu lists files and folders only under the session root. A user who keeps the session in a subfolder
cannot see the folder above it without changing the root, so `@` can't show the context around the project.

## What Changes

- The `@` menu lists the parent of the session root, one level above it, when the user types `@/..` or
  highlights the `../` row at the root.
- The parent's files and folders are listed like the others, with hidden files omitted and hidden directories listed.
- Choosing a file or folder outside the session root does not insert it. The menu says the path is outside the
  session root and names the root.
- Nothing goes above the parent of the session root. Typing `@/../..` lists nothing new.
- The agent's file access is unchanged: normal and strict modes keep the path jail on the session root.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the `@` menu reaching one level above the session root, with insertion limited to
  the root.

## Out of Scope

- Changing the agent's file tools, the path jail, or yolo's behaviour.
- Browsing above the parent, or a bookmark for other roots.
- Changing how skills are listed.

## Impact

- Code: the `@` menu's listing and its insert path in `src/tui.rs`, which currently lists under the session root.
- Tests: the `@` menu tests in `src/tui/tests.rs`.
- Specs: `openspec/changes/at-mentions` is unarchived, and this change's requirement sits beside its requirement
  "Typing @ opens a menu of skills and paths". Archive order: `at-mentions` first, then `at-parent`.
