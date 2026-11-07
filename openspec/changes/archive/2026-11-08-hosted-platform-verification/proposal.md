## Why

Authenticated access reveals that the configured hosted jobs have actually failed: macOS at a narrow timeout assertion, and Windows during native window creation. Local green checks and configured workflows do not establish hosted platform support.

## What Changes

- Replace the timeout fixture's competing 150 ms response/140 ms assertion with an owned held-response handshake, retaining uncertain-outcome, bounded completion and no-replay guarantees.
- Add an explicitly invoked, isolated renderer probe to CI failure diagnostics so the underlying Windows initialization failure is observable without changing shipping error redaction or skipping native checks.
- Run current commits on a dedicated verification branch, retain exact job/revision evidence, and diagnose/fix evidenced hosted failures without relaxing quality/coverage thresholds.

## Capabilities

### New Capabilities

None. This is test/CI verification of existing behavior; `skip_specs: true` is deliberate.

### Modified Capabilities

None. Native tray/desktop, request timeout/no-replay and publisher contracts remain unchanged.

## Impact

HTTP fixture ownership/synchronization, an opt-in test executable and workflow diagnostics/evidence documentation. No settings, credentials, trust-store changes, public release publication or merge into the default branch. Any production renderer change discovered necessary must be separately specified before implementation.
