## Context

The Rust launcher parses arguments, calls the desktop and prints a fixed error on failure. The Windows native package gate already redirects the smoke process stderr.

## Goals / Non-Goals

Make double-click and login startup behave like a Windows desktop application while preserving launch status and scripted error capture. Packaging and the existing startup journal stay independent of error presentation.

## Decisions

- Apply the Rust subsystem attribute to the Windows desktop executable. Keep stderr errors available to subprocesses and scripts that supply a Windows standard handle.
- Use the standard library's safe raw-handle accessor only to identify null and invalid stderr. Use the Windows-only safe rfd native message dialog API for those cases. Show the existing fixed error without settings paths or backend details.
- Verify the built GUI PE header independently. Add a signed-in Windows test that starts a disposable bad-settings launch without redirected handles, checks its native dialog and dismisses only that process's dialog. Keep its waits and cleanup bounded.
- Keep Windows source, linked PE and actual dialog execution evidence distinct. The native desktop gate runs the new fixture on Windows.

## Risks / Trade-offs

The dialog waits for dismissal when the launcher lacks stderr. Automated launches should supply stderr, and the native dialog fixture uses a bounded observer.
