## ADDED Requirements

### Requirement: Verify the saved package publisher on request

About SHALL offer a separate publisher check for the saved archive when the running build has a valid independent pin for its operating system. Unconfigured or invalid pins SHALL prevent the action. The check SHALL capture the saved release and path, revalidate the exact bytes in private preparation and run the native publisher policy against that same prepared package. The worker SHALL clean up its private tree before reporting a point-in-time verdict. The verdict SHALL be separate from structural inspection and SHALL neither launch nor install the app.

#### Scenario: Check a saved update against its pinned publisher

- **WHEN** a user explicitly checks the publisher of a saved archive in a configured build
- **THEN** About reports the captured package's publisher verdict, leaving the saved ZIP available

#### Scenario: Refuse an untrusted or replaced package

- **WHEN** a saved archive changes, its signed metadata expires, or the OS rejects its publisher
- **THEN** no publisher success is reported and the saved path is left in place

### Requirement: Manage publisher work with the other archive operations

The publisher check SHALL share the existing archive work slot and use its existing cancellation and shutdown ownership. About Back, Hide and monitoring cancellation SHALL preserve accepted publisher work. Quit SHALL cancel and join it and suppress late UI outcomes. Starting a new download SHALL clear the old verdict. Errors SHALL use fixed categories without paths, key material or tool output.

#### Scenario: Quit during a native publisher check

- **WHEN** Quit is requested while the native check is active
- **THEN** the worker receives cancellation and the desktop waits for cleanup without presenting late success
