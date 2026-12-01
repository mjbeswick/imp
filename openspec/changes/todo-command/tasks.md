# Tasks

## 1. Storage

- [x] 1.1 Add a test that a session file with no todo key reads as an empty list with next number 1. Confirm it fails.
- [x] 1.2 Add `todos` and `next_todo` to `Meta` with serde defaults; read and write them. Test 1.1 passes.
- [x] 1.3 Add a test that a list round-trips through the session file and that `/fork` copies it with its numbers.
- [x] 1.4 Add the copy on fork. No code was needed: `fork` and `fork_before` both copy the whole metadata, so the list comes with it. Test 1.3 covers it.

## 2. Parsing and limits

- [x] 2.1 Add tests for the split at the first newline, an empty title, a 121-character title, and a 4001-character description. Confirm they fail.
- [x] 2.2 Implement the split and the limits. Tests 2.1 pass.

## 3. Commands

- [x] 3.1 Add tests for `/todo add`, `done`, `rm`, `clear`, and an unknown number, including that numbers are never reused after `rm` and `clear`. Confirm they fail.
- [x] 3.2 Implement the subcommands in `run_command` and save the meta on each change. Tests 3.1 pass.
- [x] 3.3 Check that `/todo done 2` leaves the other numbers unchanged.

## 4. Picker and detail

- [x] 4.1 Add a test that the picker row shows number and title only, cut with `…` at 48 columns, and that opening an item shows the description. Confirm it fails.
- [x] 4.2 Add `PickKind::Todo`, the picker rows, and the Enter action that writes the detail to the transcript (see design). Test 4.1 passes.

## 5. Docs and verification

- [x] 5.1 Add `/todo` to the README commands section and to `/help`.
- [ ] 5.2 Capture `/todo`, the picker, and an opened item in a pty to `.claude/skills/run-imp/out/todo/`.
- [ ] 5.3 Run `openspec validate --all --strict`, `cargo test`, and `./scripts/size.sh`; record the size at archive.

## 6. A session that has only to-dos

- [ ] 6.1 Add a test that a session with to-dos and no transcript is found by `Log::open` and by `Log::list`, and that a blank session with no to-dos is still not. Confirm it fails.
- [ ] 6.2 Let `Log::open` and `Log::list` accept a session whose metadata holds to-dos, with an empty history. Test 6.1 passes.
- [ ] 6.3 Check in a pty: a session with two items and no messages is listed by `imp -l`, and `imp -r <id>` shows the list. Capture to `.claude/skills/run-imp/out/todo/`.
