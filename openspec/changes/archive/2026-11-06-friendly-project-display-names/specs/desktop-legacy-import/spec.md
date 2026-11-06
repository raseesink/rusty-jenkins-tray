## MODIFIED Requirements

### Requirement: Confirm an additive migration
Import SHALL require explicit confirmation. It SHALL add source controllers/selections only when none of their normalized endpoints already exists in the destination; any overlap SHALL reject the whole import before vault writes. Existing unrelated controllers/selections and build activity preferences SHALL remain intact. Importing refresh/update-check/project-display-name/native-alert preferences SHALL be a separate opt-in choice, default off. Secret import SHALL be a separate explicit choice, default on; existing native entries SHALL always be kept and counts reported. Declining secret import SHALL discard candidate secrets without persisting them. OS notification permission SHALL NOT be requested by import.

#### Scenario: Import beside existing settings
- **WHEN** the user confirms a nonoverlapping source and leaves preference replacement off
- **THEN** new controllers/selections persist, existing settings remain, and only selected secret persistence is attempted

#### Scenario: Overlapping endpoint
- **WHEN** a source endpoint is already configured
- **THEN** no source controllers, preferences or secrets are applied
