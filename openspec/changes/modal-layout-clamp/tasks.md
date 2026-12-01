# Tasks

## 1. Modal fit

- [ ] 1.1 Help wrap: the `/btw` row in the pty capture (`02-help.txt`) is cut with `…` and its rest continues on the next row. The unit harness wraps the same row without a cut, so no test reproduces it yet. Reproduce it in a pty first (task 1.6), then write the failing test. Left open.
- [x] 1.2 Mode picker: a test that the picker border is not on the status row. It passes on the current code, so it is a regression guard, not a red test. The pty overlap needs the mode-change hint on the status row, which the harness does not draw; reproduce it in a pty before any fix (task 1.6).
- [x] 1.3 Keys at 48 columns: `the keys modal keeps descriptions` test fails before the fix (checked by reverting the fix) and passes after it.
- [ ] 1.4 Keys sizing: the key column takes at most two fifths of the box and the label is cut before the description. Width 100 is unchanged.
- [ ] 1.5 Keep the keys modal's wrapped Enter row readable at 48 columns. The description wraps onto two rows, which is the existing wrap behaviour; decide whether that is acceptable. Left open for the owner.
- [ ] 1.6 Capture the help and mode modals at 100 columns in a pty to `.claude/skills/run-imp/out/modal-fit/`, to settle tasks 1.1 and 1.2. The keys captures at 48 and 100 are saved as `01-keys-48.txt` and `02-keys-100.txt`.
