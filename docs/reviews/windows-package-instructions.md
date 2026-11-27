# Windows portable package instructions

The extracted README and the packaging guide now describe the Wgpu graphics
requirement and local static-CRT release build. The first generated-ZIP test
failed on the obsolete graphics instructions. It now checks the distributed
text alongside the existing exact-entry, executable-byte, digest and
reproducibility checks.

Review checked the bundled instructions against normal startup and the tray
menu. A regression now verifies the default roaming settings path and the
actual **Open** and **Quit** action names. The release and verifier fixtures
passed on macOS with PowerShell. Earlier Windows runtime and extracted-package
evidence remains documented with the tested revision.

The macOS gate passed 593 test executions, including native smoke. Production
coverage was 100% across 9,763 lines, 1,036 functions and 14,875 regions.
Formatting, strict Clippy and Windows GNU source checks passed.
