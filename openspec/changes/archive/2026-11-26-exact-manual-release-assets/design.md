## Context

The manual release scripts use native Bash and PowerShell entry points and already query draft state with GitHub CLI. The first-release checklist expects two downloads for the same tag. The scripts currently check the owner asset by exact name before building, then check both platforms by prefix when publishing.

## Goals / Non-Goals

- Apply the same draft-content rules in both scripts using the version from Cargo metadata.
- Preserve either sequential upload order and the existing native package gates.
- Keep the existing operator-run GitHub Release workflow.

## Decisions

- Classify the asset list at each transition. Before building or uploading, accept a missing draft, an empty draft, or a draft containing only the exact other platform download. After upload, require the own download and at most one supported other-platform download. Compare names case-sensitively, including the version and ZIP extension.
- macOS accepts Windows x64 as its counterpart. Windows accepts one macOS ZIP for arm64 or x86_64. These cover the platforms supported by the packaging commands.
- Use the same state scenarios to exercise both complete scripts with fixture commands. Keep the macOS production package smoke and the native Windows package smoke as separate acceptance evidence.
- Keep the workflow sequential. The recheck detects draft changes during the build. GitHub CLI does not make viewing, uploading, and publishing one transaction, so operators should wait for one script to finish before starting the other.
