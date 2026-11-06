## 1. Cancellation request boundary

- [x] 1.1 Write failing loopback tests for exact controller endpoint, positive signed-64-bit IDs, invalid-ID no-network behavior, token/anonymous crumb sessions and disabled crumb issuer; verify they fail for the missing API.
- [x] 1.2 Implement queue cancellation using existing one-shot action preparation and dedicated invalid-ID failure; verify boundary/auth tests pass.
- [x] 1.3 Verify only 204 succeeds, 404 and redirects remain failures, preparation errors prevent POST, and dropped/timed-out POST is uncertain without replay using real loopback tests.

## 2. Integration and review

- [x] 2.1 Update client documentation and roadmap with the transport contract and desktop follow-up; verify docs match tests and retain live-controller/Windows limitations.
- [x] 2.2 Run formatting, strict Clippy, full suite and clean production coverage with 100% lines/functions/regions and no source exclusions; record results.
- [x] 2.3 Review identity construction, acknowledgement and inherited request policy, fix any findings with regression tests, and record review evidence before sync/archive.
