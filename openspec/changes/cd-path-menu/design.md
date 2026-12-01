# Design

## Trigger

`sync_cd` runs where `sync_mention` runs. It opens a `CdPath` picker while the composer starts with `/cd ` and the
caret is in that text. The text after `/cd ` is the path being typed.

- Split the path at its last `/`: the part before is the folder, the part after filters it. `~` is the home folder,
  an absolute path is itself, and anything else is relative to the session root. `..` climbs.
- The folder must be a directory. If it is not, no menu opens and Enter runs the typed text as before.

## Rows

Items are the folders in the resolved folder, listed as `name/`, with the value the absolute path. The filter is the
name part. No `./`, `../`, or file rows.

## Keys

- Typing edits the composer and re-syncs the menu.
- Tab on a row sets the composer to `/cd <absolute path>/` and re-syncs, so the folder's children appear.
- Enter on a row closes the menu and runs `cd <absolute path>`. The root changes only if that succeeds.
- Esc closes the menu and leaves the composer.

## Command menu

`cd` is removed from the value-picker table, so choosing `/cd` in the command menu leaves `/cd ` in the composer, as
other free-text commands do. Bare `/cd` in `run_command` reports the root like `/cwd`.

## Browser

The `PickKind::Dir` browser has no remaining caller once `/cd` stops using it. Remove the variant and its reload and
parent arms if no caller remains.

## Rejected

- Reusing the `@` menu: its skills, root bound, and `@` insertion do not fit a `/cd` argument.
