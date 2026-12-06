# Design

Reuse the shared half-block renderer and panel fill. The autocomplete query
uses the panel fill. In a short menu the first result can sit directly under
the border, so select its background colour from the same palette slot as the
row. Draw the upper half on the terminal background in both cases.

Expected release binary growth is under 1 KiB. Reuse the existing colour
conversion and row rendering paths without adding dependencies.
