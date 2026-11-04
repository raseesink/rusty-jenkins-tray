# Review: recursive job discovery

Reviewed implementation commit `7d7bf28` against the four discovery requirements, original missing-color traversal behavior, shared endpoint validation, ordering/deduplication, and limit/error paths.

## Findings and fixes

- Tests covered authenticated immediate reads but used anonymous fixtures for discovery. Added exact Basic-auth assertions on every recursive request and a token-authenticated controller/folder traversal. Existing anonymous sequences also assert no Authorization header.
- Budget tests covered leaf counts but did not directly prove an over-budget container was never read. Added a root-only fixture with a pending folder and a budget of one; discovery returns LimitExceeded before trying another request.
- No production logic defect found. Resource validation applies before returning leaves as well as before reading containers. The controller is pre-visited, duplicates are free, and failures discard partial results. Traversal uses a heap stack rather than recursive calls.

## Evidence and limits

31 tests pass after review. Formatting, Clippy with warnings denied, and strict OpenSpec validation pass. Local coverage remains 393/393 regions, 18/18 functions, 230/230 lines, with no project-source exclusions. Fixtures exercise actual HTTP sequences, including a 96-level hierarchy. This does not verify a live controller, Windows runtime, native tray integration, or a rendered desktop UI.

## Next assessment

The next feature is durable multi-server configuration and project selection. It must retain independently selected jobs per server, add/edit/remove servers, select/unselect all discovered jobs, survive restart through atomic persistence, and keep API tokens out of the configuration file using native credential storage. Polling and desktop integration can then consume the same selection state.
