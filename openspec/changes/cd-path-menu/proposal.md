# /cd completes paths in the autocomplete instead of opening a browser

## Why

`/cd` with no argument opens a directory browser modal. The user wants `/cd` to work like the other commands: the
autocomplete lists folders as the path is typed, and no modal opens.

## What Changes

- `/cd` is a free-text command. Choosing it in the autocomplete leaves `/cd ` in the composer.
- While the composer holds `/cd` and a partial path, the autocomplete lists the folders that match it, folders only.
- Tab on a folder row completes the path to that folder with a trailing `/`, and lists its folders.
- Enter on a folder row changes the session root to that folder and closes the menu.
- Bare `/cd` reports the session root, as `/cwd` does, and opens nothing.
- The directory browser for `/cd` is removed. The `/image` browser stays.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the `/cd` browser requirements are removed and replaced by the `/cd` path menu; the browsing title requirement
  covers `/image` only.

## Impact

- Code: `src/tui.rs` (`PickKind`, the value picker arms for `cd`, `run_command` for `cd`, a `sync_cd` menu, key handling,
  and drawing with the command menu), and `src/tui/tests.rs`.
- Order: based on `autocomplete-plain`, whose menu drawing this reuses.
