## Context

The ignored scoped fixture uses a real Jenkins 2.580.2 controller with Matrix Authorization and a four-second per-request deadline. The existing production helper maps confirmed non-204 responses to HTTP errors, and send failures to uncertainty. The fixture already checks denial, authorized removal, and replacement identity using independent snapshots.

## Goals / Non-Goals

Obtain repeatable native Windows evidence for the existing scoped queue contract. Keep the ordinary Rust suite independent of Java and the test controller.

## Decisions

- Reproduce on the same pins and record elapsed time and the redacted error category. Use an independently constructed local probe only if it can distinguish the server response from the Rust client transport result.
- Apply the smallest evidence-backed correction. If cold error rendering exceeds the fixture budget, keep any deadline adjustment bounded and local to the affected fixture. Preserve exact-ID checks and confirmed HTTP failure in the assertion.
- Retain teardown and fixed output. Discuss the captured outcome and any platform limits in the review record.

## Risks / Trade-offs

A canceled item can expire from Jenkins's left-item cache. Keep the immediate repeat and replacement observations within a bounded window and avoid automatic resends of writes. Record status and timing without storing tokens, response bodies, or instance details.
