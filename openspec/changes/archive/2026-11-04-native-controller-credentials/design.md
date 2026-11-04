## Context

Non-secret settings already key controllers by normalized directory URL. JenkinsClient accepts an optional username/token pair. The original stores Base64-encoded passwords in JSON; the new configuration deliberately rejects secret fields.

## Goals / Non-Goals

**Goals:** Real native-provider selection and a tested credential/client boundary usable by the polling worker.

**Non-Goals:** Credential editing UI, legacy import, server edit/removal orchestration and multi-resource transactions. Existing server settings remain unchanged.

## Decisions

- Use keyring-core 1.0.1 with apple-native-keyring-store 1.0.2 (`keychain`) and windows-native-keyring-store 1.1.0 target dependencies. Current keyring 4 documentation recommends the core and explicit providers for applications choosing their store. Avoid global default-store mutation and automatic mock fallback.
- Vault owns an Arc of a keyring CredentialStore. The native constructor selects only the OS provider; an explicit with_store constructor allows isolated deterministic backend/failure tests using the same Entry API. Native construction itself does not read existing credentials.
- Store one version-one JSON blob containing username and token as secure-store secret bytes. Use a constant service and `controller:` plus lowercase SHA-256 of the normalized controller URL as account. Windows target names are case-insensitive, so raw URL accounts would alias case-sensitive context paths. A fixed-width digest preserves their distinction, avoids URL-length pressure on native account fields, and keeps Windows target-name concatenation unambiguous within this application. A case-insensitive-store regression reproduces the raw-URL collision before the fix.
- Use zeroize::Zeroizing for owned credential strings, encoded buffers, retrieved buffers and decoded fields. Keep the codec private, deny unknown fields, and implement only a redacted Debug on public credentials. Zeroization covers application-owned buffers; reqwest and native libraries may make their own copies.
- Return closed errors (InvalidUrl, InvalidCredentials, Corrupt, Unavailable). Handle NoEntry only at read/delete operations; a build failure is never treated as absence. A client-construction error wraps credential versus existing ReadError setup failure without raw backend details.
- Exercise all behavior through injected keyring stores and actual loopback HTTP. Add an explicit native smoke test using a uniquely generated disposable controller identity, verifying fresh-provider readback and deletion. Run it locally and add it to macOS/Windows CI; report actual host outcomes and never infer Windows verification from macOS results.

## Risks / Trade-offs

- [Native stores can be locked or require OS authorization] → Propagate failure without insecure fallback; native smoke reports environmental limits separately from deterministic tests.
- [Native stores can reorder simultaneous operations] → The application worker must serialize credential operations for a controller; do not claim cross-instance transactions.
- [Changing controller endpoint could disclose a token elsewhere] → No implicit migration. Later settings workflows must request credentials for the new identity and explicitly clean up removed identities.
