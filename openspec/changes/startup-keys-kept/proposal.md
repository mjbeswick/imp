## Why

On a first run, imp asks the terminal for its background with OSC 11 and reads stdin for up to 100 ms for the answer.
A key typed in that window is read as part of the answer and dropped. `tests/tty.rs` shows it: it sends Ctrl+D as soon
as the keyboard protocol is pushed, imp never sees it, and two tty tests fail. A user who types or pastes straight away
loses the first keys.

## What Changes

- The OSC 11 answer is cut out of what was read, and every other byte goes to the key reader as if typed after start.

## Impact

- `src/tui.rs`: `query_light` and the start of `run`. No new dependency.
