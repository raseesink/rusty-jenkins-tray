# Dense monitor release benchmark

The baseline uses production revision `905fc30038ee8c06843372e6461a1a2192b6fd00`. The application binary was built with Rust 1.99.1 and `cargo build --release --locked --bin rusty-jenkins-tray`. The native host was arm64 macOS 26.7.3 (25G342) using the production Glow renderer.

## Reproduce the baseline

```sh
cargo build --release --locked --bin rusty-jenkins-tray
/usr/bin/caffeinate -di python3 scripts/monitor-fixture.py \
  --binary target/release/rusty-jenkins-tray \
  --output target/monitor-native --profile-seconds 2

cargo build --release --locked --example monitor-fixture
python3 scripts/monitor-fixture.py --observations --output target/monitor-light
python3 scripts/monitor-fixture.py --observations --dark --output target/monitor-dark
for jobs in 50 250 1000; do
  target/release/examples/monitor-fixture "target/monitor-light/$jobs-settings.json" \
    "target/monitor-light/$jobs-observations.json" timing detailed
  target/release/examples/monitor-fixture "target/monitor-light/$jobs-settings.json" \
    "target/monitor-light/$jobs-observations.json" capture "target/monitor-light/$jobs.png"
done
target/release/examples/monitor-fixture target/monitor-dark/1000-settings.json \
  target/monitor-dark/1000-observations.json capture target/monitor-dark/1000-narrow.png narrow
```

Use a new output directory for each run. The native sampler needs localhost, permission to read the owned app process, and a desktop session. On Windows, generate observations with the same Python command and run the release example executable with its `.exe` suffix. The native process sampler and viewport verifier use macOS APIs. Run one native workload at a time and record the renderer, revision, binary hash, host and duration. For Table comparisons, pass `--layout table` to the Python commands and `timing table` to the example.

WindowServer checks the owned process's nonempty normal windows at the start and end of the sample. A live background process can complete polls before it has a registered normal window. The sampler records that separately from a registered hidden window. A foreground run requires one onscreen window that meets the monitor's minimum size.

## What was measured

- Four loopback controllers share 50, 250 or 1,000 selected jobs. They serve nested jobs with repeated names, tied and missing dates, stable failures, unstable results, and stuck queue items. Selected rows return a stale read error after the first poll. A separate interaction and screenshot workload also has ongoing builds.
- The production native app polls every 15 seconds with delivery and update checks off in its disposable settings. Each measurement begins after two complete fixture polls and one second for the UI to settle. Hidden and visible runs take 30 seconds each. The 1,000-job sustained run keeps the window hidden for 305 seconds. WindowServer verifies visibility at both ends. RSS and cumulative process CPU are sampled about once per second. CPU percent is the increase in process CPU seconds divided by wall time, expressed as a percentage of one core. CPU and RSS refer to the application process.
- The interaction example loads the same fixture observations through the production worker and invokes the production `Desktop::show` for each egui pass. The viewport is 960 × 680 points with a 60 Hz input step. For scroll timing it records 60 wheel frames after 10 warmups. For sort timing it records 30 date-sort inputs after five warmups. Detailed and Compact alternate latest success and latest failure, timing the selection after the menu is open. Table timing uses the Last success header. Timings cover CPU-side widget and accessibility processing before native GPU presentation.
- Screenshots come from the production egui UI in the fixture's native renderer via framebuffer capture. The fixture uses disposable settings, a stand-in tray and in-memory observations. The same renderer can capture viewport-only PNGs even when `screencapture` reports that it could not create an image from the window.

## macOS release baseline

| Jobs | Hidden CPU | Hidden RSS median (range), MiB | Visible CPU | Visible RSS median (range), MiB |
| ---: | ---: | ---: | ---: | ---: |
| 50 | 2.53% | 109.80 (109.78–109.86) | 4.03% | 114.92 (114.89–114.94) |
| 250 | 2.80% | 112.22 (112.22–112.23) | 10.06% | 122.42 (122.23–122.42) |
| 1,000 | 3.10% | 122.58 (122.52–122.59) | 25.42% | 146.62 (146.11–146.69) |

Each interval included two complete polls. [Raw native samples and stack profiles](../../target/dense-monitor-baseline-macos/)

The sustained hidden 1,000-job run completed 20 polls in 305 seconds and used 3.02% CPU. RSS started at 121.05 MiB and ended at 121.25 MiB, which was also the peak. The first- and last-minute medians were 121.06 and 121.25 MiB. [Sustained samples](../../target/dense-monitor-baseline-macos/1000-sustained-samples.json)

The visible 1,000-job profile samples the scroll-area job widget path in `Desktop::show`, including row construction and text layout. The card loop constructs every expanded matching row on every pass, including rows outside the viewport. The hidden app still requests repaints every 125 ms and derives its tray summary from every job each tick. The baseline points to viewport rendering for large visible lists and to repaint scheduling and tray summary work for hidden windows. Worker and tray action delivery currently depend on the desktop loop draining their receivers, which constrains changes to the repaint cadence.

## Baseline interaction timings

Durations are in milliseconds. Each cell shows the median and the nearest-rank 95th percentile.

| Layout | Jobs | Scroll median / p95 | Sort median / p95 |
| --- | ---: | ---: | ---: |
| Detailed | 50 | 0.83 / 1.04 | 0.85 / 0.87 |
| Detailed | 250 | 3.78 / 3.87 | 4.41 / 4.55 |
| Detailed | 1,000 | 19.76 / 20.50 | 25.01 / 27.51 |
| Compact | 50 | 0.40 / 0.42 | 0.77 / 0.79 |
| Compact | 250 | 1.78 / 1.80 | 3.69 / 3.74 |
| Compact | 1,000 | 7.14 / 7.30 | 15.82 / 16.85 |

[Raw timing data](../../target/dense-monitor-baseline-evidence/)

## Baseline fixture screenshots

| Layout | Jobs | Theme | Viewport |
| --- | ---: | --- | --- |
| Detailed | 50 | Light | [960 × 680](../../target/dense-monitor-baseline-evidence/light/50.png) |
| Detailed | 250 | Light | [960 × 680](../../target/dense-monitor-baseline-evidence/light/250.png) |
| Detailed | 1,000 | Light | [960 × 680](../screenshots/monitor-detailed-baseline-light.png), [640 × 420](../../target/dense-monitor-baseline-evidence/light/1000-narrow.png) |
| Detailed | 1,000 | Dark | [960 × 680](../../target/dense-monitor-baseline-evidence/dark/1000.png), [640 × 420](../../target/dense-monitor-baseline-evidence/dark/1000-narrow.png) |
| Compact | 1,000 | Light | [960 × 680](../../target/dense-monitor-baseline-evidence/compact/1000.png) |

Detailed opens at the same top rows in all three fixtures. Before this change, the layout shows no total match count.

Native process and renderer verification for this baseline ran on Apple Silicon macOS. Windows native measurements are pending.

## macOS release after the change

The production runs used the optimized `b07c2c5` app with the same compiler, macOS version and Glow renderer as the baseline. Its SHA-256 was `e44ed997aa97102aab351df4264889ebbe81010859176883014a8e1d81344637`. Both layouts used the 30-second samples at each job count, with two completed polls per sample. WindowServer reported an 864 × 642 foreground window in the current session, versus 960 × 712 in the original baseline. The background process completed its polls without a registered nonempty normal window. [Detailed measurements](../../target/dense-monitor-after-detailed-macos-final/), [Table measurements](../../target/dense-monitor-after-table-macos-final/)

| Layout | Jobs | Hidden CPU | Hidden RSS median (range), MiB | Visible CPU | Visible RSS median (range), MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Detailed | 50 | 1.90% | 101.14 (101.02–101.17) | 0.40% | 107.88 (107.73–107.88) |
| Detailed | 250 | 1.43% | 103.75 (103.69–103.80) | 0.67% | 110.67 (93.66–110.73) |
| Detailed | 1,000 | 2.87% | 114.33 (114.30–114.36) | 1.40% | 109.88 (109.72–109.95) |
| Table | 50 | 1.83% | 101.23 (101.20–101.25) | 0.67% | 110.33 (110.30–110.38) |
| Table | 250 | 2.10% | 103.64 (103.61–103.66) | 0.77% | 113.69 (113.61–113.69) |
| Table | 1,000 | 2.70% | 114.33 (114.12–114.38) | 0.93% | 123.83 (123.66–123.84) |

| Layout | 305-second run | CPU | RSS start → end (peak), MiB | First → last minute RSS median, MiB |
| --- | --- | ---: | ---: | ---: |
| Baseline Detailed | 20 completed polls | 3.02% | 121.05 → 121.25 (121.25) | 121.06 → 121.25 |
| Detailed | 20 completed polls | 2.77% | 114.16 → 114.33 (114.39) | 114.25 → 114.33 |
| Table | 20 completed polls | 2.70% | 114.59 → 113.70 (114.81) | 114.73 → 113.70 |

Neither 305-second follow-up showed sustained RSS growth. Between polls, the desktop now wakes immediately for worker and native tray events, checks the remaining background services every 500 ms when idle, and aligns build animation to its 125 ms frame boundaries. Tray status and tooltip recompute when report or acknowledgement state changes. The Detailed and Compact layouts measure cards near the viewport and reserve space for offscreen cards. Table uses fixed-height viewport rows. The short 1,000-job visible stack sample went from 36 samples in `Desktop::show` to one in the Detailed follow-up.

A same-session 1,000-job check used the original baseline binary (SHA-256 `376d57eda16b707ed7e6daa7eb2b4ad5e18c8d3d37193ecb728d564f104b7ca2`) and the reviewed release (SHA-256 `b83a4ea64f40d000d1d538790869c1f12308c5f3c7de9fa236f7cd8222fb269e`). Both windows were 864 × 642 and both 30-second samples included two polls. Baseline Detailed used 43.71% CPU and 136.69 MiB median RSS. Reviewed Table used 1.27% CPU and 123.69 MiB median RSS. The original longer matrix and this control used different desktop sessions, so the baseline CPU varied between runs. [Matched baseline](../../target/dense-monitor-matching-baseline-macos/), [Reviewed Table](../../target/dense-monitor-reviewed-table-macos/)

## Interaction timings after review

Durations are median / p95 in milliseconds. Review keeps an open action menu attached while the moved row scrolls back into view. Keyboard focus reveals the entire row, including its date and status text. The 1,000-job Detailed scroll and sort medians fell from 19.76 and 25.01 ms to 0.19 and 0.23 ms. Table took 0.17 and 0.27 ms. [Raw timing data](../../target/dense-monitor-after-evidence/)

| Layout | Jobs | Scroll median / p95 | Sort median / p95 |
| --- | ---: | ---: | ---: |
| Detailed | 50 | 0.25 / 0.30 | 0.18 / 0.22 |
| Detailed | 250 | 0.15 / 0.18 | 0.19 / 0.19 |
| Detailed | 1,000 | 0.19 / 0.23 | 0.23 / 0.24 |
| Compact | 50 | 0.21 / 0.23 | 0.37 / 0.38 |
| Compact | 250 | 0.25 / 0.26 | 0.47 / 0.49 |
| Compact | 1,000 | 0.28 / 0.30 | 0.52 / 0.55 |
| Table | 50 | 0.16 / 0.18 | 0.16 / 0.17 |
| Table | 250 | 0.17 / 0.19 | 0.26 / 0.27 |
| Table | 1,000 | 0.17 / 0.18 | 0.27 / 0.27 |

## macOS Table fixture screenshots

All captures show the 1,000-job release fixture at its default grouped scope. All five columns fit at the supported minimum size. Long job names are truncated at this size and are available in full on hover and in details.

| Theme | 960 × 680 | 640 × 420 |
| --- | --- | --- |
| Light | [Regular](../screenshots/monitor-table-light.png) | [Narrow](../screenshots/monitor-table-light-narrow.png) |
| Dark | [Regular](../screenshots/monitor-table-dark.png) | [Narrow](../screenshots/monitor-table-dark-narrow.png) |

## Platform verification

- Apple Silicon macOS passed formatting, strict Clippy, the full ordinary suite, four disposable native credential tests, and the unchanged strict coverage gate. The final coverage run passed 722 ordinary tests and six opt-in desktop and alert tests. Production coverage reached 12,680/12,680 lines, 1,345/1,345 functions and 19,407/19,407 regions. The desktop tests exercise foreground and background launch, tray animation across all 16 frames, duplicate activation, and signed bundle launch and visibility. The alert tests query the signed bundle's permission and play a generated silent WAV. Policy tests cover notification filtering and delivery after polls. [Coverage log](../../target/dense-monitor-cycle3-coverage-recheck.log), [Native credential log](../../target/dense-monitor-cycle3-native-credentials.log)
- The old signed-preview verifier required a normal-sized hidden window to be registered. The exact baseline also failed that check in the current desktop session. The verifier now requires an operative WindowServer listing and rejects any nonempty normal onscreen window owned by the preview. The preview process must stay alive and leave its directory untouched throughout the 21-second probe. The signed artifact also passes a background smoke that reveals, renders, hides and reopens its window. [Baseline preview check](../../target/dense-monitor-baseline-hidden-probe/result.log), [Final native smoke](../../target/dense-monitor-cycle3-coverage-recheck.log)
- Windows x64 passed locked all-target/all-feature checking and strict Clippy for `x86_64-pc-windows-gnullvm`. The cross-link produced an x86-64 PE32+ GUI application. An interactive Windows desktop was unavailable, so Windows renderer, native tray, Windows benchmarks and Windows credential/notification behavior remain unverified for this change. The release measurements and captures above are macOS arm64. [Windows check](../../target/dense-monitor-cycle3-windows-check.log), [Windows link](../../target/dense-monitor-cycle3-windows-link.log)

## OpenSpec requirement checks

| Requirement | Verification |
| --- | --- |
| Scan jobs in a dense table | The narrow fixture exercises both themes, all five headings, UTC dates and missing date placeholders. Refresh moves a focused row past the viewport while its header stays in place. Status checks cover building, stuck and stale text. [Table tests](../../tests/support/monitor_table.rs) |
| Compare jobs within or across controllers | Keyboard activation opens the scope selector. Equal job and controller display names remain distinguishable by endpoint after flattening and sorting. [Table tests](../../tests/support/monitor_table.rs) |
| Sort table columns by mouse and keyboard | The header tests activate all columns and reverse them by keyboard. Date tests cover both directions, ties, missing and out-of-range dates, and grouped and flat scopes. They compare the accepted report and refresh count before and after interaction. [Table tests](../../tests/support/monitor_table.rs) |
| Keep focus and actions attached to a job | The tests move a focused row and an open context menu across the viewport, exercise duplicate names, retain an open detail window as its row becomes stale, and remove a selected job. [Table tests](../../tests/support/monitor_table.rs) |
| Scan projects in a compact monitor layout | The card tests check summary fields, keyboard and mouse disclosure, command feedback, and layout selection during an accepted build request. [Compact tests](../../tests/support/compact_monitor.rs) |
| Remember the chosen layout for each settings file | Settings tests cover version 1 and version 2, the legacy Compact flag, explicit layout priority, different files, failed writes and restart. [Settings tests](../../tests/project_configuration.rs), [Compact tests](../../tests/support/compact_monitor.rs) |
| Present monitored jobs | Existing desktop widget tests cover search, theme, raw results, typography, keyboard admission, and Settings and About at the supported minimum size. The native Table captures cover the same minimum viewport in each theme. [Desktop tests](../../tests/desktop_shell.rs) |
| Disclose monitored jobs by controller | The grouped tests exercise keyboard disclosure and saved expansion choices through search and layout changes. The Table uses the same keyed disclosure state. [Controller tests](../../tests/support/monitor_controller_groups.rs), [Problem filter tests](../../tests/support/monitor_problems.rs) |
| Filter the monitor to reported problems | The filter tests use acknowledged failures, stale reads and stuck jobs across all three layouts, and distinguish an empty result from startup. [Problem filter tests](../../tests/support/monitor_problems.rs) |
| Count monitor matches | Query and disclosure checks assert counts across layouts. The large-list test verifies that offscreen jobs still count. [Problem filter tests](../../tests/support/monitor_problems.rs), [Table tests](../../tests/support/monitor_table.rs) |
| Sort grouped jobs using observed build dates | The card tests cover date ordering, default order, missing dates, stable ties and the UTC label in Compact. [Build order tests](../../tests/support/monitor_sort.rs) |
