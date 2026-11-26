## ADDED Requirements

### Requirement: The composer ends with a fill strip

The system SHALL draw one row below the composer's last text row, inside the box, holding the glyph strip `🬄🮄🮄🮄🮄🮄🮄🮄🮄🮄🮄` repeated across the full width of the box and cut at its edge, SHALL draw the strip in the default foreground colour, SHALL draw no bar on the strip row, and SHALL count the strip as one row of the composer's height.

#### Scenario: Strip below the text

- **WHEN** the composer holds one line of text
- **THEN** the box shows that line, then one strip row, and the strip spans the box width

#### Scenario: Strip colour

- **WHEN** the composer is drawn in any theme
- **THEN** the strip is drawn in the same default foreground colour as the composer text, not in the bar colour

#### Scenario: Strip cut at the edge

- **WHEN** the box is narrower than the strip pattern
- **THEN** the strip is cut at the box edge and does not wrap onto another row

#### Scenario: Strip has no bar

- **WHEN** the composer's strip row is drawn
- **THEN** the left bar `▌` appears on the text rows only
