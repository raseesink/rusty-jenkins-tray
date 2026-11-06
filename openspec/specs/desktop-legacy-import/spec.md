# Desktop legacy import Specification

## Purpose

Let users explicitly review and migrate original Jenkins Tray configuration files into Rust settings and native credentials without silently replacing saved choices or hiding partial failures.

## Requirements

### Requirement: Inspect and preview original settings explicitly
Settings SHALL provide an explicit source-path Inspect operation using bounded background regular-file reading and the existing legacy decoder. A visible source-format choice SHALL default to original JSON and SHALL also support Legacy properties. The selected format SHALL be captured for inspection without extension guessing or parser fallback. Format/path edits SHALL invalidate a previous preview; format/path controls SHALL be unavailable during inspection and commit. No import SHALL run automatically. A successful inspection SHALL present controllers/project counts, protected-secret counts, source refresh/update-check/display-name/alert/sound preference values and every compatibility notice without displaying secret values. It SHALL own the decoded candidate and SHALL NOT reread the source at confirmation. Cancel and navigation away before confirmation SHALL discard the preview without mutations. Source files SHALL remain unchanged.

#### Scenario: Review a source file
- **WHEN** a valid original file is inspected
- **THEN** a scrollable preview and import choices are available without changing destination settings or native credentials

#### Scenario: Invalid or oversized source
- **WHEN** the source is missing, nonregular, unreadable, oversized or invalid
- **THEN** a redacted error is shown with no partial preview or mutations

#### Scenario: Change source format
- **WHEN** the user changes between original JSON and Legacy properties after inspecting a source
- **THEN** the previous candidate is discarded and a new explicit inspection is required before confirmation

### Requirement: Confirm an additive migration
Import SHALL require explicit confirmation. It SHALL add source controllers/selections only when none of their normalized endpoints already exists in the destination; any overlap SHALL reject the whole import before vault writes. Existing unrelated controllers/selections and build activity preferences SHALL remain intact. Importing refresh/update-check/project-display-name/native-alert preferences SHALL be a separate opt-in choice, default off. Secret import SHALL be a separate explicit choice, default on; existing native entries SHALL always be kept and counts reported. Declining secret import SHALL discard candidate secrets without persisting them. OS notification permission SHALL NOT be requested by import.

#### Scenario: Import beside existing settings
- **WHEN** the user confirms a nonoverlapping source and leaves preference replacement off
- **THEN** new controllers/selections persist, existing settings remain, and only selected secret persistence is attempted

#### Scenario: Overlapping endpoint
- **WHEN** a source endpoint is already configured
- **THEN** no source controllers, preferences or secrets are applied

### Requirement: Report partial effects without destructive rollback
Commit SHALL compare captured destination configuration before mutations and before final settings publication. New secrets SHALL be stored before atomic merged settings publication. Ordinary failure SHALL report its stage and confirmed saved/kept secret counts; prior successful secret saves SHALL remain, and failed vault calls SHALL be described as potentially uncertain. No compensating credential deletion SHALL occur. Settings SHALL NOT be published after a failed secret operation. Worker panic/unknown outcomes SHALL require restart before further settings writes rather than assuming nothing changed. Successful import SHALL publish the new configuration to monitoring and preference policy.

#### Scenario: Vault failure after one save
- **WHEN** one credential has been saved and a subsequent secret operation fails
- **THEN** settings remain unpublished and feedback identifies the failure and prior saved count without deleting stored entries

#### Scenario: Settings publication fails
- **WHEN** all selected secret operations finish but settings cannot be atomically saved
- **THEN** previous settings remain authoritative and the saved/kept counts are reported for retry

### Requirement: Own background migration work
Inspection and commit SHALL preserve responsive desktop rendering. Only one import operation SHALL be admitted at a time. Accepted commits SHALL finish during cooperative shutdown; unconfirmed previews SHALL be cleared on cancel/navigation/hide/quit. Destination writes and conflicting Settings interaction SHALL be suspended while committing, and successful completion SHALL be processed even when the import page is hidden. Controls/notices SHALL remain reachable at the supported minimum window size with keyboard activation.

#### Scenario: Quit during commit
- **WHEN** quit is requested while import is saving secrets
- **THEN** the event loop remains active until accepted work finishes and is joined
