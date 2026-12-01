## Why

The original Jenkins Tray kept rolling local logs. Rusty Jenkins Tray retains persistent lifecycle and terminal service failures, but evidence that ordinary monitoring reads failed is lost when the process exits.

## What Changes

- Retain a fixed monitoring read failure observation in the existing local journal when an accepted current-revision report contains a failed read.
- Coalesce repeat failures and bound the work waiting for the background writer.
- Explain the persistent evidence and its limits in About and the diagnostics guide.

## Capabilities

### New Capabilities

### Modified Capabilities

- `startup-diagnostics` gains persistent evidence of accepted monitoring read failures.

## Impact

The change touches desktop report admission, the existing startup journal, About, and diagnostics documentation. The journal gains a fixed token. Existing journal contents remain readable by the new app.
