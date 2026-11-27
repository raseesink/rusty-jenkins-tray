## Context

The bounded job snapshot request already reads queue ID, stuck state and reason. Both monitor layouts render the same queue line after checking freshness.

## Goals

Restore the original timestamp detail on current queue observations and match the monitor's existing UTC time format.

## Decisions

- Request `queueItem.inQueueSince` with the existing queue fields in the same call.
- Decode optional timestamp metadata independently of item identity. Accept positive whole milliseconds and omit values outside the time formatter's representable range.
- Show `Since <UTC time>` before the optional reason in the shared wrapping queue cue. The local clock does not determine the displayed value.

## Risks and trade-offs

A controller may omit the value or supply malformed metadata. Keep the queue cue usable in either case. The extra text may wrap at the minimum window width, so test the actual widgets in both layouts.
