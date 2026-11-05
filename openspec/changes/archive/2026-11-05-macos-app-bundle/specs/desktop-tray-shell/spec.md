## MODIFIED Requirements

### Requirement: Shut down and verify native integration
Quit SHALL request cooperative worker stop, keep the event thread responsive while a current read finishes, then close the window and release native tray resources. The project SHALL provide automated UI/lifecycle tests and a native smoke mode that creates a real window/tray, updates status, hides/reopens and exits without accessing user credentials or settings. Smoke mode SHALL accept an explicit output directory and an optional expected macOS bundle-identity requirement, fail when that requirement is unmet, and create its capture directory before launch. Ordinary startup SHALL remain available without requiring a bundle. Production-source coverage SHALL include the executable and native adapter.

#### Scenario: Quit during a read
- **WHEN** quit is requested while a job read is active
- **THEN** no new work starts and the event loop remains responsive until the worker can be joined
