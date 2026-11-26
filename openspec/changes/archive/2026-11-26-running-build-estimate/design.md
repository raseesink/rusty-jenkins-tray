## Context

Jenkins already supplies last-build scheduling time, a duration estimate and the optional running flag. Accepted batch completion uses UTC.

## Goals / Non-Goals

- Restore the original monitor's at-a-glance running-build timing with clear estimate wording.
- Keep Jenkins reads, tray rendering, scheduling and raw metadata outside this change.

## Decisions

- Use the accepted batch completion time for an observation. Keep the estimate fixed until a later batch updates the job.
- Require explicit running state and a positive estimate. Skip stale rows, cancelled batches and estimates after a worker failure. Omit future or missing timestamps.
- Widen arithmetic when calculating elapsed milliseconds. Compare elapsed time with the estimated duration before subtracting, without adding timestamps and durations.
- Display the result near the last-build number using the existing duration formatter. Keep the total estimate in expandable details.

- Put status, build number and timing above the actions. The new order exposed a focus overlap with abort and queue confirmations. Disable the underlying Run build control while either confirmation is open.

## Risks / Trade-offs

- Running state can change between polls. The estimate describes the last observation and updates with the same cadence as job status.
- Controller and desktop clocks can differ. Suppress timestamps later than the completion time.
