## MODIFIED Requirements

### Requirement: The composer is a filled block with an accent bar

The system SHALL draw the composer on the window's own background with a thin `▏` bar in the active agent's colour on every row of the composer, SHALL leave one blank row above and one below the input inside the composer, and SHALL draw no prompt glyph before the input.

#### Scenario: Block with blank rows
- **WHEN** the session is idle and the input is empty
- **THEN** the composer shows the caret at the input's start with a blank row above and below it, on the window background

#### Scenario: Bar spans the composer in the agent colour
- **WHEN** the composer holds the input, the blank rows, and the footer row
- **THEN** the thin bar is drawn on every row in the active agent's colour

#### Scenario: No panel fill
- **WHEN** any composer row is drawn
- **THEN** no panel background is painted behind it, so the window background shows through

## ADDED Requirements

### Requirement: The composer's bottom edge is a solid row

The system SHALL draw the composer's bottom edge as one row directly below the box, filled along the full width with the solid glyph `▀` in the composer's fill colour, with no gaps, and SHALL draw the thin accent bar on that edge row in the active agent's colour.

#### Scenario: Solid edge

- **WHEN** the composer is drawn at any width
- **THEN** the row below the box is filled with `▀` from the left bar to the right edge, with no gap between glyphs

#### Scenario: Bar on the edge

- **WHEN** the composer's bottom edge row is drawn
- **THEN** the thin `▏` bar in the active agent's colour sits at its left edge
