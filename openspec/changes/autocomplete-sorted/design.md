# Design

`Picker::matches` already sorts a filtered list so prefix matches come first, with a stable sort. For the command menu
only, the sort key is the prefix flag followed by the lowercase label, so each group sorts alphabetically. The `@` menu,
the session picker, and the other pickers keep their key, so their order does not change.
