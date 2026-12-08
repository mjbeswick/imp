# Tasks

## 1. Pickers

- [x] 1.1 Draw every picker row with the 2-column gutter, `>` on the highlighted row, and one label column fitted to the longest non-heading label, at most two fifths of the width. Drop the `■`. Test the settings values, the slash list, the theme picker, a cut label, and a whole command name.
- [x] 1.2 Remove the half-cell top edge above pickers and the provider form. Test that the first picker row sits directly above the prompt.
- [x] 1.3 Keep a switched-off skill's description in the `/skill` list. Test it.

## 2. Prompt row

- [x] 2.1 Remove the rule above the input. Test that the transcript takes the row at every height.
- [x] 2.2 Draw a picker's filter as `{agent prompt}{title}: {filter}`. Test the settings and theme pickers.
- [x] 2.3 Move the open picker's keys to the right end of the first prompt row, and drop them when there is no room. Test the sessions keys, the no-room case, and that the status row keeps its figures.

## 3. Status row

- [ ] 3.1 Parse `status` in the config: the seven fields, `off`, and unknown names. Test each.
- [ ] 3.2 Draw only the configured fields in their order, and hide the row for `off`. Test the default, chosen fields, and `off`.
- [ ] 3.3 While the row is hidden, draw its notices at the right end of the prompt row, after a picker's keys in priority. Test the shell draft and the picker case.
- [ ] 3.4 Name `status` in the settings note. Test it.

## 4. Checks

- [ ] 4.1 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`. Record the size in design.md.
- [ ] 4.2 Reinstall the release build.
- [ ] 4.3 In a real terminal, check the slash list, `/settings`, `/theme`, `/sessions`, `/skill `, and `status = off`. Record the result in design.md.
