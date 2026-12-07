
## Real-terminal check

Run on 2026-12-08 in tmux at 100×30 with the installed release build, from a scratch folder. The modal style is now a picker above the prompt, after `picker-only`.

- Picker: `/cd` with no argument lists `./`, `../` and `openspec/` above the prompt, which reads `cd <dir>:`.
- Argument autocomplete: `/effort ` lists `default`, `low`, `medium` and `high`, with `default` marked current.
- Immediate: `/new` starts a session at once and shows `new conversation`; the status line shows `2/2`.
