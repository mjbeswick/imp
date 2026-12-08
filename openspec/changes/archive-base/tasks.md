## 1. Archive base

- [ ] 1.1 Add `--base <rev>` to `scripts/archive.sh`. Test: `--check --base @-` on `picker-style` reports no stale requirements, and without `--base` it still reports three.
- [ ] 1.2 Name `--base` in AGENTS.md, in the archive step.
- [ ] 1.3 Archive this change with `./scripts/archive.sh archive-base -y`.
