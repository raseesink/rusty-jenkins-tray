## MODIFIED Requirements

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
