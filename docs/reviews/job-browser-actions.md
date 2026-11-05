# Project and console browser actions review

## Scope

Reviewed destination construction, credential/origin/context handling, encoded job paths, raw versus acknowledged/stale status, missing build data, UI gestures and default-browser integration. Cross-checked original MainForm project/console and double-click actions and the upstream README.

## Findings and fixes

- Encoded slash separators could conceal dot traversal segments from the initial validator. Added failing regressions for mixed-case encoded slash/dot traversal, then inspect encoded separators before testing dot segments. URL output remains encoded, preserving valid feature%2Fmain and feature%252Fone branch names.
- Added widget regressions for healthy-project double-click and invalid-destination double-click emitting no browser request, supplementing explicit button, missing-build, single-click and acknowledged failure coverage.
- Enabled eframe links explicitly; default features are disabled, so emitting OpenUrl alone would otherwise not open a browser. Cargo.lock includes the framework's webbrowser dependency.

## Evidence

Destination and widget regression tests pass. Formatting and all-target/all-feature clippy pass. The full test suite and clean production coverage gate pass, including real macOS native smoke. Final production coverage is 4375/4375 regions, 312/312 functions and 2942/2942 lines (100% each); branch coverage is not measured. No project-source coverage exclusions are used.

## Limits

Tests capture actual egui OpenUrl output without launching a browser. The integration delegates to the platform default-browser handler; successful external launch, Jenkins login and page rendering are not asserted. Windows runtime remains unverified locally, and this cycle does not implement build triggering or native notifications.
