# Design

## Context

- `-r` parsing: `resume_id` (src/main.rs around line 1142) takes the next word as
  the id unless a flag follows. The main match at src/main.rs around line 102 sets
  `resume` from it.
- `silent_exit_hint` (src/main.rs around line 291) prints "no terminal to chat in"
  when there is no prompt, no terminal, and no entries. It runs for a bad id too,
  which is why the message is wrong.
- Session lookup errors already exist: `no session {id}` in src/store.rs around
  lines 1023 and 1034. The `-r` path does not reach them before it starts a
  session when a prompt follows. Confirm the exact call when coding.

## Decision

- Resolve a `-r <id>` once, before the prompt is read or any request is built.
  An unknown id returns exit 1 with `imp: no session <id>`. This matches the
  existing store message.
- Check `silent_exit_hint` only after the id has resolved, so a bad id never
  reaches the terminal message.

## Expected size

About +100 bytes in the release binary. The measured figure goes in the archive
commit message (`./scripts/size.sh --record`).

## Risks

- A session id that is also a common word, such as `fix`, is already treated as an
  id by the spec; this change does not alter that rule, only the failure path.
