## ADDED Requirements

### Requirement: A typed folder path browses that folder

The system SHALL browse the folder a typed path names under the session root in the `@` menu, SHALL treat `./` as the session root and `name/` as a folder under it, SHALL filter that folder's entries by the text after its last `/`, and SHALL insert a chosen entry as a reference relative to the session root.

#### Scenario: Current folder

- **WHEN** the user types `@./` in a session rooted at `/home/m/shop`
- **THEN** the menu lists the entries of `/home/m/shop`

#### Scenario: Subfolder

- **WHEN** the user types `@src/`
- **THEN** the menu lists the entries of `src` under the session root

#### Scenario: Filter inside a folder

- **WHEN** the user types `@./sr`
- **THEN** the menu lists the entries of the session root whose names contain `sr`

#### Scenario: Insert relative reference

- **WHEN** the user chooses `main.rs` in the `src` listing
- **THEN** the reference `./src/main.rs` is inserted

#### Scenario: Path outside the root

- **WHEN** the user types a path that leaves the session root
- **THEN** the listing does not change
