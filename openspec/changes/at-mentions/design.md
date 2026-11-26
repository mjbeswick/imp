# Design

## Context

Citations are to `main` at `0511dc47`.

- The slash menu is `command_menu` (`src/tui.rs`). It opens from `sync_menu` when the input begins with `/`, and
  its rows come from `Picker` with `PickKind::Command`.
- Skills come from `store::load_skills(cfg, root)` (`src/store.rs` around line 1080). Skill names are the
  `Skill.name` values, and their folders come from `skill_dirs`.
- Files and folders under the root are listed by the `/image` browser, which navigates folders with Tab and Right,
  and Left to go up. The same listing code serves `@`.
- The composer has no `@` handling today (a search for `'@'` in `src/tui.rs` finds none).

## Decisions

1. **Trigger.** `@` opens the menu when it is typed at the start of the input or after a space, so an email
   address or a `@` inside a word does not open it. Judgement call: the word-boundary rule. Cost if wrong: an `@`
   typed inside a word never opens the menu.
2. **Items.** The menu lists skills first, then files and folders. Folders show with a trailing `/`. Hidden
   entries are skipped, as the `/image` browser skips them. Images are not listed.
3. **Insert.** The selection replaces the `@` and its filter text with `@name` or `@path`, followed by a space.
   Judgement call: a trailing space, so the user can type on. Cost if wrong: one character.
4. **Send.** The message text is sent as typed. No content is attached.
5. **Menu layout.** The menu uses the command menu's layout and key handling, with its own rows. Up, Down, PgUp,
   PgDn, and Esc behave as in the command menu.

## Risks

- Risk: a large root makes the file list slow. The listing is capped at a fixed count, and the filter narrows it.
- Risk: a skill and a file can share a name. Skills are listed first, and the inserted text is the same, so the
  model sees the reference either way. Accepted.

## Expected bytes

The change adds a second menu kind and an insert path. The size change is measured with `./scripts/size.sh` after
implementation. No fixed figure is claimed.
