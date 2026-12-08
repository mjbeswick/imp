## Why

`scripts/archive.sh` compares each MODIFIED requirement with the main spec at the commit that first added the change
folder. When another change archives first and edits the same requirement, the author updates the block to the
current text. The script still compares against the old commit and refuses. `picker-style` is blocked this way.

## What Changes

- `scripts/archive.sh` takes `--base <rev>`. It compares against the main spec at `<rev>` instead of the first commit.
- Use `--base` only after the MODIFIED blocks were updated to the main spec at `<rev>`.
- AGENTS.md names the option in the archive step.

## Impact

- Tooling and docs only. No behaviour of imp changes, and the binary size does not change.
