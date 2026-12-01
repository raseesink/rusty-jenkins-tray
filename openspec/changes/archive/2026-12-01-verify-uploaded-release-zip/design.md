## Context

The scripts already inspect the draft through `gh release view --json isDraft,assets`. The GitHub REST asset representation includes an integer byte size and a `sha256:<hex>` digest. GitHub CLI 2.106.0 exports both fields from the same response as the asset name and upload state. [GitHub REST documentation](https://docs.github.com/en/rest/releases/assets#list-release-assets) · [GitHub CLI source](https://github.com/cli/cli/blob/v2.106.0/pkg/cmd/release/shared/fetch.go#L67-L111)

## Goals / Non-Goals

Bind the newly attached ZIP to the local package. Each platform can verify its own bytes. The other platform's attachment continues to be checked by exact name and upload state.

## Decisions

- Fingerprint the ZIP when packaging completes, using Python's standard library on macOS and PowerShell's built-in file commands on Windows. The reference survives changes to the ZIP during upload.
- Use the existing post-upload draft observation for both attachment eligibility and the fingerprint comparison. One observation supplies all related fields, with no additional GitHub endpoint or download.
- Fail closed when the local fingerprint cannot be computed or the remote metadata cannot be verified. Leave the ZIP and draft available for operator inspection.

## Risks / Trade-offs

- An older CLI or a server that omits a digest will stop the release after upload. Document the required CLI capability and the recovery steps.
- GitHub draft checks are point-in-time. Operators run the platform scripts in sequence and keep the draft stable during this procedure.
