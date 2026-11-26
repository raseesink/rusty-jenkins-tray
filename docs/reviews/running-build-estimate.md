# Running-build estimate review

The monitor renders Jenkins' estimated time remaining or time over the
estimate beside the last build number. It uses the accepted batch completion
time and updates with the report, keeping the label stable between checks.
Only an explicitly running, readable observation with valid timing qualifies.
Elapsed arithmetic is widened before subtraction and uses checked conversion
to reject future timestamps. Existing polling and build metadata are reused.

The initial widget test failed for the missing cue. The next pass exposed
clipping at 640 × 420 points after the action area. Moving the status row above
those controls made the estimate visible at the minimum size in both themes.
The full suite then exposed overlapping confirmation input reaching Run build.
The review disables Run build while either confirmation is open, keeps the
abort and queue controls available, and verifies both confirmation paths with
the keyboard and pointer. It also reuses the build already rendered on the
card and covers absent, zero and out-of-range timing.

Strict Clippy, formatting, the full macOS suite, four native desktop smokes and
the signed-bundle permission query passed. The coverage report lists
9,520/9,520 lines, 1,001/1,001 functions and 14,441/14,441 regions. Windows
all-target, all-feature source checks and strict Clippy passed with llvm-mingw.
Hosted Windows execution is tracked separately.

Both actual macOS captures show a timing label on the running job and none on
the completed job.

- [Light monitor](../screenshots/running-build-estimate-light.png)
- [Dark monitor](../screenshots/running-build-estimate-dark.png)

[Hosted run 45845865766](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45845865766)
is running against archived revision `d109be9fd3c4b94881dc3d2226efc5340f6c6133`.

Local macOS disposable Jenkins acceptance at `a598a685` passed all three
profiles with the pinned Jenkins 2.580.2 runtime. This retests core reads and
build/abort/queue actions, scoped permission loss and recovery, and plugin
hierarchy discovery on the current checkout. Owned processes, temporary homes
and listeners were cleaned up, including the deliberate assertion-unwind case.

Hosted macOS job `139999232208` passed on archived revision `d109be9`.
The downloaded native smoke artifact confirms 9,520/9,520 lines,
1,001/1,001 functions and 14,441/14,441 regions across 68 production files.
The Windows job `139999232707` is still running.
