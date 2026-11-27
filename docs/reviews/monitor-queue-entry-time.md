# Queue entry time

Both monitor layouts show the controller-reported queue entry time in UTC.
They share the queue cue and its freshness checks. An item can display an
entry time without an ID. Cancellation still requires the exact current ID.

The initial tests failed on the missing Jenkins projection and on the missing
date in the monitor. Review found that an overflowing JSON number could
invalidate the whole snapshot. The decoder now parses the optional value
separately. Regression tests cover missing and malformed values, a timestamp
outside the display range, syntactically invalid JSON, and queue text that
wraps at the minimum window width.

An owned Jenkins 2.580.2 fixture confirmed that the app reads the timestamp
in milliseconds and can still cancel the observed item by its exact ID.
The macOS gate passed 589 test executions, including its native smoke tests,
with 100% coverage across 9,715 lines, 1,031 functions and 14,785 regions.
Formatting, strict Clippy and Windows GNU source checks passed. Native
Windows execution remains open for this revision.
