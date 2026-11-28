## Why

Current Windows source checks leave native desktop behavior and strict coverage unverified. Windows tests, fixture smoke and package verification are available as separate commands, so a release artifact does not carry one reproducible record of the local quality gate.

## What Changes

- Add a Windows PowerShell command for the quality, native fixture, coverage and extracted-package gates.
- Retain evidence from a fresh local run with its exact Git commit.
- Keep publishing and manual toast interaction independent.

## Capabilities

### New Capabilities

- `local-windows-acceptance` covers running and recording the local Windows gate.

### Modified Capabilities

None.

## Impact

Windows developers gain one local command. The existing release scripts and package verifier retain their roles.
