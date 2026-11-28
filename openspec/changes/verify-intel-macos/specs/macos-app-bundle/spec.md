## ADDED Requirements

### Requirement: Exercise the Intel macOS build

The project SHALL provide an explicit Intel macOS coverage gate. It SHALL execute tests for the x86_64-apple-darwin target, including the native desktop and signed development bundle smoke, and enforce full production line, function and region coverage. The Intel gate SHALL keep its build and report artifacts separate from the default gate. Evidence collected using Rosetta SHALL identify the translated environment.

#### Scenario: Run the Intel gate on an Apple silicon Mac

- **WHEN** the Intel gate is run with the pinned Rust target and Rosetta available
- **THEN** it executes the x86_64 tests and native smoke fixtures and writes separate Intel coverage reports
