## Context

See proposal.md. `legacy_import::decode` provides protected candidates. Settings owns a synchronous ConfigStore, credential commands already run on workers, and the desktop publishes committed settings through settings_changed. Native vault APIs currently replace values without conditional insertion. Application sessions own one settings file, but different settings files can share canonical vault identities.

## Goals / Non-Goals

**Goals:** Complete original JSON migration through Settings with reviewable choices, preserved destination/source and accountable partial effects.

**Non-Goals:** Atomic commit across OS vault and JSON, forced secret replacement, automatic source discovery/import, properties format, granting OS notification permission, external hostile writers or Claim plugin support.

## Decisions

- Source is an explicit path field (native clipboard already supported), with Inspect and Cancel. A one-shot owned background task checks regular source-file metadata and reads at most MAX_BYTES+1 into a zeroizing buffer. Preview owns the decoded candidate, not raw bytes, and commit consumes that candidate rather than rereading changed source. Render controller labels/endpoints and project counts, total secret counts and text for every notice; never values/usernames/token/cause/sound paths.
- Import adds servers without replacing existing normalized endpoints. Overlap rejects before any secret writes. Preserve existing global preferences by default; an explicit checkbox imports refresh/update-check/native-alert preferences. A separate initially enabled checkbox chooses secret import. Existing vault entries are always retained, including opaque existing payloads; report kept counts. The UI explicitly states these rules and failure semantics before confirmation.
- Serialize all vault saves/deletes/conditional saves in-process. Native instances additionally use one fixed per-user OS-backed mutation gate across settings files; acquire failure is an explicit storage error. Hold the gate over existence check and write, preventing cooperating save/import races. Use the existing InstanceGuard primitive; old/noncooperating binaries/external vault writers are outside the guarantee. Never remove gate files to bypass ownership.
- Commit service reopens the captured settings target and compares its configuration with the preview snapshot, constructs a merged validated candidate, conditionally saves secrets in deterministic order, then checks the target again and publishes JSON through ConfigStore. Existing entries are skipped, not deleted or replaced. Save/inspection failure stops the operation; settings are not published, successful prior secret writes remain in the vault. Return fixed stage plus confirmed saved/kept counts; a failed vault call may have an uncertain effect. Retry preserves whatever now exists. No rollback deletes someone else's credentials.
- While commit runs, suspend the UI-owned ConfigStore's writes and show the import progress screen; normal Settings controls and return-to-monitor navigation are unavailable. Successful worker completion returns the new ConfigStore; publish through existing settings_changed on tick (including when Settings is not visible). Failure unlocks the unchanged store only for known ordinary failures; panic/unknown outcome leaves edits suspended and requires restart to reload authoritative state. Preview is discarded on cancel/navigation/hide/quit, while accepted commits remain owned until joined. Shutdown continues rendering and waits for import completion.
- Attach a cloned native vault through existing native service preparation. Tests inject mock vaults/backend failures and isolated settings/source paths. Source reading and commit have no network or OS notification permission effects; subsequent normal monitoring starts only after configuration publication.

## Risks / Trade-offs

- Cross-store failures leave saved but unmonitored secrets → disclose before confirmation, report progress and preserve entries for retry/manual credential controls. Do not claim all-or-nothing vault semantics.
- Native authorization or filesystem operations can wait on OS behavior → background thread preserves rendering; accepted writes finish before shutdown. No force termination.
- Existing endpoints require reconciliation → reject the whole import instead of silently dropping source selections or overwriting user choices.
- External file/vault writers can race outside cooperating locks → compare settings snapshots and document the coordination boundary; uncertain worker outcomes lock edits until restart.

## Migration Plan

No startup/schema migration. Ship explicit Settings controls and documentation. Rollback removes new entry points without changing source files or deleting persisted Rust settings/vault values. Verify actual widgets at minimum size and the full 100% production coverage/native macOS smoke gate; Windows runtime remains a separate evidence requirement.
