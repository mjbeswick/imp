# Tasks

## 1. One command table

- [x] 1.1 Give each `COMMANDS` entry a surface (`Both`, `Chat` or `Line`) in `src/help.rs`; build `/help` and the `/` picker from it; test that the chat `/help` lists every entry
- [x] 1.2 Make `help::unknown` take the surface and suggest only names that work on it; test `unknown("copy")` in line mode does not suggest `/copy`
- [ ] 1.3 Test that every entry has a handler on each surface it lists

## 2. Line mode

- [x] 2.1 Line mode handles `/retry`, `/copy`, `/diff`, `/edit` and `/open`; test each replies
- [x] 2.2 Line mode replies that `/goal`, `/keys`, `/settings` and `/skills` work in the chat, from the table rather than a list; test `/goal` and `/settings`

## 3. Goal edit

- [x] 3.1 Match `goal edit` as a whole first word; test that `/goal editor settings are slow` starts a goal with that text

## 4. Mode names

- [ ] 4.1 Take the `/mode` names from the parser for help and the error; test that both name `auto`

## 5. Prompts to /new and /background

- [ ] 5.1 `/new <prompt>` starts a session and sends the prompt as its first message, in the chat and in line mode; test
- [ ] 5.2 `/background <prompt>` starts a live session without switching to it; test that the current session stays current
- [ ] 5.3 Refuse `/background` with no prompt, a prompt that begins with `/`, and both commands at the four-session limit; test each refusal
- [ ] 5.4 `/background` in line mode replies that it works in the chat; test

## 6. Release

- [ ] 6.1 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh` by hand; record the results in the design
- [ ] 6.2 Archive with `./scripts/archive.sh slash-consistency` and `./scripts/size.sh --record`; put the measured bytes in the archive commit message
