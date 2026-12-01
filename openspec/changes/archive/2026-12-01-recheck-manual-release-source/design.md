## Context

Both scripts build in the tagged checkout and use separate Git and GitHub CLI calls. After packaging, they already check the current draft to decide whether to create, upload or publish.

## Goals / Non-Goals

Preserve the version and commit selected before packaging through every release write. Keep recovery consistent with existing manual draft and ZIP handling.

## Decisions

1. Record HEAD before reading Cargo metadata. Use the same source verifier for the initial gate and release-write checks. A later checkout or tag move must still match the original commit even if all three refs now agree.
2. Run the existing draft inspection first at each decision point, then verify source before the write. Query the origin before rereading the checkout so changes made during the network call are visible. A subsequent upload after draft creation needs a fresh check because the draft creation call may take time. Publication similarly needs a fresh check after inspecting the uploaded assets.
3. Exercise both entry points through the existing simulated GitHub fixture. Advance the fixture's source at build, draft creation and upload so regression tests can assert which write calls occurred and which effects remain.

## Risks / Trade-offs

The Git and GitHub calls observe source at a point in time. Keep the existing sequential operator procedure. A change that is reverted before the check, or that happens after a check, can escape detection. The scripts do not lock Git refs across machines or roll back existing release writes.

## Migration Plan

Replace both scripts together. The operator procedure and recovery commands remain applicable.
