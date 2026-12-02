# Dense monitor release benchmark

The baseline uses production revision `905fc30038ee8c06843372e6461a1a2192b6fd00`. The application binary was built with Rust 1.99.1 and `cargo build --release --locked --bin rusty-jenkins-tray`. The native host was arm64 macOS 26.7.3 (25G342) using the production Glow renderer.

## Reproduce the baseline

```sh
cargo build --release --locked --bin rusty-jenkins-tray
/usr/bin/caffeinate -di python3 scripts/monitor-fixture.py \
  --binary target/release/rusty-jenkins-tray \
  --output target/monitor-native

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
| Detailed | 1,000 | Light | [960 × 680](../../target/dense-monitor-baseline-evidence/light/1000.png), [640 × 420](../../target/dense-monitor-baseline-evidence/light/1000-narrow.png) |
| Detailed | 1,000 | Dark | [960 × 680](../../target/dense-monitor-baseline-evidence/dark/1000.png), [640 × 420](../../target/dense-monitor-baseline-evidence/dark/1000-narrow.png) |
| Compact | 1,000 | Light | [960 × 680](../../target/dense-monitor-baseline-evidence/compact/1000.png) |

Detailed opens at the same top rows in all three fixtures. Before this change, the layout shows no total match count.

Native process and renderer verification for this baseline ran on Apple Silicon macOS. Windows native measurements are pending.
