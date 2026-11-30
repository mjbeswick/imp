# Tasks

## 1. Selected draft after an unknown command

- [ ] 1.1 Add a test that after `/bogus` and Enter the composer holds `/bogus` with its whole text selected. Confirm it fails on the current code.
- [ ] 1.2 Add a test that typing `m` after that replaces the selection, giving `m`, and that Backspace on the selection leaves the composer empty and sends nothing.
- [ ] 1.3 Set the selection after the unknown-command reply on the Enter path in `src/tui.rs`. Tests 1.1 and 1.2 pass.
- [ ] 1.4 Check the value-command and palette paths still open their pickers, with the existing tests passing.
- [ ] 1.5 Run the four-step sequence (`/bogus`, `/model`, `/provider`, `/cd`) in a pty and capture each screen to `.claude/skills/run-imp/out/unknown-draft/`.
