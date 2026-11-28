# Compact view persistence review

The monitor restores Compact view from its settings file on startup. Keyboard
and pointer activation save before applying the layout. If a write fails, the
checkbox and open compact project keep their previous state. An accepted build
remains visible and layout changes request no extra Jenkins refresh.

Review reproduced a context menu remaining visible after its layout changed.
Successful changes now dismiss the menu and compact row disclosure. Sessions
without a store retain their separate presentation state, so the toggle also
preserves their configuration, search and controller disclosure state.

Older version-one and version-two settings open in Detailed view without an
automatic write. The optional field is emitted only for Compact view so
Detailed view remains compatible with earlier strict version-two readers.
The settings regression also covers preservation during legacy preference
replacement and rejection of malformed values without rewriting the file.

Formatting, strict Clippy and the Windows GNU source and test checks passed.
The macOS gate passed 631 test executions, including native smoke, with
100% coverage of 10,465 lines, 1,113 functions and 15,831 regions. Native
Windows execution of this revision remains open.
