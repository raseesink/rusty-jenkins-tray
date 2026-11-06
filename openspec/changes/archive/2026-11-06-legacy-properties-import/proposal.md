## Why

The original falls back to jenkins.properties when its JSON configuration is absent. Rust's explicit importer only accepts JSON, leaving older installations without a migration path despite having a complete preview and safe persistence workflow.

## What Changes

- Add bounded UTF-8/BOM properties decoding based on the actual original parser and indexed server/project mapping.
- Preserve original first-equals, trimming, comments, last-definition-wins, boolean/default and signed-32-bit integer semantics, with explicit rejection of invalid counts/references and existing domain/credential failures.
- Report repeated definitions and unused properties as fixed count-only compatibility notices rather than silently losing them; continue excluding Claim state.
- Add an explicit JSON/Legacy properties selector, default JSON, to background inspection. Changing format invalidates the preview; extension guessing and fallback are not used.
- Feed both formats through the existing candidate validation, additive confirmation, native-secret policy and failure/shutdown handling. Preserve source files.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `legacy-configuration-import`: properties adapter, shared bounded candidate conversion and format-specific validation/notices.
- `desktop-legacy-import`: explicit format selection, captured background reading and preview invalidation.

## Impact

Legacy decoder/refactor, migration read API, import UI, fixtures/widget tests, documentation and native captures. No dependencies, normal startup changes, automatic import, vault policy/schema changes or Claim plugin integration.
