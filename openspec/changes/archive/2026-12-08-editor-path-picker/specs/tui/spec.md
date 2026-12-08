## REMOVED Requirements

### Requirement: /open launches a GUI editor without blocking

**Reason**: The GUI editor command is named `/editor`.
**Migration**: Use `/editor [target]`.

## ADDED Requirements

### Requirement: /editor launches a GUI editor without blocking

The system SHALL provide `/editor [target]` in the terminal UI and line mode. It SHALL open the target, or the session directory when omitted, in the configured GUI editor or OS opener. The launch SHALL be detached and leave the chat and its directory in place. The command palette and help SHALL list `/editor` and omit `/open`. The old command name SHALL be rejected.

#### Scenario: Open an explicit target
- **WHEN** the user runs `/editor src/main.rs` and `visual` is set
- **THEN** the configured editor opens that file and the chat keeps running

#### Scenario: Open the current directory
- **WHEN** the user runs `/editor` with no target and neither `visual` nor `$VISUAL` is set
- **THEN** the OS opener opens the session directory

### Requirement: /editor offers file and directory completion

The terminal UI SHALL offer matching files and directories inside the session directory after `/editor `. It SHALL allow narrowing a nested path. Tab SHALL insert the highlighted path into the draft without opening it. Enter SHALL open the chosen or explicitly typed target through the existing editor target checks.

#### Scenario: Complete a nested file
- **WHEN** the user types `/editor src/ma` and presses Tab on `main.rs`
- **THEN** the draft reads `/editor src/main.rs` and the editor has not launched

#### Scenario: Choose a directory
- **WHEN** the user highlights a directory and presses Enter
- **THEN** the GUI editor opens that directory and the session directory stays in place

#### Scenario: No matching path
- **WHEN** the user enters an explicit path with no completion matches
- **THEN** the editor command applies its existing target checks to the typed path
