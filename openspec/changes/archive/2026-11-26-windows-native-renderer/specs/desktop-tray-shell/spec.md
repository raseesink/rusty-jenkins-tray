## ADDED Requirements

### Requirement: Render Windows without a modern OpenGL driver
Windows foreground, background and native smoke launches SHALL render through a native graphics backend that does not require an OpenGL 2.0+ driver. Normal and fixture launches SHALL use the same platform renderer policy. Existing native tray animation, light/dark captures, hide/reopen and clean shutdown verification SHALL remain required. Renderer initialization failure SHALL remain explicit and redacted in ordinary application output and SHALL NOT leave a hidden monitoring process. The isolated opt-in diagnostic probe SHALL exercise the same platform renderer policy without loading user settings or credentials.

#### Scenario: Windows has no modern OpenGL driver
- **WHEN** Windows provides a supported native graphics adapter but lacks an OpenGL 2.0+ driver
- **THEN** the foreground and background application can initialize, render and exercise its native tray/window lifecycle without installing an OpenGL driver

#### Scenario: Native graphics cannot initialize
- **WHEN** no usable native graphics adapter can initialize
- **THEN** startup fails with a redacted window error and owned monitoring resources are stopped without leaving a hidden process

#### Scenario: Diagnostic matches shipping renderer
- **WHEN** the isolated native initialization probe is explicitly requested on either supported platform
- **THEN** it uses that platform's shipping renderer policy while accessing no user settings, credentials or controllers
