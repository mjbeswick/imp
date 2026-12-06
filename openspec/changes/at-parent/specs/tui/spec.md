## ADDED Requirements

### Requirement: The @ menu reaches one level above the session root

The system SHALL list the parent of the session root in the `@` menu when the user types `@/..` or highlights the `../` row at the root, SHALL list nothing above that parent, SHALL NOT insert a file or folder outside the session root, and SHALL show a line naming the session root when the user chooses such a path.

#### Scenario: Typing @/..

- **WHEN** the session root is `/home/m/shop/src` and the user types `@/..` after a space
- **THEN** the menu lists the entries of `/home/m/shop`, hidden files omitted

#### Scenario: Parent row at the root

- **WHEN** the menu is at the session root and the user highlights `../`
- **THEN** the menu lists the entries of the parent

#### Scenario: Nothing above the parent

- **WHEN** the user types `@/../..` in a session rooted at `/home/m/shop/src`
- **THEN** no entries of `/home/m` or above are listed

#### Scenario: Choosing a path outside the root

- **WHEN** the user chooses `../config.toml` from the parent listing
- **THEN** nothing is inserted and one line says the path is outside the session root `/home/m/shop/src`

#### Scenario: Inside the root still inserts

- **WHEN** the user chooses `main.rs` under the session root
- **THEN** the reference is inserted as before
