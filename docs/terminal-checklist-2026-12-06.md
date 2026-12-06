# imp terminal checks (31 tasks, 29 changes)

**Pre-checked in a pty (2026-12-06):** every line marked ✓pty behaved as written in a 100x30 pseudo-terminal
with the installed build. What a pty cannot show is your terminal's own key handling, real colours and fonts, mouse
clicks, and the reference image; give those lines most attention.

Run `imp` in this repo, in your usual terminal, at a normal size (about 100x30). For each line, note **ok** or
what you saw. Send me the list back and I'll record it in each change's design.md and tick the task.
The change and task are in brackets.

## 0. Before starting (1 min)

- In a plain shell run `cat -v`, press Ctrl+Up, then Ctrl+Down, then Ctrl+C.
  Expect `^[[1;5A` and `^[[1;5B`. If nothing prints, macOS (Mission Control) is taking the keys. [prompt-navigator 3.4]

## 1. Prompt, keys and navigation (3 min)

1. ✓pty Idle, empty composer. Look at the prompt: a coloured rule above the input and `build>` on the input row, no box. [prompt-simple 3.4]
2. ✓pty Press Tab: the label changes to the next agent in its own colour (label and rule). Tab again: back to `build`. [tab-agent-key 3.4, agent-accents 3.4]
3. ✓pty Press Shift+Tab four times: the mode steps normal → auto → yolo → strict → normal, one line each. In yolo the label and rule turn the error colour. Ctrl+B does the same as Shift+Tab. [tab-agent-key 3.4]
4. ✓pty Type `!ls`: the label reads `shell>` in the success colour. Clear it. [agent-accents 3.4]
5. Send three short messages and wait for each reply.
6. ✓pty Ctrl+Up: status shows `prompt 3/3`. Again: `2/3`. Ctrl+Down: `3/3`. Ctrl+Down again: navigation ends. [prompt-navigator 3.4]
7. ✓pty Ctrl+Up, then Enter: the message actions open (Jump, Revert, Copy, Fork). Esc. [prompt-navigator 3.4]
8. Click a sent message: the same actions open. Try Jump and Copy (Copy then paste somewhere). Fork: a new session up to there. Leave Revert unless you have a file edit to undo. [message-actions 3.4]
9. ✓pty Idle, empty composer, Ctrl+C: the line `Ctrl+D to quit`, and imp stays open. [quit-keys 3.4]

## 2. Menus and @ (4 min)

1. ✓pty Type `/`: a menu above the prompt with a `>` query row and a count `n/m` at its right, a half-cell top edge, no side lines, no scroll track. [menu-fzf, menu-no-left, menu-top-edge 3.4]
2. ✓pty Type `co`: the matching letters are in the accent colour, `/compact` is listed. [menu-fzf 3.4]
3. ✓pty Clear to `/`, press Down past the eighth row: the menu keeps the selection in view, rows stay one line, long descriptions end in `…`. [menu-window, menu-rows 3.4]
4. ✓pty Esc. Type `@`: the menu lists skills, then files and folders; a skill name is whole and only its description is cut. [at-mentions 3.4]
5. ✓pty Type `@.`: entries of this folder. [at-mentions 4.4]
6. ✓pty Type `@./`, then `@src/`: each browses that folder. [at-path-browse 3.4]
7. ✓pty `cd src` in a shell, start imp there, type `@/..`: the parent folder is listed, and nothing above it. [at-parent 3.4]
8. ✓pty Try one command of each style: `/sessions` (a modal), `/effort ` (an autocomplete of values), `/think` (runs at once with a line). `/help` opens a scrollable modal. [slash-command-ui 3.4]

## 3. Modals and pickers (3 min)

1. `/model` (or `/agent`): the picker is a bordered frame, title on the top border, `>` filter row, a rule, then rows; the selected row has a highlight and no `▶`. (Ctrl+P opens the `/` menu, not a frame.) [modal-frame 3.4]
2. ✓pty `/model`: the current model has `■` and `current`. Ctrl+Up/Ctrl+Down move the selection. Ctrl+D exits imp at once (restart after). [prompt-navigator 3.4, ctrl-d-exit 3.4]
3. ✓pty `/sessions`: the title row reads `search sessions` with `esc` at its right; the footer lists `current directory ctrl+a` left, `delete ctrl+x` and `rename ctrl+r` right. Ctrl+R renames the highlighted row and the picker comes back. Compare with the reference image. [sessions-modal 3.4, ctrl-d-exit 3.4]
4. ✓pty `/change prompt-navigator` (or any name), then `/sessions`: that session's row shows the change name. [session-change-name 3.4]
5. ✓pty `/provider` with two providers switched on: each row shows its state (`active`, `off`, `no key`), no `current` marker, every row one line. Press Ctrl+E on one: the provider form opens in the same frame; Tab between fields, Esc cancels. [provider-no-current, picker-one-line, provider-form-modal 3.4]

## 4. Turns, toasts, background (4 min)

1. ✓pty Send a message that takes a while. During the turn: Ctrl+D shows `Ctrl+D again to quit` and the turn keeps running; Ctrl+D again within two seconds exits. Restart. [quit-keys 3.4]
2. During a turn, `/btw what is 2+2?`: the answer shows in a modal, the turn carries on, the answer is not in the transcript. [btw-command 3.4]
3. Ask the agent to run `sleep 30` in the background and start a subagent if you have one; open `/background`: both listed, Enter opens one, the list updates as they finish. [background-view 3.4]
4. ✓pty Raise two toasts quickly with `/effort high` then `/effort low`: one frame at the top right with `info` on its border in its colour, the second waits, each leaves after five seconds, a click dismisses it. (Command errors such as `/cd /nonexistent` go to the transcript, not a toast.) [toast-frame, toast-overlay 3.4]
5. On a session with some history: `/compact keep the open questions`. The summary reflects the focus and the composer clears. [compact-focus 5.1]

## 5. Themes (3 min)

1. `/theme`, move through every theme, dark and light: menus and message boxes take a panel shade of each theme; all text is readable on the window and on the highlight. [theme-background, theme-contrast 3.4]
2. In `default-light` and one dark theme, raise a warning (for example `/bind` then press a non-Ctrl key): the warning colour is the theme's own and readable. [theme-warning 3.4]

## 6. Separate: MCP (needs servers)

- Configure a real stdio MCP server and a real remote (HTTPS) one, start imp, call a tool from each. [mcp-support 3.4]
  Skip if you have none set up; I'll leave the task open.
