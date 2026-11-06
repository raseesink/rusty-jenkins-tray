# Desktop legacy import review

## Scope and TDD evidence

Settings now provides an explicit source-path, Inspect, scrollable preview and
Confirm import workflow for original JSON `jenkins.configuration` files. Existing
endpoints reject the whole import; unrelated server selections and activity filters
stay intact. Preference replacement defaults off; secret import is a separate
choice. Source files and existing vault payloads are preserved.

Initial conditional-vault regression failed before implementation with Unavailable
(`/private/tmp/rjt-ui-import-red.log`). Fixture tests now cover additive persistence,
choices, existing opaque entries, malformed/inconsistent candidates, bounds, stale
settings, partial vault failures, actual atomic-save failure and redacted feedback.

## Review findings and corrections

1. Conditional vault writes must coordinate with ordinary save/delete operations,
   including sessions using different settings targets. All native mutations use
   one fixed per-user OS gate plus in-process serialization. Cross-process fixture
   tests verify contention and reuse after release without deleting gate artifacts.
   An explicit controlled-host constructor tests the same behavior without real
   user credentials. External/older writers that ignore the gate remain outside
   this guarantee.
2. Rust fields drop in declaration order. Put the OS guard before the local mutex
   so it unlocks before a local waiter can acquire the mutex and observe spurious
   native contention. Concurrent fixture writer stress tests exercise this order;
   the original ordering did not reliably fail the stress test, so the correction
   also relies on review of the language's drop semantics.
3. Editing the source-path field left the old preview confirmable. A focused
   keyboard/text widget regression fails with invalidation removed and passes with
   it restored (`/private/tmp/rjt-ui-import-source-focused-red.log`). Edits now drop
   the old candidate and its protected values. External source changes after a
   completed preview still do not alter the captured candidate.
4. Import is a dedicated Settings flow. Hide unrelated alert/login management
   controls during import and widen the source field. A widget regression rejects
   those unrelated controls; actual native fixture captures were inspected in
   both themes and retained in `docs/screenshots/legacy-import-light.png` and
   `legacy-import-dark.png`. Fixtures inspect only temporary data and never confirm
   a native vault write.
5. Freeze the UI-owned store during commit, including public mutation APIs, rather
   than relying only on disabled buttons. Ordinary errors reload current settings
   before edits resume; panic or failed recovery leaves writes suspended until
   restart. Controlled workers verify duplicate admission, discard after cancel,
   panic, hidden success, Drop ownership and quit waiting for accepted work.
6. The existing update shutdown test joined/discarded a late result before ticking,
   leaving its stopped-result policy dependent on unrelated thread timing. It now
   deterministically waits for the specific worker and consumes the late result
   through the normal tick path before joining, verifying stopped state persists.

## Validation and limits

Real widget tests verify keyboard confirmation and all compatibility notices at
640x420 points in both themes, with no username/password/token/cause/sound path in
preview text. Fixture persistence verifies the saved configuration reloads and
contains no imported secrets. Explicit source I/O faults use the same erased
reader boundary as ordinary reads; temporary filesystem permissions verify real
open/publication failures. No production-source coverage exclusions are added.

Formatting and strict all-target/all-feature clippy pass. The final full coverage
and native macOS smoke gate passes: 11,496 regions, 801 functions and 7,582 lines,
all 100%, without production-source exclusions. The authoritative run is
`/private/tmp/rjt-ui-import-frozen-coverage.log`.
This establishes local macOS fixture behavior. Real Windows native runtime/vault
and user-file migration, live Jenkins, positive OS alerts/login sessions and public
release signing/distribution remain unverified. Native authorization/filesystem
waits follow OS behavior; rendering remains responsive but shutdown does not force
terminate an accepted write. Multi-store atomicity is not claimed: confirmed saves
remain for retry, and a failed OS call may itself have an uncertain effect.
