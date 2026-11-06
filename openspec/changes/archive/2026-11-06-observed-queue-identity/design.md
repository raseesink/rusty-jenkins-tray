## Context

See proposal.md for motivation. `QueueItem` is deserialized into each selected job snapshot; the snapshot tree currently requests only `queueItem[stuck]`. Health uses a struct pattern matching the stuck flag. The original posts a controller-wide queue ID to `queue/cancelItem`.

## Goals / Non-Goals

**Goals:** Preserve observed identity exactly using the existing bounded/authenticated GET path, with backward-compatible absent metadata.

**Non-Goals:** No queue POST, eligibility decision, UI control, configuration persistence or status mutation in this prerequisite.

## Decisions

- Add `id: Option<u64>` to `QueueItem` and request `queueItem[id,stuck]`. Match existing build-number types; avoid strings or floating point coercion that can lose identity. Serde's existing optional integer decoding handles absence/null and rejects incompatible values.
- Retain zero as raw observation. A later cancellation target must require positive identity and a healthy current selected-job report. Normalizing zero now would erase controller data and conflate a read with action admission.
- Extend the stuck pattern with `..` so identity has no effect on status. Test running and queued observations together, missing metadata and numeric boundaries.
- Reuse loopback read fixtures to assert both request projection and response/error behavior; avoid a custom parser or extra production functions.

## Risks / Trade-offs

- Malformed optional IDs now reject a snapshot → explicit invalid-payload behavior prevents silently accepting corrupt identity; error formatting must remain redacted.
- A queued item may depart or start after polling → retaining an ID is observation only. The next cancellation cycle must capture/revalidate its job/controller and ID and truthfully handle races, POST 404 and transport uncertainty.
- Live Jenkins and Windows behavior remain unverified → retain roadmap limits and do not claim cancellation is implemented.
