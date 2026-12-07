# Design

## Context

- `session_picker` (`src/tui.rs` around line 4670) builds the picker from `session_items`, titled `sessions · N of M`
  when the list is cut to a window (around line 4202).
- `SESSION_ACTIONS` (`src/tui.rs` around line 2266) lists `a` current directory, `n` new, `x` delete, and `r` rename.
  The footer draws them through the shared row-action footer, as `picker` requires.
- `openspec/specs/picker/spec.md` already says the session footer lists `new ctrl+n` and `delete ctrl+d`. That text is
  stale: the code uses `x` for delete. This change corrects it.
- The day headings are the `The session picker groups sessions by day` requirement, which already matches the
  reference, so they stay.

## Decisions

1. **Footer.** Three actions: `current directory ctrl+a` at the left, `delete ctrl+x` and `rename ctrl+r` at the right.
   Judgement call: `new` leaves the footer to match the reference. Ctrl+N still starts a session, and the key is
   unchanged. Cost if wrong: a user who looks for the new-session action in the footer will not find it there.
2. **Delete key.** Ctrl+X, not Ctrl+D. Ctrl+D exits imp, per `ctrl-d-exit`, and the reference's `ctrl+d` would clash
   with it. Judgement call: follow the existing decision over the reference image on this one key. Cost if wrong: the
   footer shows a different key from the reference.
3. **Title row.** `search sessions` is the filter prompt with a cursor. `esc` sits at the right. The count is not
   shown in the title row. The count can move to the footer later if it is missed. Judgement call: the reference hides
   it. Cost if wrong: no visible count of listed sessions.
4. **Change label.** A row shows its session's change name, muted, right-aligned. It is dropped first when the row is
   narrow, before the session title is cut. Judgement call: the label comes from the stored change name. Cost if
   wrong: the label is absent until the store records it.
5. **Colours.** Title, headings, and the change label use the muted slot. Rows use the text slot. The highlight uses
   the select background with a thin accent bar. Footer actions use the text slot, with keys in the muted slot. The
   contrast test in `theme-contrast` covers these.

## Risks

- Risk: the session store may not record a change name. The apply adds it as an optional field, and older sessions
  show no label.
- Risk: removing `new` from the footer hides a visible action. Mitigation: the command palette still lists it.
- Risk: the stale footer scenario is read as current behaviour. The MODIFIED block replaces it.

## Expected bytes

A few lines of layout and one optional store field. The size change is measured with `./scripts/size.sh` after
implementation. No fixed figure is claimed.

## Live status labels (deferred, not built)

This section is kept as a record. The requirement is out of the spec, and `picker-only` replaces the modal.

Read live state by session ID from the runtime when rendering the picker.
Use a permission request before an input request, and an input request before
turn activity, when more than one state applies. Derive the label on each
render so it follows state transitions. Keep the saved waiting and unread
markers independent of the live label.

Place the status at the right edge, with the muted change name immediately
to its left when space permits. Apply the width priority in the picker spec
within the existing single-line layout. Expected incremental release growth
is about 1 KiB, with no new dependencies or saved fields.
