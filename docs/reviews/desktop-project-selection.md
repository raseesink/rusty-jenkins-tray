# Desktop project selection review

Reviewed implementation `c366677` against all four desktop project requirements and cooperative discovery cancellation. Inspected resource/read bounds, generation cancellation and publication races, current-controller/revision acceptance, native vault identity, worker ownership, saved-missing choices, filter-scoped bulk selection, persistence-before-monitoring and cooperative exit. Inspected the real fixture-window viewport retained in `docs/screenshots/project-picker.png`.

Found and fixed an accessibility/layout defect: at the supported 640×420 minimum window size, project choices fell below the viewport and could not be reached. A failing actual-widget regression reproduced this. Settings content now scrolls beneath the fixed Back to monitor control, with project rows sharing the page scroll area. The regression scrolls a checkbox into view, verifies its visible bounds, clicks it and confirms that monitoring choices were persisted and published.

Extended the real HTTP/source test with an injected secure-store failure. The source returns the typed credential-unavailable result instead of retrying anonymously; the backend message is not exposed. Existing authenticated and anonymous header assertions remain exact.

Validation: 116 default tests plus the explicitly invoked macOS native executable/window/tray smoke pass. Clean combined shipping-source coverage is 3084/3084 regions, 229/229 functions and 2109/2109 lines (100% each), without source exclusions. Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Branch coverage, Windows runtime and live Jenkins remain unverified.

Next priority is credential editing and explicit credential cleanup from Settings, including durable endpoint/removal operations across the file and secure store. Users can now configure anonymous controllers and projects without editing JSON, but authenticated setup still lacks its desktop controls. Native notifications/sounds and preferences, fuller job details/actions, startup/update handling, migration, Windows runtime proof and signed packaging remain part of the overall goal.
