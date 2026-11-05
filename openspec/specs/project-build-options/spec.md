# Project build options Specification

## Purpose

Allow token-protected job submissions and explicit build causes through isolated native credential storage and responsive desktop editing.

## Requirements

### Requirement: Isolate saved options by job identity
Build options SHALL store an optional job token and optional cause in a versioned native-vault entry separate from controller credentials. At least one non-whitespace value SHALL be supplied, neither field SHALL contain control characters, and their combined UTF-8 size SHALL not exceed 1024 bytes. Identity SHALL include the normalized controller and validated relative job directory separately, preserving path case and encoded branch names. Invalid/corrupt/unavailable storage SHALL fail explicitly; only true absence SHALL omit options. Configuration JSON, diagnostics and Debug SHALL NOT contain these values. Removing monitoring or relocating a controller SHALL NOT copy or delete vault entries implicitly.

#### Scenario: Same job path on another controller
- **WHEN** options are saved for a nested encoded job on one controller
- **THEN** another controller or differently cased job/context cannot load them and controller authentication remains unchanged

### Requirement: Edit build options without exposing saved secrets
Each monitored card SHALL offer a keyboard-accessible Build options action when its service is available and Quit has not begun. The form SHALL identify the saved job target, show presence only, never prefill saved values, mask the token and explain that Save replaces both fields. Save, discard/close and confirmed Forget SHALL be explicit. Blank values SHALL omit a field; invalid drafts or vault failures SHALL display redacted errors without reporting success. Closing, hiding or settings navigation SHALL clear secret drafts and text-edit undo history.

#### Scenario: Replace then forget
- **WHEN** the user saves valid fields and later confirms Forget for that target
- **THEN** background storage reports saved presence then absence, without changing controller credentials, monitoring configuration or submitting a build

### Requirement: Preserve mutation identity and responsive shutdown
Vault operations SHALL execute off the event thread, preserve accepted command order and finish accepted writes/deletes even after the editor closes or Quit begins. Stale inspections SHALL NOT replace newer target state. Target changes and build submission SHALL be blocked while an options mutation is pending. Accepted build work SHALL retain its captured identity and resolve the current options once on its background thread. Quit SHALL clear drafts, reject new commands and wait responsively for both command and build workers; failures/panics SHALL be redacted and SHALL NOT cause replay. Smoke mode SHALL NOT create options services or access their entries.

#### Scenario: Quit during save
- **WHEN** Quit begins while a vault save is delayed
- **THEN** the form draft is cleared, the UI stays responsive and shutdown waits until the accepted mutation completes without retargeting it
