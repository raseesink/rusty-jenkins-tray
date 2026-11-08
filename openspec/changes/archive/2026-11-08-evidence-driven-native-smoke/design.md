## Context

See proposal.md. NativeApp's fixture currently computes phase as elapsed milliseconds / 1000, runs actions only on an exact new phase and unconditionally quits at phase four. Native tray animation is sampled from that same real clock. Required flags include observed report, hide/reopen, clean close, both successfully saved captures, all eight icon frames and initial hidden state for background mode. Hosted run 42392834786 at 959010f passes ordinary macOS/vault tests, then both loose smokes fail; the real prepared signed-bundle smoke succeeds. Actual missing flags were not logged, so the exact hosted missing-bit cause is still unproven.

## Goals / Non-Goals

**Goals:** Make the existing fixture demonstrate every required operation causally despite delayed frames, while keeping failure bounded and visible.

**Non-Goals:** Normal animation clock changes, OS renderer changes, serialized test scheduling as a substitute for correctness, screenshot/bit exemptions or claims about visible Windows icons/alerts.

## Decisions

- Keep logical lifecycle stages 0–4 and the existing action mapping. Stage 0 waits for a report, stage 1 for a saved light capture and all eight installed icon frames, stage 2 for observed hide, and stage 3 for observed reopen and saved dark capture. Only then issue normal Quit. Advance at most one stage per logic call; elapsed-time jumps cannot skip a stage.
- In smoke mode only, derive the next 125 ms animation-slot timestamp from the first unseen icon-frame bit; after all frames are observed, keep the final slot. Bits still come only from successful actual tray updates. The ordinary session keeps using real elapsed time. This tests the native adapter's complete frame integration independently of real-time scheduling, which existing desktop timing tests cover separately.
- Record background's initial hidden state while still at logical stage zero, independent of when the first event-loop callback runs. Preserve every final required mask bit.
- Use the real epoch only for a 20-second fixture watchdog. On timeout request normal cooperative Quit, but do not fabricate missing captures/frames. Final validation still fails; emit only fixed hexadecimal observed/required/missing masks in smoke diagnostics. Existing outer child deadlines retain shutdown margin.
- Unit tests simulate delayed callbacks/capture acknowledgements and deliberately incomplete evidence; actual native smoke uses real capture callbacks. Test that each individually missing required bit still fails, preventing a timing fix from becoming a weaker verifier.
- Broaden the isolated initialization probe's failure-only workflow step to both supported hosted OS jobs. This does not rerun tests or convert a failed job to success. Existing run handles remain authoritative until terminal; a subsequent run is for changed committed source, never an observation retry.

## Risks / Trade-offs

- Capture save failure leaves fixture waiting → watchdog ends it with failed evidence, not indefinite waiting or a fake acknowledgement.
- Logical frame clock mistaken for wall-clock animation proof → explicitly distinguish native frame integration from portable real-time scheduling tests in documentation.
- Independent CI graphics failure persists → retain failed job/probe evidence and plan the appropriate renderer/environment fix separately.

## Migration Plan

No settings migration. Commit planning, demonstrate failing sequencer regressions, implement, pass strict full/native coverage, review, then commit and run hosted validation. Archive this bug-fix cycle only when its local prescribed gates and review pass, while preserving separate hosted and publisher gates until their actual evidence arrives.
