# Per-theme warning colour

## Why

The reasoning-effort label and other caution text use `Slot::Warning`, which is one shared amber, `#e0af68`, for every
theme. That amber is bright, so it fails the 4.5:1 contrast check on a white window (2.00:1) and on the highlighted row
of every light theme (1.30:1 to 1.76:1). It passes on the dark themes, where it is the designed colour.

## What Changes

- Each theme gets its own warning amber, stored in the theme table next to its other colours.
- Light themes get a darker amber in the same hue. It reaches 4.5:1 on the window background and on the Select highlight.
- Dark themes keep their current amber, because it already reaches 4.5:1 on their window and their Select highlight.
- Every use of `Slot::Warning` reads the active theme's value. The shared constant is removed.
- No other colour token changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement that every theme has its own warning colour, readable on its window and its highlight.

## Out of Scope

- Changing any colour other than the warning slot.
- Changing which text uses the warning colour.
- The 256-colour fallback for the two light themes whose quantised warning colour is not amber. Design records the
  measured values and the limit.

## Impact

- Code: the `Theme` struct and the theme table in `src/theme.rs`, and the `Slot::Warning` lookup in the same file.
- Tests: a warning contrast test and a warning hue test in `src/theme.rs`.
