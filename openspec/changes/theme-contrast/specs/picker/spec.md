## ADDED Requirements

### Requirement: Picker text uses the active theme

The system SHALL paint each picker label and the filter text in the theme's text colour, SHALL paint each description and the `current` word in the theme's muted colour, SHALL paint the `■` current marker and the `▎` accent bar in the theme's accent colour, and SHALL keep every picker text run readable against the panel and the highlight in every theme.

#### Scenario: Light theme labels
- **WHEN** the `default-light` theme is active and the picker opens in a dark terminal
- **THEN** the labels are drawn in the dark text colour on the light panel, not in the terminal's default colour

#### Scenario: Muted descriptions
- **WHEN** a picker row has a description
- **THEN** the description is drawn in the muted colour and the label in the text colour

#### Scenario: Every theme passes contrast
- **WHEN** the contrast check runs over every theme except `mono`
- **THEN** the label text and the muted text each reach 4.5:1 contrast against that theme's panel, and the highlighted row's text reaches 4.5:1 against its select background

#### Scenario: Mono
- **WHEN** the mono theme is active
- **THEN** the picker draws its text with no colour, as before

## MODIFIED Requirements

### Requirement: The picker filter takes focus and shows a cursor

The system SHALL put the keyboard focus in the picker filter while the overlay is open, SHALL draw a visible cursor at the end of the filter text when the filter holds text, SHALL append typed characters and remove them with Backspace, SHALL hide the cursor again when the overlay closes, and SHALL leave the terminal unchanged when the overlay does not fit.

#### Scenario: Cursor
- **WHEN** the picker opens with an empty filter
- **THEN** no cursor is drawn, the placeholder title is fully readable, and the first typed character shows the cursor

#### Scenario: Typing
- **WHEN** the user types `rev`
- **THEN** the filter reads `rev` with the cursor after it and the list narrows

#### Scenario: Backspace
- **WHEN** the filter is `rev` and the user presses Backspace
- **THEN** the filter reads `re` and the cursor sits after `e`

#### Scenario: Close
- **WHEN** the picker closes
- **THEN** the cursor returns to the composer and no cursor remains in the overlay region
