## Context

The native launcher owns the settings instance and the bounded startup journal.
The desktop already recognizes the first terminal worker and tray failures
for its memory-only support report.

## Decisions

- Send those same two fixed observations to the existing journal via a
  background writer scoped to the native window invocation. Keep filesystem
  access out of desktop widgets and logic callbacks.
- Finish accepted runtime writes before the launcher's terminal record and
  release of settings ownership. Retain the existing path, token validation,
  retention limit and atomic replacement.
- Treat either runtime token at the end of prior history as unfinished.
  A finished session still ends in its normal completion or failure token.

## Risks / Trade-offs

Local storage can delay the final drain after the window exits. Recording is
best effort if a process stops before its background write completes. Journal
errors use the existing fixed diagnostic and preserve the launch result.
