## ADDED Requirements

### Requirement: Verify the macOS development bundle tray preview

The project SHALL provide a native macOS test of background tray preview in
an identity-checked development bundle. The test SHALL verify the preview
outlives the fixture smoke deadline, keeps the native viewport offscreen, and
leaves its isolated working directory untouched. The project SHALL document
how to check the menu-bar animation, window reveal, and clean quit interactively.

#### Scenario: Run the bundled preview from a disposable directory
- **WHEN** an ad-hoc signed development bundle starts with `--preview-tray --background --require-bundle` on a native macOS desktop
- **THEN** the preview is still running beyond the fixture smoke deadline
- **AND** WindowServer reports its viewport offscreen before any reveal action
- **AND** it has created no files in the disposable working directory
