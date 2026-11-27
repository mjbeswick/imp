## ADDED Requirements

### Requirement: The provider list shows state, not a current marker

The system SHALL show each provider's state in the provider list as one of `active`, `off`, or `no key`, SHALL allow any number of providers to be configured and active at the same time, and SHALL NOT mark any one provider as the current provider.

#### Scenario: Two providers active

- **WHEN** OpenAI and DeepSeek are both configured and active
- **THEN** both rows show `active`, and neither row shows `current`

#### Scenario: Off provider

- **WHEN** a configured provider is switched off
- **THEN** its row shows `off`

#### Scenario: No key

- **WHEN** a provider has no key
- **THEN** its row shows `no key`
