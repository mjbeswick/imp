## REMOVED Requirements

### Requirement: The directory picker chooses with Enter

This requirement is removed: `/cd` no longer opens a directory browser. The path menu replaces it.

### Requirement: The directory list starts with this folder and its parent

This requirement is removed: `/cd` lists folders in the path menu, without `./` and `../` rows.

## MODIFIED Requirements

### Requirement: Browsing pickers show their directory

The system SHALL put the directory being browsed in the title of the `/image` picker, shortening the home directory to `~` and cutting from the left when it does not fit.

#### Scenario: Browse
- **WHEN** the user opens `/image` in the home directory's `Projects/imp` and opens `src/`
- **THEN** the title reads `image ~/Projects/imp/src`

## ADDED Requirements

### Requirement: /cd completes a path in the autocomplete

The system SHALL treat `/cd` as a free-text command, SHALL leave `/cd ` in the composer when it is chosen, SHALL list the folders that match the typed path in the autocomplete while the composer holds `/cd` and that path, SHALL list folders only, and SHALL open no modal.

#### Scenario: Choosing the command
- **WHEN** the user chooses `/cd` in the autocomplete and presses Tab
- **THEN** the composer holds `/cd ` and no browser opens

#### Scenario: Folders listed
- **WHEN** the composer holds `/cd ~/Pro`
- **THEN** the autocomplete lists the folders in the home folder whose names contain `Pro`, each as `name/`, and no files

#### Scenario: Tab completes a folder
- **WHEN** the highlight is on `src/` and the user presses Tab
- **THEN** the composer holds `/cd <absolute path of src>/` and the autocomplete lists the folders in `src`

#### Scenario: Each segment completes
- **WHEN** the user has completed `/cd ~/Projects/` and then `imp/` with Tab
- **THEN** the composer holds `/cd ~/Projects/imp/` and the autocomplete lists the folders in `imp`, and the next Tab completes the next segment the same way

#### Scenario: Enter chooses a folder
- **WHEN** the highlight is on `src/` and the user presses Enter
- **THEN** the menu closes and the session root becomes the absolute path of `src`

#### Scenario: Bare cd
- **WHEN** the user runs `/cd` with no argument
- **THEN** the session root is reported as `/cwd` reports it, and no menu opens

#### Scenario: Not a folder
- **WHEN** the typed path names no folder
- **THEN** no menu opens and Enter runs the typed text as before
