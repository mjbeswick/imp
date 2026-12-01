# Tasks

## 1. Unknown resume id

- [x] 1.1 Add a test in `src/main.rs` that `-r zzzz "hi"` with no session named `zzzz` returns an error naming `zzzz` and starts no session. Confirm it fails on the current code.
- [ ] 1.2 The no-prompt, no-terminal case shares the decision in 1.1 (the check runs before the terminal hint). `main()` is not unit-testable, so this case is verified end to end in 1.5 and is not ticked by a unit test.
- [x] 1.3 Resolve the `-r` id before the prompt is read; return exit 1 with `imp: no session <id>` for an unknown id. Tests 1.1 and 1.2 pass.
- [x] 1.4 Keep the existing `resume_takes_an_id_only_when_one_follows` test and the `-r` with no id case passing.
- [ ] 1.5 Run `imp -r zzzz "hi"` in a pty and capture the exit status and message to `.claude/skills/run-imp/out/resume-unknown/`.
