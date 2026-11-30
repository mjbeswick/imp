# Fail on an unknown `-r` id

## Why

`imp -r zzzz "hi"` starts a new session, answers the prompt, and exits 0. The
spec's "A word is an id" scenario says a word after `-r` that names no session
must make imp exit with an error and send nothing. Without a prompt, the same
bad id prints `imp: no terminal to chat in` and exits 0, which names the wrong
cause. A user who types a session id wrong gets a fresh conversation and no
sign of it.

## What Changes

- With a prompt, an unknown `-r <id>` exits 1 before any request is sent and
  names the id.
- Without a prompt and without a terminal, an unknown `-r <id>` exits 1 and
  names the id, instead of the "no terminal" message.
- The "no terminal" message stays for a run with no id and no prompt.

## Out of Scope

- The `/sessions` picker and `/sessions <id>` in the chat, which already report
  an unknown id.
- Matching ids by prefix; the rule stays exact.

## Impact

- `src/main.rs` (argument handling and `silent_exit_hint`), with tests beside the
  existing `resume_takes_an_id_only_when_one_follows`.
- Session spec: one requirement modified with a scenario for the no-prompt case.
