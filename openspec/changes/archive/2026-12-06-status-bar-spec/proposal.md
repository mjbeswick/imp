## Why

The main spec's status-line requirement describes `3.4K tok`, no share of the context window, and no permission mode
while it is `normal`. imp shows none of that: it shows `3.4K (2%)`, always shows the mode and the reasoning effort,
and ends with `ctrl+p commands`. composer-style and context-percent each tried to update this requirement and were
closed as superseded (2026-12-06), so the spec is left describing an older status bar.

## What Changes

- Spec only: the requirement "The status line reports tokens and cost" is rewritten to match the status bar as built.
  No code changes.

## Impact

- `openspec/specs/tui/spec.md` on archive. No source, no size change.
