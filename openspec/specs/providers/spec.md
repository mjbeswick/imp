# providers Specification

## Purpose

Lets one binary speak to several model providers by translating the internal conversation and tool calls into each provider's request and stream format.

## Requirements

### Requirement: A provider profile chooses the endpoint

The system SHALL accept `provider=deepseek|openai|anthropic|gemini|ollama|custom`, SHALL supply a default base URL, model, key variable, and stream dialect for each, and SHALL let `base_url`, `model`, and `api_key` override the profile.

#### Scenario: DeepSeek default
- **WHEN** no provider is set
- **THEN** the session uses the DeepSeek base URL, `deepseek-flash`, and `DEEPSEEK_API_KEY`

#### Scenario: OpenAI
- **WHEN** the user sets `provider=openai` and `OPENAI_API_KEY`
- **THEN** requests go to OpenAI's chat completions endpoint with a Bearer token

#### Scenario: Local model
- **WHEN** the user sets `provider=ollama` and no key
- **THEN** the session starts against `http://localhost:11434` without an auth header

### Requirement: Where the key comes from

The system SHALL resolve a key from `IMP_API_KEY`, then the profile's variable in the environment, then that variable in the keys file in the config directory, then `api_key`, SHALL refuse to start in line mode or a pipeline when a required key is missing by naming the variable it looked for and saying a terminal run can set it, and SHALL offer the chat a provider picker and key entry instead of refusing.

#### Scenario: Missing key
- **WHEN** `provider=anthropic`, no key is stored, and the run is a pipeline
- **THEN** imp exits with an error naming `ANTHROPIC_API_KEY` and saying a terminal run can set it

#### Scenario: Environment wins
- **WHEN** `DEEPSEEK_API_KEY` is exported and the keys file holds another value
- **THEN** the exported key is used

#### Scenario: Stored key
- **WHEN** no variable is set and the keys file holds `DEEPSEEK_API_KEY=sk-...`
- **THEN** the session uses that key

#### Scenario: Custom host
- **WHEN** `provider=custom` and `base_url` is set
- **THEN** the profile's stream dialect and key variable apply, and a stored key is used when the variable is unset

### Requirement: OpenAI-compatible providers share one adapter

The system SHALL send `chat/completions` requests with `messages`, `tools`, and a stream flag, SHALL parse `choices[].delta` content, reasoning, and tool calls, SHALL accept usage fields when present and tolerate their absence, and SHALL use `max_completion_tokens` instead of `max_tokens` for models that require it.

#### Scenario: OpenAI stream
- **WHEN** a streamed reply carries content deltas
- **THEN** the text appears in order and the finish reason ends the turn

#### Scenario: No cache fields
- **WHEN** the provider reports usage without cache counts
- **THEN** the session records zero cache tokens and the turn continues

#### Scenario: Reasoning effort
- **WHEN** thinking is on for a model that supports `reasoning_effort`
- **THEN** that field is sent and no DeepSeek `thinking` object is included

### Requirement: Anthropic has its own adapter

The system SHALL send `POST /v1/messages` with `x-api-key` and `anthropic-version` headers, SHALL move system messages into the top-level `system` field, SHALL translate tools to `input_schema`, SHALL send tool results as `tool_result` blocks, and SHALL parse `content_block_delta`, `message_delta`, and `message_stop` events into text, reasoning, and tool calls.

#### Scenario: Anthropic text
- **WHEN** the stream emits `text_delta` blocks
- **THEN** the text arrives in order and the message stops cleanly

#### Scenario: Anthropic tools
- **WHEN** the model calls `bash`
- **THEN** a `tool_use` block becomes a tool call and the result returns as a `tool_result`

#### Scenario: Thinking block
- **WHEN** the stream emits a `thinking_delta`
- **THEN** it becomes reasoning content, not answer text

### Requirement: Gemini has its own adapter

The system SHALL call `streamGenerateContent` with `alt=sse` and `x-goog-api-key`, SHALL send `systemInstruction` and `contents`, SHALL translate tools to `functionDeclarations`, SHALL parse text and `functionCall` parts, and SHALL map `usageMetadata` to prompt, output, and cached token counts.

#### Scenario: Gemini text
- **WHEN** a candidate part carries text
- **THEN** the text streams into the reply

#### Scenario: Gemini function call
- **WHEN** a part carries a `functionCall`
- **THEN** it becomes an internal tool call with the same name and arguments

#### Scenario: Usage
- **WHEN** `usageMetadata` reports token counts
- **THEN** the status line's token and cache figures reflect them

### Requirement: Capabilities gate optional fields and tools

The system SHALL omit fields a provider does not accept, SHALL expose `search` only when the provider implements the search and fetch endpoints, and SHALL keep the prompt free of the search line when the tool is absent.

#### Scenario: No search on OpenAI
- **WHEN** the active provider is OpenAI
- **THEN** the tool schema has no `search` and the prompt has no search line

#### Scenario: DeepSeek search
- **WHEN** the active provider is DeepSeek
- **THEN** `search` and `fetch` are available as today

#### Scenario: Thinking unsupported
- **WHEN** a provider has no thinking field
- **THEN** no thinking or reasoning field is sent even if `thinking=true`

### Requirement: Cost is reported only where known

The system SHALL show a price only for models with a known price, SHALL keep showing tokens for every provider, and SHALL NOT guess a price for an unknown model.

#### Scenario: Unknown price
- **WHEN** the provider is OpenAI and no price entry exists
- **THEN** the status line shows tokens and no cost

### Requirement: First run picks a provider

The system SHALL, in the chat with no key for the active provider, open the provider picker listing the built-in profiles and the named providers with the active one highlighted, SHALL apply a profile that needs no key at once, SHALL otherwise open a masked key row naming the profile's variable, and SHALL quit on Esc.

#### Scenario: Picker
- **WHEN** the chat starts with `provider=deepseek` and no key
- **THEN** the picker lists the built-in profiles and the named providers, with DeepSeek highlighted

#### Scenario: No key needed
- **WHEN** the user picks Ollama
- **THEN** the chat starts at once with no key row

#### Scenario: Escape
- **WHEN** the user presses Esc on the key row or the picker
- **THEN** the chat closes without writing a key

### Requirement: The key entry checks and saves

The system SHALL mask the key row with one star per character, SHALL append typed characters and remove them with Backspace, SHALL on Enter check the key with one provider request, SHALL save it and apply the provider on success, SHALL keep the row open and show the server's answer on a 4xx, SHALL save it with a warning when the check cannot reach the server, and SHALL write the keys file read and writable by its owner only.

#### Scenario: Typed key
- **WHEN** the user picks DeepSeek and types a working key
- **THEN** the row shows stars, the key is saved, the chat starts on `deepseek-flash`, and no error is shown

#### Scenario: Wrong key
- **WHEN** the provider answers `HTTP 401`
- **THEN** the row stays open with the error and the file is unchanged

#### Scenario: Offline
- **WHEN** the check cannot reach the server
- **THEN** the key is saved, the chat starts, and a warning says the check did not run

#### Scenario: File mode
- **WHEN** the key is saved
- **THEN** the keys file is readable and writable by the owner only

### Requirement: Anthropic requests carry no sampling parameters

The system SHALL send no `temperature`, `top_p`, or `top_k` in requests to the Anthropic provider, whatever the model, and SHALL list current Claude models in the built-in catalog, with `claude-opus-5-5` as the provider default.

#### Scenario: Current model
- **WHEN** the session model is `claude-opus-5-5` and a turn starts
- **THEN** the request body has no `temperature`

#### Scenario: Catalog
- **WHEN** the models endpoint is unreachable and the user opens `/model` on Anthropic
- **THEN** the picker lists `claude-opus-5-5`, `claude-sonnet-5-5`, and `claude-haiku-5-5`

### Requirement: Effort is a separate dial

The system SHALL keep an effort setting of `low`, `medium`, or `high`, unset by default, separate from the thinking switch, SHALL send it as `reasoning_effort` to OpenAI-compatible providers, sending `low` when unset, SHALL send it as `output_config.effort` to Anthropic when set, and SHALL note once per session when the provider has no such dial.

#### Scenario: Anthropic
- **WHEN** effort is `high` and the provider is Anthropic
- **THEN** the request body has `output_config.effort` set to `high`

#### Scenario: Unset
- **WHEN** effort is unset and the provider is DeepSeek with thinking on
- **THEN** the request sends `reasoning_effort: low`, as before

#### Scenario: No dial
- **WHEN** the provider is Ollama and the user runs `/effort high`
- **THEN** one line says the provider has no effort setting

### Requirement: A provider lists its models in the config

The system SHALL read `provider.<name>.models` as a comma-separated list of model names for a named provider, SHALL always include the provider's default model in that list, and SHALL write the list back to the managed providers block, omitting the line when the list is empty.

#### Scenario: Two models
- **WHEN** the config holds `provider.work.models = m1, m2`
- **THEN** the provider `work` offers `m1` and `m2`, and its default model is offered too

#### Scenario: Empty list
- **WHEN** a provider has no models beyond its default
- **THEN** the managed block has no `models` line for it

### Requirement: Built-in providers are listed only when configured

The system SHALL list a built-in provider in the `/model` list only when its key variable is set or it needs no key, SHALL NOT list an unconfigured built-in provider, and SHALL NOT require its key merely because it is listed.

#### Scenario: OpenAI without a key
- **WHEN** `OPENAI_API_KEY` is unset and OpenAI is not the active provider
- **THEN** no `openai::` row appears in the `/model` list

#### Scenario: Ollama needs no key
- **WHEN** the Ollama provider is not disabled
- **THEN** its rows appear in the `/model` list without a key

### Requirement: A provider can be switched off

The system SHALL read `provider.<name>.enabled` from the config, SHALL treat a provider as enabled when the flag is absent or true, and SHALL remove a provider set to false from the `/model` list.

#### Scenario: Switched off
- **WHEN** the config sets `provider.openai.enabled = false` and `OPENAI_API_KEY` is set
- **THEN** no `openai::` row appears in the `/model` list

#### Scenario: Active provider kept
- **WHEN** the active provider is switched off
- **THEN** its current model still appears, so the session is not hidden

### Requirement: The providers list shows each provider's state

The system SHALL show each provider in the providers list in one of three states: active, marked as current; unconfigured, dimmed with a note that no key is set; or disabled, struck through with the word off. A provider that is both unconfigured and disabled SHALL show as disabled.

#### Scenario: Active provider
- **WHEN** a provider is the active one
- **THEN** its row carries the current marker

#### Scenario: Unconfigured provider
- **WHEN** a provider needs a key and its key variable is unset
- **THEN** its row is dimmed and notes that no key is set

#### Scenario: Disabled provider
- **WHEN** `provider.<name>.enabled = false`
- **THEN** its row is struck through and marked off

### Requirement: Switching a provider off is saved

The system SHALL save `provider.<name>.enabled = false` to the config file, keeping its comments, and SHALL load it back as disabled.

#### Scenario: Round-trip
- **WHEN** the switch is saved and the config is loaded again
- **THEN** the provider is disabled

### Requirement: The providers list shows every provider and its state

The system SHALL list every built-in and named provider in the providers list modal, opened by `/provider`, marking each as active, unconfigured, or off.

#### Scenario: Listing
- **WHEN** the user opens `/provider`
- **THEN** every built-in and named provider appears, with its state marked

### Requirement: Enter opens a provider's config

The system SHALL open the provider config modal for the selected provider when Enter is pressed in the providers list.

#### Scenario: Open config
- **WHEN** the user selects a provider and presses Enter
- **THEN** the provider config modal opens for that provider

### Requirement: Keys act on the selected provider

The system SHALL make the selected provider active on `u`, toggle its enabled state on space, delete it on `d` when it is named, and open a new provider config on `n`.

#### Scenario: Toggle
- **WHEN** the user presses space on an enabled provider
- **THEN** the provider is disabled and `provider.<name>.enabled = false` is saved

#### Scenario: Built-in cannot be deleted
- **WHEN** the user presses `d` on a built-in provider
- **THEN** nothing is deleted and the user is told it can only be disabled

#### Scenario: Delete named
- **WHEN** the user presses `d` on a named provider and confirms
- **THEN** its lines are removed from the config

### Requirement: The config modal saves or cancels

The system SHALL save the edited provider config when the user chooses Save, SHALL discard the edits when the user chooses Cancel, and SHALL save a typed key in that provider's config entry. The config file SHALL be readable only by its owner, because it can hold keys. Decision: the user chose the config over the keys file on this point.

#### Scenario: Save
- **WHEN** the user edits a field and saves
- **THEN** the config holds the new value

#### Scenario: Cancel
- **WHEN** the user edits a field and cancels
- **THEN** the config and the keys file are unchanged

#### Scenario: Key saved in the config
- **WHEN** the user types an API key and saves
- **THEN** the key is written to that provider's config entry, and the config file is owner-only

### Requirement: The model list stays a model list

The `/model` list SHALL list models only and SHALL NOT carry provider actions.

#### Scenario: Model list
- **WHEN** the user opens `/model`
- **THEN** each row names its provider and offers no enable, disable, or delete action

### Requirement: Provider profile names

The system SHALL give each new provider profile a default name taken from its dialect, with a numeric suffix when that name is taken, SHALL let the user edit the name in the provider form, and SHALL refuse a name that matches a built-in provider or another saved profile.

#### Scenario: Default name for a new profile
- **WHEN** the user adds a provider with dialect `openai` and no saved profile is named `openai-2`
- **THEN** the form's name field is pre-filled with `openai-2`, because every dialect name is a built-in name and cannot be used

#### Scenario: Default name with a taken name
- **WHEN** a profile named `custom-2` already exists and the user adds another provider with dialect `custom`
- **THEN** the form's name field is pre-filled with `custom-3`

#### Scenario: Built-in copy
- **WHEN** the user configures the built-in `deepseek` provider and saves it as a copy
- **THEN** the form's name field is pre-filled with `deepseek-2`, because `deepseek` is a built-in name and cannot be used

#### Scenario: Refuse a built-in name
- **WHEN** the user saves a profile named `openai`
- **THEN** an error row says the name is a built-in provider name, the form stays open, and nothing is saved

#### Scenario: Refuse a duplicate name
- **WHEN** the user saves a profile named `work` while another saved profile is named `work`
- **THEN** an error row says the provider already exists, the form stays open, and nothing is saved

#### Scenario: Keep its own name
- **WHEN** the user edits a saved profile `work` and saves it with the name `work` unchanged
- **THEN** the save succeeds

#### Scenario: Rename a profile
- **WHEN** the user edits a saved profile `work`, changes the name to `office`, and saves
- **THEN** the profile is saved as `office`, and `work` is no longer listed

#### Scenario: Invalid characters
- **WHEN** the user saves a name with a space or a slash
- **THEN** an error row says the name must be letters, digits, `-` or `_`, and the form stays open

### Requirement: Keyless built-in providers are listed when switched on

The system SHALL hide the built-in providers that need no API key (Ollama and Custom) from the provider and model lists until they are switched on with `provider.<name>.enabled = true`, SHALL always list the active provider, SHALL never list a provider switched off with `provider.<name>.enabled = false`, and SHALL keep listing a built-in that needs a key once its key is set.

#### Scenario: Hidden by default
- **WHEN** the user has no `provider.ollama.enabled` or `provider.custom.enabled` setting and opens `/provider` or `/model`
- **THEN** neither Ollama nor Custom is listed

#### Scenario: Switched on in the config
- **WHEN** the config contains `provider.custom.enabled = true` and the user opens `/provider` or `/model`
- **THEN** Custom is listed in both

#### Scenario: Active provider stays listed
- **WHEN** Ollama is the active provider and no setting switches it on
- **THEN** Ollama is still listed in `/provider` and `/model`

#### Scenario: Switched off
- **WHEN** the config contains `provider.custom.enabled = false`
- **THEN** Custom is not listed in `/provider` or `/model`, because the user switched it off

#### Scenario: Keyed built-in unchanged
- **WHEN** the user has not set an OpenAI key
- **THEN** OpenAI is not listed in `/model`, and `/provider` shows it with the "no key" label, as before
