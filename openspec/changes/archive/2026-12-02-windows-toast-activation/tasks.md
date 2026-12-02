## 1. Activation lifetime and UI admission

- [x] 1.1 Write failing tests for coalescing, idle callback admission, per-ticket retirement, service stop/drop and shutdown races; implement the payload-free signal and alert-service binding until they pass.
- [x] 1.2 Write failing desktop tests for hidden reveal, current-page/report/pending-work preservation, disabled-delivery clicks and same-iteration Quit; implement event-thread consumption until they pass.

## 2. Windows callbacks

- [x] 2.1 Write failing Windows operation/lifetime tests for registration before Show, bounded eviction, registration/show/retirement errors and teardown; implement native event-token leases and compile/lint the full Windows target.
- [x] 2.2 Run formatting, strict Clippy and full macOS/native suite with unchanged 100% production line/function/region coverage; review races, ownership and privacy, fix findings and commit the review/evidence document.
- [x] 2.5 Add and review an opt-in Windows interactive probe with live, retired and closed activation checks, an independent OS click witness, bounded waits and disposable cleanup.
- [x] 2.6 Reproduce the first-use Windows setting failure in regression tests. Initialize only after explicit Allow with an owned, silent, popup-suppressed notification and exact history cleanup. Verify the resulting permission with a disposable native identity and review the permission and cleanup boundaries.
- [x] 2.3 Execute actual Windows callback tests, native/full-coverage gates and a positive owned-toast click with shutdown/retirement controls; record exact revision and results without equating mocks with OS delivery. See the [native Windows acceptance record](../../../../docs/reviews/windows-native-acceptance.md).
- [x] 2.4 Sync/verify the completed alert delta, archive and commit only after actual required Windows gates pass; preserve pending macOS activation, relaunch and signing/platform work.
