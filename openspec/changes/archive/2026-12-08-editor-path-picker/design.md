# Design

## Context

GUI editor dispatch already handles configuration, fallback, and target
confirmation. The TUI has a common picker and bounded directory listing.

## Decisions

Reuse the launcher in both modes. Use the existing picker and directory
listing for TUI completion. Cache the listing for the typed parent directory
while filtering its children. Preserve the parent spelling when inserting a
result so relative paths and paths with spaces work as ordinary arguments.
Run the completed draft through normal command dispatch and start the detached
opener from the session directory so it resolves the same relative path.

## Risks and trade-offs

Filter results to the session directory, as with the existing path jail.
Explicit targets can still go through the existing confirmation flow.

## Expected bytes

About 2 KiB of release growth. Reuse rendering, directory listing, and editor
dispatch, with no additional dependency.
