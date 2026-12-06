## ADDED Requirements

### Requirement: A shifted letter types its capital in every text field

The system SHALL type a letter as its capital when the user holds Shift, in every text field, including the provider form and the picker filter, whether the terminal sends the key as plain text or in the kitty keyboard form `CSI <codepoint> ; <modifier> u`. The system SHALL NOT drop a printable letter that arrives with the Shift modifier, and SHALL keep Ctrl+letter, Enter, Tab, Esc, Backspace, and Shift+Enter with their existing meanings.

#### Scenario: Shifted letter sent in the kitty form
- **WHEN** the terminal sends `CSI 97 ; 2 u` and `CSI 98 ; 2 u` while the provider form's base field is focused
- **THEN** the base field gains `A` and then `B`

#### Scenario: Shifted letter in the picker filter
- **WHEN** the picker is open with an empty filter and the terminal sends `CSI 97 ; 2 u`
- **THEN** the filter gains `A`

#### Scenario: Plain letter in the kitty form
- **WHEN** the terminal sends `CSI 97 u` with no modifier
- **THEN** the field gains `a`

#### Scenario: Ctrl+letter keeps its meaning
- **WHEN** the terminal sends `CSI 97 ; 5 u`
- **THEN** the key is Ctrl+a and no letter is typed

#### Scenario: Enter and Esc keep their meaning
- **WHEN** the terminal sends `CSI 13 u` or `CSI 27 u`
- **THEN** the key is Enter or Esc, and no letter is typed
