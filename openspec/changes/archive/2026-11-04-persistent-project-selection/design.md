## Context

The original ConfigurationService persists immediately after server/project changes and rewrites job URLs when an endpoint changes. The Rust library has normalized URL validation and discovery records but no durable application settings.

## Goals / Non-Goals

**Goals:** A reusable transactional settings boundary for future settings UI and polling; actual filesystem persistence tested through restart and failure scenarios.

**Non-Goals:** Native credential storage, legacy .NET import, default OS paths, process locking, polling and GUI. These remain explicit required cycles rather than plaintext-token fallbacks.

## Decisions

- Keep a private BTreeMap keyed by normalized controller directory URL. Read-only server settings expose display names and a map of relative job URL paths to hierarchical name components. Relative paths survive endpoint changes without unsafe string replacement. Empty display names are allowed for UI fallback to the endpoint.
- Share the existing read-client URL validation through crate-private helpers. Discovery records are validated again at this boundary; public records or loaded files are not inherently trusted. Stage each selection batch before publishing it.
- Serialize version-one JSON with server and selection arrays; duplicate controller entries cannot silently overwrite each other during JSON map decoding. Reject unknown fields in every document structure, including token/password fields. Reconstruct loaded data through normal validation APIs.
- ConfigStore owns a path and current configuration. An update closure operates on a clone, then serializes and saves it; only success publishes the clone. A failed mutation never touches disk. The caller owns one store instance for a configuration file; cross-process conflict resolution is a later shell lifecycle concern.
- Use atomicwrites 0.4.4 rather than implementing divergent Unix/Windows replacement primitives. Its callback writes the entire JSON buffer; the dependency syncs the temporary file and performs platform-specific replacement (plus parent-directory sync on Unix). Test initial write, overwrite, restart, parent creation and failures. Dependencies are outside project-source coverage, but the real adapter remains included.
- The schema contains only UTF-8 strings, integers, arrays and maps, so in-memory serialization is infallible by construction. Invalid on-disk JSON remains a normal recoverable error.

## Risks / Trade-offs

- [An OS error can occur after a rename during directory sync] → Do not claim every error implies old bytes; retain old in-memory state, report failure, and require reload to resolve uncertain disk state. Atomic publication still avoids partial JSON.
- [Lost updates from multiple independent stores] → Single-writer ownership is documented; shell instance management remains required.
- [Existing credential format differs] → Version-one contains no credentials. Add native credential storage and explicit legacy migration in later cycles.
