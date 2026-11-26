## Context

See proposal.md. `NativeRegistration` owns a toast, token and retirement ticket, but existing fake registrations bypass its actual lifetime code. Windows reports 33 missed alert regions and the portable handoff reports one additional missed region.

## Goals / Non-Goals

**Goals:** Exercise shipping event-token lifetime and failure handling, obtain actual platform coverage, and retain useful failure evidence.

**Non-Goals:** Changing callback semantics, weakening gates, toast presentation/click automation, publisher trust or notification relaunch.

## Decisions

- Parameterize the private native registration over a tiny event-source trait (add/remove). The real toast implements it directly. Use the same constructor and retirement code for real objects and injected failures instead of duplicating token logic in tests.
- Test actual `ToastNotification` add/remove without `Show`, application identity registration, network or sound. Invoke a separately retained typed delegate to verify admission before retirement and rejection afterward; this does not claim OS click dispatch.
- Test failure injection at add/remove, retirement before removal, and exactly one removal attempt even when removal fails and Drop follows.
- Run the invalid resolved-settings path case on every platform independently of the Unix symlink test.
- Export source coverage JSON/text alongside the strict report, and upload diagnostics on failure/success through the existing artifact step. Preserve gate exit status; missing report generation cannot turn a failed check green.

## Risks / Trade-offs

- A seam could hide native errors → exercise actual WinRT add/remove as well as injected failures.
- Output could accidentally include user data → coverage reports contain source/test paths and counters only; tests use owned fixtures.
- CI platform evidence takes time → keep this change and its dependent platform changes active until actual required gates pass.

## Migration Plan

No migration. Commit proposal, add regressions and capture red evidence where runnable, refactor, pass local/native coverage and Windows cross-checks, commit implementation, review/fix and commit. Submit the existing approved private verification branch, inspect terminal Windows/macOS results and artifacts, then archive this technical change only when its gates pass. Its empty spec delta requires no main-spec update. Keep parent toast-click and publisher acceptance open.

## Hosted follow-up

Run 42978901985 completed. The Windows desktop smokes and WinRT tests pass.
The coverage JSON reports two missing regions: the native registration
adapter's error propagation and duplicate-marker acceptance in the library
test binary's reveal path. LLVM summarizes each function from its best-covered
copy. The integration binary covers duplicate success, while the unit binary
covers metadata failure after a duplicate. The unit suite needs both outcomes. Keep the event-source test for failed native add, use
direct success mapping for the boxed registration, and explicitly test the
reveal path with repeated requests and with an unusable lock artifact after
settings resolution succeeds.
