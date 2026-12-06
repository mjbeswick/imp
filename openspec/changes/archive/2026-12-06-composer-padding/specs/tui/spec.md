## ADDED Requirements

### Requirement: The composer ends with a fill strip

The system SHALL draw one strip row between the composer box and the status row, holding the glyph pattern across the box's full width, cut at its edge, with the box's fill colour as foreground on the window background and no bar.

#### Scenario: Strip between the box and the status row

- **WHEN** the composer holds one line of text
- **THEN** the status row follows the strip row, the strip row follows the box's footer row, and the block above keeps its blank, input, blank, and footer rows, so the strip is not part of the block and the box grows by exactly one row

#### Scenario: Strip glyphs

- **WHEN** the strip is drawn
- **THEN** it holds the glyph pattern `🬄🮄🮄🮄🮄🮄🮄🮄🮄🮄🮄`, repeated across the box's full width

#### Scenario: Strip colour

- **WHEN** the composer is drawn with colour in any theme
- **THEN** the strip's glyphs are drawn with the box's fill colour as the foreground, and the strip row has no panel background

#### Scenario: Strip spans the width

- **WHEN** the box is drawn at a given width
- **THEN** the strip repeats the glyph pattern across the full width of the box

#### Scenario: Strip cut at the edge

- **WHEN** the box is narrower than the strip pattern
- **THEN** the strip is cut at the box edge and does not wrap onto another row

#### Scenario: Strip has no bar

- **WHEN** the composer's strip row is drawn
- **THEN** the left bar `▌` does not appear on the strip row
