# Manage projects from the monitor

Both monitor layouts now offer **Manage projects** beside each visible populated
controller heading. The action stays available when its group is collapsed or
shown by a filter. It opens the saved controller's existing picker and focuses
project search. Empty controllers retain **Choose projects**.

The first widget test failed because the populated group had no picker action.
The passing test uses two controllers with the same display name, opens each
from the keyboard at 640 × 420, and checks the URL, search focus, disclosure
state and unchanged settings file. The existing empty-controller tests still
cover availability, discovery routing and preserved drafts.

Review found that the populated heading's button padding pushed the second
compact job title beyond the minimum-height viewport. The header now uses the
disclosure's compact vertical padding. The existing two-row regression failed
before this correction and passed after it.

The rebuilt static-CRT Windows x64 development ZIP passed the extracted-app
smoke. The light and dark native captures show the action beside the heading.
The smoke fixture runs without a settings store, and the widget tests exercise
the enabled action.

The Windows coverage gate, including the native window, tray, startup dialog,
credential and WAV fixtures, reached 100% production line, function and region
coverage. Formatting and strict Clippy also passed.
