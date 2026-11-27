# Compact job navigation

The pointer regression reproduced a compact title toggling twice without
opening the browser. Both layouts now use the same validated contextual
destination. A compact double-click opens that destination once and keeps
the disclosure state reached after the first click.

The review clarified the compact title tooltip and extended the widget
checks to cover keyboard disclosure, healthy-job navigation and traversal
rejection in compact view. The failure fixture acknowledges the job before
testing the console destination and exercises both starting disclosure
states. These checks capture browser requests from the monitor.

Formatting, strict Clippy, and Windows GNU source and Clippy checks
passed. The macOS gate passed 597 executions, including native smoke,
with 100% of 9,807 production lines, 1,039 functions and 14,909 regions
covered. Native Windows runtime for this revision remains unverified.
