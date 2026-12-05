## Decisions

- A pure `split_osc_reply(bytes) -> (reply, rest)` finds `ESC ] 11 ;` up to BEL or `ESC \`. Without it, everything is
  `rest`. Bytes before and after the answer are kept in order.
- `run` sends `rest` into the key channel before the key-reader thread starts, so they come first.

## Size

Expected under 300 bytes.
