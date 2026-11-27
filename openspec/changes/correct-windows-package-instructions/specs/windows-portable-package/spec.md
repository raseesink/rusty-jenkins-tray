## ADDED Requirements

### Requirement: Document current Windows startup requirements

The README inside the portable ZIP and the packaging guide SHALL identify compatibility with a native graphics adapter supported by Wgpu and describe the static C runtime used in local Windows release builds. The packaged README SHALL describe the extract-and-run workflow and unsigned development status.

#### Scenario: A user extracts the development ZIP

- **WHEN** the user checks the bundled README for startup prerequisites
- **THEN** it describes the Wgpu graphics requirement and the local static-runtime build
