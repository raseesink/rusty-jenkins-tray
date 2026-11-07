## Context

See proposal.md. The offline inspector already owns a verified temporary ZIP and validates all entry paths/types/bodies plus platform identity. It currently discards that snapshot after returning a summary. InspectionStorage provides trusted test/host I/O boundaries. Native macOS smoke already creates, signs and archives the real app and verifies extracted runtime behavior.

## Goals / Non-Goals

**Goals:** Produce a concrete owned app tree while retaining the exact existing validation and source/snapshot ownership model.

**Non-Goals:** Public installation paths, installed-app replacement, publisher-policy decisions, automatic networking or a new desktop action.

## Decisions

- Share an internal private snapshot owner and a streaming entry sink. Inspection uses a no-op sink; preparation writes into a new payload directory during the same validated entry pass. Partial output remains private and is returned only after complete validation. This avoids a second parser/pass or reopening saved user bytes.
- PreparedPackage owns TempDir plus read-only path/summary, is not Clone, and exposes no persist/install operation. Its retained private archive/payload are removed on Drop. Native verification will consume this object in a later cycle.
- Use only create-new files and create-directory operations. Track directories created by the extractor so explicit/implicit parents share the same private tree without accepting foreign preexisting entries. Omit __MACOSX AppleDouble data after inspection.
- Stream with the existing fixed buffer/control checks. Synchronize each file and normalize Unix regular files to 0644 or 0755; archive setuid/setgid/sticky bits are not inherited. Windows does not claim Unix modes. No dependency or archive library extraction shortcut is added.
- A trusted PreparationStorage boundary controls create/write/permission/sync operations. Integration faults exercise the shipping pipeline, like InspectionStorage. Metadata cannot choose either adapter; custom adapters must preserve private, new-only storage semantics.
- Declare the reader after the extractor so unwind drops it first; declare the active output file before TempDir ownership so both normal error and panic cleanup close handles before removing storage, including on Windows.

## Risks / Trade-offs

- Late identity failure after writes → no owner escapes until final validation; automatic cleanup removes partial private data.
- Parser/extractor disagreement → use one entry stream and one path validator, with no second ZIP interpretation.
- Handle prevents Windows cleanup → explicit ownership/drop order and fault/unwind tests; actual Windows execution remains open.
- Host storage tampering → private native storage is the default; custom adapters are trusted application code, not downloaded input. This is ordinary temporary ownership, not a hostile same-user filesystem guarantee.

## Migration Plan

No settings or desktop migration. Existing inspection behavior is preserved. Add preparation API and actual producer/native tests; native publisher verification and explicit installation remain follow-up work.
