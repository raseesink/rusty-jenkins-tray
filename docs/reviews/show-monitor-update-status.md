# Monitor update status review

The existing toolbar already submitted manual checks and opened About. The
minimum-size test located the Application updates heading at y=428 in a
420-point window. The monitor also lacked feedback for unavailable, pending
and completed checks. The new status link opens the existing About update
controls without making a request. Manual checks use the same owned signed
update service from either location.

The first toolbar layout displaced job badges and build estimates at the
minimum size. Moving the theme control beside the title allows the update
button and status to remain together while preserving room for job details.
The isolated macOS smoke produced light and dark monitor captures at 960 by
680 points. The widget suite exercises both themes and layouts at 640 by 420.

Review tests reproduced two About issues. Direct update navigation moved the
ordinary About title from y=73 to y=-163 on reopening, and Tab reached Copy
support report before the update retry. The direct entry now puts Application
updates first and resets its own scroll state on each opening. Ordinary About
keeps its own scroll position. A real Tab sequence exercises the monitor link,
Back and the manual retry, and a re-entry test covers reopening after scrolling
to the font license.

The tests inject simultaneous AccessKit actions in one input frame. Settings,
ordinary About, the controller project picker, Hide and Quit keep priority.
Viewing the result wins when both update controls activate together. A pending
import also retains navigation priority. A held check rejects repeated requests,
and reviewing an authenticated offer preserves the release and leaves the
download service idle.

## Final validation

The clean Apple silicon and Intel-under-Rosetta macOS gates each passed 703
executions, including six explicit native smokes. Each covered 11,630 lines,
1,238 functions and 17,738 regions across the shipping Rust source, all at
100%. Formatting, strict all-target and all-feature Clippy, and strict
OpenSpec validation passed. The Windows x64 GNU all-target and all-feature
cross-check and strict Clippy passed.

Windows runtime and publisher-backed update acceptance remain pending.
Configured check behavior is exercised with local fixtures and authenticated
release metadata.
