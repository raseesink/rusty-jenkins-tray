## Context

All desktop monitoring, discovery, and build actions construct Jenkins clients through the credential vault. The standard constructor supplies reqwest's system defaults. Custom builders are used by integration tests for proxy isolation and transport probes. The release transport already uses explicit options to own its HTTP policy.

## Goals / Non-Goals

Guarantee TLS verification and the controller request policy for every supported client construction path. Continue using the platform trust store in the desktop. Additional roots are supplied by trusted Rust callers for this step.

## Decisions

- Build the reqwest client inside the constructor. Accept explicit additional root certificates and a choice of system, direct, or caller-supplied proxy. Keep the options local to an individual controller client.
- Merge roots with system trust and retain certificate-chain and hostname verification. Keep redirect refusal, cookie behavior, timeouts, and retry controls in the same constructor for reads and writes.
- Reuse the existing TLS fixture infrastructure with a synthetic Jenkins payload and loopback certificate names. Test an unknown issuer and a trusted issuer with a name mismatch as separate cases. Verify that rejected peers receive no HTTP request.

## Risks / Trade-offs

The internal Rust call sites that pass a builder must migrate in the same commit. A private root expands trust for that client, so tests must demonstrate that default clients remain unaffected and no request can leave the configured origin or context.
