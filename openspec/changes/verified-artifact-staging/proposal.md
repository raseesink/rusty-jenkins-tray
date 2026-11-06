## Why

Signed metadata now authenticates the declared archive size and digest, but no code verifies archive bytes before delivery. A streaming verification/publication boundary is required before adding HTTP downloads and update actions.

## What Changes

- Accept an existing verified release and caller-provided reader, clock and cancellation token.
- Stream with a fixed 64 KiB buffer, consume no more than signed size plus one overflow-probe byte, and require exact length and SHA-256.
- Recheck signed publication/expiry bounds and cancellation before reads and final publication.
- Stage privately beside a caller-selected unused `.zip` destination; synchronize and publish complete verified bytes without replacing existing entries, and discard staging on failures.
- Add real signed-fixture, streaming, filesystem, cancellation/time and fault-injection regressions with full production coverage.

## Capabilities

### New Capabilities

- `verified-artifact-staging`: Bounded verification and non-replacing publication of authenticated release archive bytes.

### Modified Capabilities

None. Metadata verification keeps its offline contract; existing development packagers are unchanged.

## Impact

Release module plus an artifact submodule, tests and update documentation. Reuses SHA-256/tempfile dependencies. No HTTP client, publisher key, endpoint, extraction, installer or OS-signing integration is introduced. Cancellation is cooperative between reader/file operations; blocking-reader deadlines remain the later transport's responsibility.
