# Offline release manifest review

The new command emits stable schema-one JSON from one to three local release
ZIPs. It shares the updater's metadata checks and opens each ZIP as a regular
file. It streams the complete digest and rechecks those bytes through the
existing private ZIP inspector before emitting the draft.

Tests sign the exact command output with disposable fixture material and
verify each selected artifact through the existing updater. The command also
generated a three-target draft from actual Apple silicon and Intel macOS
development bundles and a previously built Windows development ZIP.
Independent SHA-256 and file size checks matched all three declarations.

Review reproduced success when a buffered output's final flush failed. The
producer now reports write and flush failures with fixed errors. Regressions
cover interrupted and failed reads, early refusal of oversized archives,
oversized JSON, and freshness loss before output.

The read and rewind fixtures now exercise the same reader implementation
as the command. Clean Apple silicon and translated Intel macOS runs each
passed 640 test executions with all 10,648 production lines, 1,130
functions and 16,174 regions covered. Formatting, strict Clippy and Windows
GNU source checks passed. The reviewed binary reproduced the three-target
draft and independent size and SHA-256 checks passed again. The archived
Windows development ZIP exercises manifest generation, while native Windows
acceptance, publisher signing and feed publication remain open.
