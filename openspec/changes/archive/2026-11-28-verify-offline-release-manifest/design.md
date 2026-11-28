## Context

The producer emits a draft bound to archive size and digest. The updater authenticates exact bytes and validates every metadata entry before selecting a target, but exposes only the selected target after an installed-version check.

## Goals / Non-Goals

The operator can verify the exact local inputs intended for publication. Remote asset retrieval, OS publisher approval and feed activation are separate operations.

## Decisions

- Add `release-manifest --verify VERSION MANIFEST SIGNATURE PUBLIC_KEY TARGET ZIP [TARGET ZIP ...]`. Use the updater's raw detached signature and hexadecimal public key formats. The exit status reports success or failure.
- Share metadata authentication and all-artifact validation with the updater. The offline command verifies the explicit expected version and the whole set. The updater retains its newer-compatible-version gate.
- Bound metadata reads before parsing and use the existing regular-file reader and private package inspector. Recheck signed freshness at completion.

## Risks / Trade-offs

Verification is point-in-time evidence. The maintainer must publish the exact checked bytes and keep the independently sourced public key separate from the signed files.
