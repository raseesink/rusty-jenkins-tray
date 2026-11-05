# Native desktop alerts review

## Scope

Reviewed opt-in defaults and old-document compatibility, atomic-save rollback, bounded payloads, filtered accepted-event integration, permission prompting/identity, queue generations, native error privacy and shutdown. Inspected the actual Settings page in a temporary native fixture window and retained `docs/screenshots/desktop-alerts.png`; the preview source was removed. The screenshot's granted state is injected fixture data.

## Findings and fixes

- Successful delivery could clear an overflow/failure warning before the UI displayed it. Reproduced with a failing regression; delivery warnings now remain until a subsequent failure replaces them or the user explicitly checks/requests permission.
- Commands were bounded but result updates used an unbounded channel. Replaced results with a 32-entry mailbox that retains the single permission-operation result, drops oldest delivery feedback under pressure and reports overflow. Verified a 1,000-result backlog stays bounded and management completion is preserved.
- XML escaping alone did not handle NUL or U+FFFE/U+FFFF. Added a failing regression and replace XML-forbidden/control characters before escaping; ordinary Unicode/emoji remain intact.
- Preference-only refresh detection now includes delivery changes while preserving the existing explicit unchanged-settings refresh/revision behavior, caught by the full desktop suite.
- Stale completed delivery results, worker closure and visible delivery errors/acknowledgement invalidation gained regression coverage.

## Evidence

Formatting, all-target/all-feature strict Clippy, targeted file/widget/worker/platform-call tests and a query-only signed macOS bundle test pass. The clean suite passes (197 test executions), including both real macOS window/tray smoke tests and signed-bundle query-only permission integration. Production coverage is 5241/5241 regions, 380/380 functions and 3578/3578 lines (100% each); branch coverage is not measured. Tests never request authorization from a valid macOS app bundle or send native macOS banners. Unbundled adapter calls exercise explicit unavailable-identity paths; injected workers verify granted/denied behavior. No project-source coverage exclusions were added; test-only worker fixtures follow the existing tests/support layout.

## Windows verification limit

A full Windows GNU cross-check was attempted but stopped in the existing aws-lc-sys crypto build because x86_64-w64-mingw32-gcc is absent on this Mac. A separate temporary crate compiled byte-for-byte copies of the alert module and Windows adapter, including its tests, against the real windows 0.62.2/winreg dependencies and installed Windows standard library. Only the domain event input was stubbed. This proves adapter API/type compatibility, not a full application build, linking, registry behavior, toast presentation or Windows runtime success. Configured Windows CI is still not execution evidence.

## Remaining runtime limits

The signed bundle can query authorization without prompting. Positive visible/audible delivery still requires user-granted OS permission and remains unverified here. OS acceptance does not guarantee presentation under Focus/settings. macOS permission dialogs may remain open after the five-second timeout. Windows registry registration uses the application's own current-user identity and does not implement click/relaunch activation. In-flight OS operations cannot be retracted; only queued delivery is invalidated.
