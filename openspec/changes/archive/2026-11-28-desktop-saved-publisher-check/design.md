## Context

The updater already captures the successful download's authenticated metadata and destination. Native publisher approval consumes an owned private tree. The app can report the resulting summary after dropping the tree on the worker.

## Goals / Non-Goals

Make the native policy available through an explicit desktop action. Real publisher-signed acceptance remains with the platform verification change. Publishing and install automation have their own prerequisites.

## Decisions

- Read an explicit Apple Developer ID team or Windows signing-certificate digest at build time. Use the same policy parsers as the native verifier. Feed identity and OS publisher identity have separate inputs.
- Reuse the shared archive worker and capture. Keep the structural operation available, and identify the requested operation in the running and final UI states. Launch neither check implicitly.
- Read the captured regular ZIP once into private preparation and consume its owner into the native verifier. Return only the package summary and clean up before finishing. Report a redacted error for preparation, native policy or worker failure.
- Include a native development-package rejection alongside worker and widget tests. Positive publisher policy fixtures and current Windows runtime acceptance retain their existing requirements.

## Risks / Trade-offs

Native trust assessment can use OS networking and can finish after a cancellation request. Completion reflects only the check of the captured bytes. A later consumer must verify the bytes it actually uses.
