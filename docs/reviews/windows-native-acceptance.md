# Native Windows acceptance

Tested commit `943c0c3c1bee809aec710a3c9c37091cb8097482` on December 2, 2026, in an active Windows 11 Pro 25H2 desktop session, build 26200.9974. The clean checkout used the locked `x86_64-pc-windows-msvc` target.

The full `windows-943c0c3-interactive` run passed formatting, strict all-target and all-feature Clippy, and the instrumented test suite. All four native desktop smoke tests passed, including foreground and background tray lifecycle, duplicate foreground launch, and the redacted startup error dialog. Native credential and WAV playback smoke tests also passed.

| Production coverage | Covered / total |
| --- | ---: |
| Lines | 12,059 / 12,059 |
| Functions | 1,288 / 1,288 |
| Regions | 18,377 / 18,377 |

The static-CRT release build, ZIP packaging and extracted executable smoke passed. The verifier checked the manifest and executable digest, matched the extracted executable byte for byte to the release build, and launched it outside the checkout. The light and dark monitor captures were visually inspected. The coverage report, ZIP, captures, and full logs remain in the local run directory under `target/windows-acceptance/`.

The first interactive attempt timed out waiting for the live click, as recorded in the unchanged [runner result](windows-native-acceptance/result.json). The interactive stage was then retried from the same clean revision using the exact test executable produced by that run. Its SHA-256 was `7631ad78f30651857dc3cfa761f3c7084b97dc59dc0a1616c60a7f2de27f631c`. The [retry log](windows-native-acceptance/interactive-toast.log) records one passing probe with three independent Windows activation witnesses.

| Witness | Observed outcome |
| --- | --- |
| `PASS Live registration` | Windows witnessed the click and the live callback queued Open. |
| `PASS Retired registration` | Windows witnessed the click after callback retirement and no Open was queued. |
| `PASS Closed session` | Windows witnessed the click after the owning activation handle was closed and no Open was queued. |

The probe also checked removal of its disposable registry identity. The desktop tests separately exercise consumption of the Open request and the reveal action. macOS acceptance was completed in the handoff. macOS toast activation, cross-session notification relaunch, GitHub publication, publisher signing and a production update feed are separate work.
