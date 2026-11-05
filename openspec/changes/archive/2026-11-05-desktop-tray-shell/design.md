## Context

See proposal.md for motivation. The existing worker owns blocking reads, emits revision-tagged reports and supports nonblocking stop; notification policy produces effective status, and tray rendering produces RGBA frames. No executable/UI framework exists yet.

## Goals / Non-Goals

**Goals:** Prove real native window/tray lifecycle, wire the existing monitoring path and establish testable rendering/event boundaries.

**Non-Goals:** Server/project editor, native notifications/sounds, browser/build actions, persistence of presentation preferences and app packaging. These remain required roadmap work.

## Decisions

- Use eframe/egui 0.37 with Glow and AccessKit, tray-icon 0.26, and egui_kittest for accessible headless widget tests. eframe keeps App::logic running on repaint requests while hidden. Compared with a webview/Tauri split, this keeps UI and decision logic in Rust and allows direct instrumented UI tests; compared with custom winit drawing, it supplies widgets/accessibility and window lifecycle.
- Keep native tray operations behind a small object-safe interface. Poll menu/click event channels from the event thread and request another logic tick every 125ms even while hidden. Create tray in the eframe application creator, after the event loop starts. Native construction/status setters are exercised by a real executable smoke run, not excluded from coverage.
- Own configuration, worker/receiver, current revision, report and notification policy in the desktop session. Loading a provided config is read-only. With no argument use an empty configuration; OS settings paths/editor are subsequent work. The first refresh is ID zero; manual refresh replaces the accepted ID. Errors use closed categories rather than raw OS/transport messages.
- UI uses server headings, rounded surfaces, generous spacing, a search field, text status badges and build detail rows. Preserve raw errors/status and offer session acknowledgement actions; effective health drives tray. Keep business/event decisions separate from drawing for direct state tests plus actual widget clicks.
- Close requests cancel native close and hide only when tray is healthy. On tray failure show the window and retain an actionable error. Quit requests stop, polls completion and joins before allowing final close.
- Provide a command-line native smoke mode using fixture snapshots/in-memory configuration; it shares native application/adapter code. It advances through status/animation, hide/open and quit and records completion. Coverage combines headless tests with the smoke execution and includes all project code.

## Risks / Trade-offs

- [Native GUI may be unavailable in CI] → Keep the smoke command explicit, run it on available desktop runners and record actual platform evidence; never label configured Windows checks as executed.
- [Graphics/window system errors] → Return a redacted startup failure and preserve ordinary close behavior if no usable tray exists.
- [Shutdown cannot interrupt native vault/HTTP calls] → Use existing request_stop/is_finished/shutdown flow; no joining on an active read in a UI event handler.
- [Large dependency/compile footprint] → Use Glow rather than the default WGPU backend for this application; pin dependencies in Cargo.lock.

## Sources

- https://docs.rs/eframe/0.37.0/eframe/trait.App.html
- https://docs.rs/tray-icon/latest/tray_icon/
- https://github.com/emilk/egui/tree/main/crates/egui_kittest
