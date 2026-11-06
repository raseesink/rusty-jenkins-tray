# Login-launch controls review

Reviewed generated target identity, ownership recognition, bounded native storage, mutation serialization, worker lifetime, Settings confirmation and native construction against the OpenSpec change and original installer startup behavior.

## Reproduced findings

1. Removing a Windows extended path prefix could reinterpret components ending in dots/spaces or naming DOS devices. The namespace regression failed for `Apps.` before correction. Those aliases, leading/trailing ASCII spaces and reserved device stems are now rejected before rendering; ordinary drive/UNC paths and supported Unicode continue to round-trip. This follows [Microsoft's naming constraints](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file).
2. macOS target validation accepted FFFE/FFFF, which are valid Rust string scalars but forbidden in XML 1.0. The new regression reproduced acceptance before correction. Both are now rejected before plist generation, consistent with [the XML character grammar](https://www.w3.org/TR/xml/#charsets).

Both fixes have explicit delta scenarios and design notes. The final inspected UI is unchanged by these validation corrections. No unresolved production findings remain within this cycle.

## Evidence

- Portable target/storage tests first failed for missing APIs. The provisional worker skeleton was discarded before its worker-stage behavior tests; those tests failed for missing worker APIs, and panel tests failed for its missing module before implementation.
- Target tests cover exact macOS XML and Windows direct command generation, all XML entities, Unicode, UNC/extended prefixes, exact 260-unit limit, reserved settings/unsafe paths, malformed templates and strict round-trip ownership. Foreign text is never adopted as an editable registration.
- Actual temporary-file tests verify read-only inspection, complete enable/disable, no foreign/stale overwrite, symlink/directory/size/UTF-8/read-only rejection, shared ownership contention and failed write/readback handling. A bounded reader fixture exercises growth and transport/read errors without weakening native limits.
- Native `plutil` parses the generated LaunchAgent and verifies its label, five exact program arguments, RunAtLoad, Aqua restriction and absent KeepAlive. No launchctl bootstrap or real user login file was used.
- Worker/widget/session tests cover one-command admission, explicit Check/Enable/Disable/Replace, captured old identity, stale/foreign state, errors/panics, cancellation of undispatched prompts, accepted mutations through hide/navigation/Quit, responsive joining and no Jenkins refresh. Unavailable contexts remain explicit without blocking monitoring or Quit.
- `docs/screenshots/login-launch-settings.png` is the actual native settings component with an in-memory fixture backend. Temporary preview source was removed. Smoke skips the registration service entirely.
- Exact module copies, including the Windows registry adapter, and disposable native registry/context tests compile and pass strict Clippy for x86_64-pc-windows-gnu against real dependencies in a minimal isolated checker. The checker supplies the same Windows bundle constants/None identity and includes the production ownership module. This is module/test compilation, not full-application or Windows runtime proof.

Final clean coverage/suite totals are recorded in `docs/validation.md`. No source exclusions or branch-coverage claims are used. Actual macOS/Windows login-session execution, Windows registry/runtime behavior, native startup permission overrides and public release delivery remain unverified locally. Configured storage state is deliberately distinguished from those outcomes.
