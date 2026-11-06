## Context

See proposal.md. Background launch and per-settings ownership are implemented. The original WiX installer creates a per-user Startup shortcut. Native settings currently host alert controls; native service preparation has a resolved configuration target and fixture-only smoke path. Existing `winreg`, `atomicwrites`, serde and standard file locking suffice.

## Goals / Non-Goals

**Goals:** Explicit, reversible per-user registration and conservative replacement, preserving exact captured executable/configuration identity and responsive shutdown.

**Non-Goals:** Automatic enablement, global/all-user startup, immediate service bootstrap, OS policy bypass, changing the macOS 11 baseline or claiming real login/Windows execution from fixtures.

## Decisions

- Represent target and generated registration portably for both platforms. macOS uses one deterministic XML plist with escaped argument strings, RunAtLoad and Aqua session restriction; Windows uses quoted direct executable arguments, never cmd.exe, and enforces the documented 260-character command limit in UTF-16. Reject path controls, dot traversal, reserved settings suffix and Windows quote/percent/device ambiguities. Normalize extended Windows drive/UNC prefixes before rendering, rejecting components with leading/trailing ASCII spaces, trailing dots or reserved DOS device names to avoid namespace reinterpretation. Reject XML-forbidden FFFE/FFFF in macOS paths before plist generation.
- Require the expected macOS bundle identifier and Contents/MacOS executable layout in native construction. Loose development executables get an explicit unavailable panel. Preserve the runtime's resolved --config. Native construction is read-only and registration inspection is user-triggered.
- Recognize prior registrations only through exact round-trip parsing of this application's deterministic generated format. Distinguish other recognized targets from foreign text; only recognized other targets can be replaced after confirmation. Avoid adopting arbitrary hand-edited files or startup commands.
- Use a storage trait for read/write and a common compare-and-exchange backend. Serialize mutations using a dedicated shared ownership gate under the application's OS configuration folder, then compare the cached inspected payload, mutate and read back. This protects cooperating sessions with different settings; noncooperating external races cannot be made transactional by these OS stores and remain outside that guarantee.
- macOS uses the user Library/LaunchAgents entry, bounds reads and atomically replaces a regular file without following symlinks. Windows uses one HKCU Run value, with disposable registry paths in tests. No launchctl bootstrap/unload or process termination is needed: changes target future login, with no KeepAlive restart.
- A one-command worker captures backend/target/expected value, catches panics and publishes completion by joining only after finished. The panel owns cached inspection and replacement confirmation. Poll while hidden, discard only undispatched confirmation on navigation/hide/Quit, and include accepted work in responsive shutdown. Mutation does not change Jenkins configuration or refresh monitoring.
- Actual file/registry, pure round-trip, delayed-worker and widget tests precede implementation. Native fixture previews exercise the real settings panel without live registration. Keep all production lines/functions/regions covered; record Windows compile/runtime and actual-login limitations separately.

## Risks / Trade-offs

- OS policy may disable a present registration → label configured state honestly and direct users to OS startup settings if needed.
- Moved/previous install → inspect recognized identity and require deliberate replacement; never overwrite foreign content.
- Ambiguous/long Windows path → explicit unsupported-target error, preserving monitoring and existing registration.
- External edit after inspection → compare complete bytes under cooperating gate; conflicts require Check rather than replay.
- macOS per-user LaunchAgents preserve the baseline but can be blocked by current OS controls → no permission or actual-login claim from file writes.

## Migration Plan

No settings schema migration. First explicit enable creates only the application's per-user entry and mutation gate. Explicit Disable removes the matching entry without stopping the current process. Existing installations are initially unchecked, not silently registered. The next cycle can cover diagnostics/about or remaining operational parity after this feature is verified.
