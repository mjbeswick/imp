# Tasks

## 1. One rename confirmation

- [x] 1.1 Add a test that `/rename walk two` produces exactly one `renamed to "walk two"` line in the transcript. Confirm it fails (two lines) on the current code.
- [x] 1.2 Add a test that a failed save produces an error line and no `renamed to` line.
- [x] 1.3 Remove the local `renamed to` pushes at the three sites; set `self.title` on the worker's success event. Tests 1.1 and 1.2 pass.
- [x] 1.4 Check the picker rename and the `--rename` scripted form still confirm once.
- [x] 1.5 Capture `/rename walk two` in a pty to `.claude/skills/run-imp/out/rename-once/`.
