# The autocomplete gets a half-cell top edge

## Why

The autocomplete has no edges, so it reads as loose rows above the prompt. The prompt box uses a half-cell edge at its
top and bottom. The user wants the autocomplete to share the top edge, so the two read as one family.

## What Changes

- A half-cell top edge, the same style as the prompt box's top edge, is drawn above the autocomplete.
- The autocomplete keeps no left or right line, as `menu-no-left` requires.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the autocomplete's top edge.

## Impact

- Code: the autocomplete drawing in `src/tui.rs`, using the shared top edge in `src/tui/boxes.rs`, and its tests.
- Order: applies after `menu-no-left` and `prompt-menu-gap`.

## Border refinement

Fill the query row with the panel colour so it joins the lower half of the edge.
When the query is hidden, match the edge to the first visible result's background.
