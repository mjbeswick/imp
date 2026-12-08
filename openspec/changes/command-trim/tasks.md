# Tasks

## 1. Commands

- [x] 1.1 Remove `/cwd`. Bare `/cd` in line mode prints the root, then the usage. Test both, and that `/cwd` is unknown.
- [x] 1.2 Add `off` to `/effort` and set thinking from it. Remove `/think`; Ctrl+T calls a method. Test `/effort off`, `/effort low`, Ctrl+T, and that `/think` is unknown.
- [x] 1.3 Merge `/editor` into `/edit` with the editor order in the design. Move the path completion to `/edit `. Test the order, the completion, and that `/editor` is unknown.
- [x] 1.4 Give the `/skill ` picker the `on/off` row action on Ctrl+T. Remove `/skills`. Test the switch, the saved line, the open picker, and that `/skills` is unknown.
- [x] 1.5 Remove `/next`. Test that Ctrl+O still works and `/next` is unknown.
- [x] 1.6 Remove `/keys`; `?` opens the keys card. Move `/keys reset` to `/bind reset`. End `/help` with a line pointing to `?`. Test each.
- [ ] 1.7 Remove `/unbind`; `/bind <chord> off` removes a binding. Test the removal and the saved config.
- [ ] 1.8 Remove `/change` and its picker. Test that `/change` is unknown and an `openspec` command still sets the name.
- [ ] 1.9 Make `/new <prompt>` run in the background and remove `/spawn`. Test both forms, the line-mode form, and that `/spawn` is unknown.
- [ ] 1.10 Add `/export [path]` to both front-ends. Test the default path, the sections, the tool lines, and the refusal of an existing file.
- [ ] 1.11 Change the `/btw` description to `ask a side question without tools; the answer is not kept`.

## 2. Checks

- [ ] 2.1 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`. Record the size in design.md.
- [ ] 2.2 Reinstall the release build.
- [ ] 2.3 In a real terminal, check `/effort off`, `/edit `, the `/skill ` switch, `/new <prompt>`, `/export`, and `?`. Record the result in design.md.
