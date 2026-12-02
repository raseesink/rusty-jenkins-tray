## Context

See proposal.md. AlertService owns one bounded delivery worker; Desktop drains tray actions before polling alerts. Windows currently creates a ToastNotification, shows it and drops the local reference without registering Activated. The existing AlertOperations boundary supports exact operation/failure tests. The macOS adapter is unchanged: its current response-future ownership is unsuitable for cancellable long-lived observation without further work. The evaluated usernotifications-rs 0.4.0 binding requires macOS 12, while the current bundle declares 11; user-notify 0.4.2 has an unconditional delegate Drop panic in its published source. Neither is adopted by this change.

## Goals / Non-Goals

**Goals:** Implement Windows in-session clicks with bounded ownership, fast callback return and safe UI-thread admission. Preserve all existing platform behavior and permission controls.

**Non-Goals:** Claiming macOS activation, changing its deployment target, registering relaunch protocols/COM handlers, project-specific navigation, browser/build actions or treating synthetic callbacks as positive OS click evidence.

## Decisions

- Use a fixed coalescing atomic Open signal per AlertService. Backend setup receives a clone of its handle before the worker starts. Requests contain no payload. The desktop consumes the signal after tray/close handling and normal alert polling, using existing Action::Open only if not quitting. Service stop/drop atomically closes and discards the signal; delivery invalidation alone does not invalidate an explicit click on an already-delivered OS alert.
- Issue a per-registration ticket whose admission and retirement share a guard. Retired tickets cannot request new reveals. Closing the service also rejects every outstanding ticket. An activation accepted before ticket retirement remains an explicit queued Open intent, but service shutdown suppresses it. Callbacks try the guard once and hold it through the atomic Open write. They perform no filesystem, network, UI or blocking queue work. The worker may wait for that short critical section before completing retirement.
- Register Windows TypedEventHandler before Show. Retain its ToastNotification and event token in an owned lease; retire the ticket before removing Activated. Retain at most 32 leases, retiring the oldest before admitting another. Retirement failures are explicit send failures; Drop makes a best-effort one-time removal with the ticket already closed. Failed registration/show cannot leave an actionable owned lease.
- Extend the existing Windows operation seam for fake leases and exact registration-before-show/failure/eviction tests. Add the windows Foundation feature for the typed event API, without changing crate versions. Keep native event tokens behind the adapter.
- Windows 11 can return `0x80070490` (`ERROR_NOT_FOUND`) from `ToastNotifier.Setting` after current-user registration and before the first toast submission. A disposable diagnostic reproduced this with and without a matching Start shortcut. A silent submission with its popup suppressed initialized the setting in both cases. Treat this HRESULT from the setting query as Not determined during read-only checks. On explicit Allow, submit a fixed silent, popup-suppressed notification for the application's own registered identity with a reserved tag and group. Remove only that tagged entry and query the setting again. Preserve reported denial and other native failures. No Start shortcut or activator is needed for initialization.
- Implement portable callback/desktop tests with actual event/permission handshakes, including idle delivery, coalescing, stop/drop, delayed in-flight shutdown and same-frame Quit. Run full macOS/native 100% coverage and full Windows source checks. Keep the change active until actual Windows callback/native/full-coverage gates and positive click evidence pass.

## Risks / Trade-offs

- OS retains a callback after removal fails → retire its ticket first so it cannot act; retain the explicit error and never retry or replay a toast.
- Delivered notification outlives the 32-registration window → its retired in-process callback does not act; cross-session/history relaunch is separate work.
- Callback races Quit → one atomic closed state prevents post-stop admission and Desktop respects terminal action priority.
- Tests mistaken for visible OS behavior → retain exact scope; source checking and synthetic event invocation do not establish native presentation or click delivery.

## Migration Plan

No settings migration. Commit planning, fail portable/Windows operation regressions, implement, commit, run/review/fix and commit. Sync/archive only after prescribed actual Windows gates; preserve the separately pending macOS compatibility decision and cross-session relaunch scope.

## Interactive verification

Use a Windows-only ignored test with a generated current-user notification
identity and fixed silent messages. Register an independent observer on the
same toast so the native click must be observed for positive and negative
controls. Use the real WinRT registration adapter and show the toast through
its notifier. For each of three owned notifications, check the live
registration, a removed registration and a closed owning activation handle.
Bound each wait and remove owned notification resources and the generated
registration on scope exit. Keep the test separate from ordinary CI and keep
platform acceptance open until the test actually receives those clicks.
