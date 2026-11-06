## Why

Users moving from Jenkins Tray need to retain saved controllers, selected projects and credentials without copying secrets into Rust settings. The original's JSON schema differs from the Rust versioned store, so a validated, side-effect-free decoding boundary is the first migration prerequisite.

## What Changes

- Add bounded explicit decoding of the original `jenkins.configuration` JSON into a validated candidate configuration and protected controller/build credentials.
- Preserve controller labels, project identity/name, refresh and automatic-update preferences; retain native alert enable/sound choices without requesting OS permission.
- Return explicit notices for unsupported certificate bypass, custom sounds, unstable-notification policy, window-icon/display-name preferences and persisted acknowledgements. Ignore excluded Claim state.
- Reject malformed/unknown/duplicate data and invalid URLs/secrets atomically with redacted errors. No source edits, vault writes, network requests or startup auto-import.

## Capabilities

### New Capabilities

- `legacy-configuration-import`: portable candidate decoding and explicit compatibility notices.

### Modified Capabilities

None.

## Impact

New portable import module/tests, existing configuration/credential validation, explicit Base64 dependency already present transitively. Desktop preview/confirmation and transactional persistence are the next cycle, not part of this decoder API step. The older `jenkins.properties` format is a separate future adapter.
