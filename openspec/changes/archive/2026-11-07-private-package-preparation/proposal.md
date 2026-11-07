## Why

Package inspection now proves structure and identity, but native publisher verification and installation still need a concrete owned app tree. Preparation must not reopen an externally mutable saved archive or expose partially extracted output as ready.

## What Changes

- Add an offline prepared-package owner for macOS app and Windows portable trees, with a read-only path/summary and cleanup on Drop.
- Stream output from the existing private signed snapshot alongside the existing entry validation; return ownership only after complete validation and final control checks.
- Create only new files/directories beneath private storage, omit AppleDouble metadata, synchronize files and normalize permissions without privileged bits.
- Exercise cancellation, expiry, invalid packages, storage failures and actual generated macOS app signature/runtime preservation.

## Capabilities

### New Capabilities

- `private-package-preparation`: owned temporary extraction for later native verification and update delivery.

### Modified Capabilities

None. Inspection-only calls continue to extract nothing; downloads still report byte publication only.

## Impact

Shared inspection entry sink, private preparation API/storage adapter, producer fixtures and documentation. No new dependencies, destination replacement, automatic download, native publisher approval, installation or launch is introduced.
