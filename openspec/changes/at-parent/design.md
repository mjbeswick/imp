# Design

## Context

- The `@` menu lists files and folders under the session root (`openspec/changes/at-mentions`, requirement "Typing @
  opens a menu of skills and paths").
- The `/cd` browser already offers a `../` row when a parent exists (`src/tui.rs`, around line 2441), and
  `check_target` (around line 2225) refuses any path that resolves outside the root.
- `browse_items` (around line 2581) canonicalises paths and keeps them under the root.

## Decisions

1. **One level up, listing only.** The menu may list the parent of the session root, and nothing above it. Judgement
   call: one level, not any level, so the menu does not become a general file browser. Cost if wrong: a user who
   wants to browse further needs `/cd`.
2. **Insertion stays inside the root.** Choosing a parent entry shows a line naming the root and inserts nothing.
   Judgement call: the agent's file tools are jailed to the root in normal and strict modes, so inserting a path
   outside it would give a reference the agent cannot read. Cost if wrong: a user who wants to refer to a parent file
   must `/cd` first.
3. **Trigger.** `@/..` after the `@` lists the parent, and the `../` row at the root does the same. Judgement call:
   both triggers, because the user typed `@/..` and the browser already uses `../`. Cost if wrong: one extra row.
4. **Yolo unchanged.** The jail is off in yolo, but the menu still refuses insertion outside the root, so the menu
   and the agent's reach stay consistent. Judgement call: the same rule in every mode. Cost if wrong: a yolo user
   cannot insert a parent file from the menu.

## Risks

- Risk: canonicalising a parent path can follow a symlink out of the root. The check uses the canonical path, as
  `check_target` already does.
- Risk: a parent folder can be very large. The list is capped by the menu's existing window and filter.

## Expected bytes

A few lines in the menu's listing and insert path. The size change is measured with `./scripts/size.sh` after
implementation. No fixed figure is claimed.

## Task 1.3 (2026-12-06)

`at_slash_dot_dot_slash_dot_dot_lists_nothing_above_the_parent` passes now, and passes on `300d2c55-` too: before this change the menu never left the root. It guards the one-level limit. The scenario now says no entries of `/home/m` or above, matching "one level above".
