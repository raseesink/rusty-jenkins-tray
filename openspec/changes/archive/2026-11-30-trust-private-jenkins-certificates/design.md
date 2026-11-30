## Context

`Configuration` owns atomic settings for normalized controller addresses. Polling already receives a committed configuration snapshot. Discovery and build actions currently capture an address or job identity. The new Jenkins transport boundary accepts additional trust roots local to one client.

## Decisions

- Offer an HTTPS certificate control in the edit view for a saved controller. Accept one bounded public CA certificate in PEM, show a SHA-256 fingerprint for confirmation, and provide explicit replacement and removal. Store validated certificate bytes beside the controller settings so a later source-file change cannot silently change trust.
- Bind each certificate to the exact normalized address, including the Jenkins context. An address change clears the additional certificate. A label change preserves it. A new address or imported controller starts with platform trust.
- Capture committed trust with the same request identity for polling, discovery, build submission, abort and queue cancellation. Apply it when creating each controller client through the safe Jenkins transport. Trust edits invalidate obsolete observations and discovery results through existing revision handling. An accepted action retains its captured identity and policy.
- Keep certificate parsing and worker-side client creation bounded. Persist before publishing. Report fixed errors for an unreadable or invalid certificate and storage failure.

## Risks / Trade-offs

A CA trusted through this setting can validate certificates matching the configured controller. Accurate controller address and fingerprint confirmation matter. Test isolation across controllers, failed saves, removal, relocation and stale work. Both the normal and additional-root paths retain certificate-chain and hostname checks.
