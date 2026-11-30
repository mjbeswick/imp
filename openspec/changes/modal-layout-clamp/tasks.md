# Tasks

## 1. Modal fit

- [ ] 1.1 Add a test that a 100-column `/help` render has no row wider than 100 and that the `/btw` description does not continue on the next row. Confirm it fails on the current code.
- [ ] 1.2 Add a test that the mode picker's bottom border is not on the status row at 100 columns. Confirm it fails.
- [ ] 1.3 Add a test that the keys modal at 48 columns shows a description on every row. Confirm it fails.
- [ ] 1.4 Cut long help rows with `…` and reserve the status row in picker height. Tests 1.1 and 1.2 pass.
- [ ] 1.5 Give the key column a maximum width at narrow widths. Test 1.3 passes, and the theme and model pickers still render.
- [ ] 1.6 Capture the help, mode, and keys modals at 100 and 48 columns to `.claude/skills/run-imp/out/modal-fit/`.
