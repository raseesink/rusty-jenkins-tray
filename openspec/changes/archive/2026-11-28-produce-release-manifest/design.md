## Context

The updater already has an authenticated metadata schema and bounded structural ZIP inspector. Release scripts currently publish manual development downloads without a manifest.

## Goals / Non-Goals

Produce a draft that the updater can verify after detached signing. Feed hosting, trust provisioning, OS publisher signing and installation are separate release operations.

## Decisions

- Accept explicit target, URL and local path triples. Share the version, time, URL and size validation used by the consumer.
- Open regular archives using the same rules as About inspection. Hash in a bounded stream and inspect an independently verified private snapshot before accepting the archive. Use the same open handle for both reads.
- Serialize to memory before writing to stdout so an invalid later artifact cannot leave a partial draft. Preserve exact output bytes for signing.

## Risks / Trade-offs

Reading archives twice costs disk I/O. The inspector checks the same measured size and digest when preparing its snapshot, so an edit between reads fails. Maintainers must upload the same archive bytes as the ones checked.
