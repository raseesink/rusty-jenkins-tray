# Tray status icon review

The macOS menu-bar and Windows notification-area adapters share the new
smooth-edged badge and its health symbols. Running builds add a persistent
ring with a highlight that sweeps once every two seconds. The ring remains
visible in a single frame. A small amber badge independently marks stuck jobs.

The initial tests reproduced the hard edges, repeated frames and desktop
deduplication of phases eight steps apart. Passing raster tests cover all
result and activity combinations, transparent corners, distinguishable glyphs,
the frame boundaries and unchanged health during the sweep. The desktop test
checks the full loop while hidden and verifies tooltip updates are deduplicated.

I reviewed box-filtered 16-pixel and original 32-pixel renders against light
and dark backgrounds. The outline makes the ring visible on light surfaces,
and its lighter track makes it visible on dark ones. Review also found that
native smoke could count the frame installed before hiding. Its regression
test now requires a different starting phase and a successful icon change
after hiding.

Windows x64 passed the extracted static-CRT development ZIP smoke. It
installed all sixteen frames on the native tray while the window was hidden,
then reopened and shut down cleanly. The visual review used renderer
composites and off-screen Windows icon draws. The Windows fixture verifies
successful shell updates.

The Windows gate passed formatting, strict Clippy, the automated suite and
the native tray, startup dialog, credential and WAV fixtures. LLVM reported
100% of 11,611 production lines, 1,244 functions and 17,688 regions. Live
macOS menu-bar presentation and coverage of this revision still need a Mac.
