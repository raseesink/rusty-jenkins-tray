## MODIFIED Requirements

### Requirement: Gate Windows artifact upload on extracted smoke
The local Windows release procedure SHALL build the actual release x64 app with static CRT, package it, extract the ZIP in an isolated directory, compare extracted executable bytes against the built input and its manifest digest, and run fixture-only native window/tray smoke from an unrelated directory with a timeout. It SHALL upload the package to the GitHub Release only after successful verification and retain smoke captures locally for diagnosis. Documentation SHALL distinguish the configured procedure from observed Windows execution and explain extraction/startup, standard settings location, unsigned development status and remaining installer/signing/runtime validation.

#### Scenario: Extracted app fails its smoke
- **WHEN** the Windows smoke times out, exits unsuccessfully or fails byte/digest verification
- **THEN** the release procedure fails before uploading the portable package and the release is left unchanged
