## Why

The original-format decoder is implemented, but users cannot yet import their saved Jenkins Tray setup. Add an explicit desktop workflow that preserves existing choices, handles secrets through the native vault and explains partial failures honestly.

## What Changes

- Settings offers an explicit source-path, bounded background inspection and a scrollable preview of controllers/project counts, protected-secret counts and every compatibility notice.
- Confirmation adds only new controllers; overlapping endpoints reject the whole import. Preference replacement and secret import are explicit choices. Source files remain unchanged and are not reread after preview.
- Import-only vault writes keep existing entries; cooperating native mutations share a per-user OS gate so absence checks cannot overwrite a concurrent cooperating save. No secrets enter settings or preview text.
- Save new secrets before atomically publishing merged settings. Report saved/kept counts and partial failures, without destructive rollback or claims of cross-store atomicity. Panic/unknown outcomes require restart before further settings edits.
- Background read/commit ownership keeps rendering responsive and accepted writes finish during shutdown. Successful imports update polling, alert and update-check preferences through existing publication.

## Capabilities

### New Capabilities

- `desktop-legacy-import`: explicit inspect/preview/confirm, safe merge and background lifetime.

### Modified Capabilities

- `controller-credentials`: conditional secret insertion with cooperating mutation serialization.

## Impact

Portable migration service, Settings/import UI, ConfigStore suspension/publication, desktop shutdown/native service wiring, credential mutation gates, documentation and fixture/widget/native smoke tests. No new dependencies, automatic migration, real user vault mutations during development or Claim support.
