# Monitor project address review

The details disclosure uses the already validated Open project destination.
The widget fixtures check exact browser and clipboard output for a long branch
address in a controller context, even during a stale read with no build
snapshot. At minimum width, the address wraps in both layouts. An invalid job
path exposes neither the address nor its copy button.

Review reproduced an address reaching the clipboard when Hide and a copy
event arrived together. The explicit button already used job action admission,
but the framework's default label selection had its own copy path. The address
label now leaves clipboard writes to the keyboard-operable button, and the
same-frame hide regression passes.

Formatting and strict Clippy passed. Apple silicon and Intel macOS under
Rosetta each passed 660 test executions, including native fixtures. Each
covered all 10,895 lines, 1,159 functions, and 16,631 regions. The Windows x64
cross-check linked the app and all 66 test executables. Interactive Windows
runtime acceptance remains open.
