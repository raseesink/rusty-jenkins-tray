## Context

See proposal.md. Original LegacyConfigurationService reads servers.count/projects.count and bracket-indexed groups; PropertiesFile splits at the first equals sign and trims key/value, without Java escapes/continuations. Only column-zero # comments and blank lines are ignored. PropertiesContainer overwrites repeated keys, parses signed Int32 integers and considers true/1/yes case-insensitively true; every other present boolean string is false. The JSON decoder already converts protected typed documents into validated candidates, and migration owns bounded background file reads and explicit commit.

## Goals / Non-Goals

**Goals:** Migrate actual older files through the existing end-to-end workflow without weakening JSON validation or silently changing property semantics.

**Non-Goals:** Java-properties compatibility, arbitrary encoding guessing, startup fallback/auto-import, applying unrecognized fields, Claim integration or copying old debug-only hardcoded credentials.

## Decisions

- Keep decode as strict JSON and add explicit SourceFormat/decode_with_format/decode_properties APIs. Reuse one 4 MiB/BOM input boundary and one typed Document-to-candidate conversion. Native source inspection defaults JSON; an overload captures the chosen format in the worker. No extension/content heuristic.
- Parse UTF-8 (optional BOM), CR/LF/CRLF logical lines, blank lines and column-zero # comments; split once at =, trim key/value and leave backslashes, inline # and later equals literal. Missing = or invalid UTF-8 is InvalidDocument. Empty/unknown keys are unused properties, matching the original effective behavior with an explicit notice. Empty files explicitly selected as properties produce original empty defaults.
- Borrow property keys/values from caller-owned bytes. Track last-definition-wins and the number of overwritten definitions; consume only mapped keys. Return count-only LegacyPropertyOverrides/IgnoredLegacyProperties notices, never key/value text. This retains original effective values without accepting silent loss. Consume excluded general.IntegrateWithClaimPlugin without a notice or behavior.
- Counts default zero; accept original signed-32-bit numeric syntax (including leading +), reject negative counts/overflow, bound controllers to 128 and projects to 4096 before allocating indexed groups. Required url/name/server keys must exist. Project server references must address an actual group; existing shared URL/duplicate/name/credential validation rejects the entire candidate.
- Build protected typed Server/Project values directly, avoiding secret-bearing JSON serialization. Username plus passwordBase64 is required when username exists; ignore orphan password keys only with an unused-property notice. Normalize interior ASCII space/tab in Base64 (which the original .NET decoder accepts); validate decoded UTF-8/credentials through the shared converter. No password/token logging, anonymous fallback or debug credential substitution. Unused borrowed values disappear with input ownership; newly owned secrets use zeroizing containers.
- Map refresh seconds (default 15), window-icon default true and unstable policy default true. Native sound/balloons remain false, update checks true and display-name preference false because the original properties loader never populated those switches. Preserve custom sound paths only as compatibility metadata/notices. Properties format has no consumed project token/cause/acknowledgement fields; unknown additions are reported, not guessed.
- Source format is a visible radio choice, default JSON. Disable format/path edits during inspection and commit; invalidate captured candidates on format/path edits. Preview ownership, secret counts/notices, preference choices and commit/shutdown behavior remain shared. Source preference values are shown before replacement is selected, because properties defaults differ from JSON defaults. Labels describe the selected source file format, not parser internals.

## Risks / Trade-offs

- Last-wins and permissive false values differ from strict JSON → document and regression-test these source-specific rules and expose repeated/unused counts before confirmation.
- Legacy defaults differ from newer JSON → construct explicit properties defaults before shared conversion; never infer enabled alerts from custom sound paths.
- Unknown properties may contain secrets → only count them, borrow input values and retain the existing explicit input/scratch-memory limits.

## Migration Plan

No settings schema or normal startup change. Add opt-in source format to existing inspection; both candidates use unchanged persistence policy. Rollback removes only the properties option/API without deleting source or imported settings/vault entries. Verify boundary/failure fixtures, actual keyboard/minimum-window interactions, native light/dark captures and the complete 100% production line/function/region/native macOS gate. Windows/live-controller evidence remains separate.
