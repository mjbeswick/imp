# Autocomplete skills and paths after @

## Why

A user who wants to point the model at a skill or a file has to type its name or path from memory. Typing `@`
in the composer should open the same kind of menu that `/` opens for commands, listing skills and files, so a
reference is one keypress away.

## What Changes

- Typing `@` in the composer opens a menu above the composer, listing the skills and the files and folders under
  the session root. It uses the command menu's layout.
- The menu filters as the user types after `@`. Skills are listed first, then paths.
- Tab or Enter on a skill inserts `@<skill-name>`. Tab or Enter on a file inserts `@<path>`, relative to the
  session root.
- Right or Tab on a folder opens it in the menu, as the `/image` browser does. Left goes up.
- The message is sent as typed. The composer holds `@name` or `@path` text, and the model reads the skill or the
  file with its own tools.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for `@` autocomplete.

## Out of Scope

- Attaching a skill's body or a file's content to the message. The user chose reference-only.
- Images. `/image` already attaches them, and `@` lists only text files and folders in this change.
- Other prefixes and the slash menu. They keep their behaviour.

## Impact

- Code: the composer key handling in `src/tui.rs` (`@` opens the menu, filter, insert), the skill list from
  `store::load_skills`, and the directory listing that `/image` already uses.
- Tests: the composer and menu tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/tui/spec.md` through a delta in this change.
