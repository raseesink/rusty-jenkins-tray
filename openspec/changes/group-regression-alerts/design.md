## Context

The monitor currently submits one native command per eligible event. Its worker has bounded admission and the operating system may suppress successive alerts. The older Jenkins Tray used a single balloon for simultaneous regressions.

## Goals / Non-Goals

Summarize eligible regressions from one report. Preserve existing transitions, activity recording, permissions, sound policy and per-event delivery for other kinds.

## Decisions

- Group in the desktop after the existing notification policy decides which events are eligible. Each report remains a separate delivery batch.
- Queue a regression summary before the other alerts when there are at least two eligible regressions. Preview the first two in existing event order and count the rest. Within each preview, reserve space for build identity before sanitizing and limiting the two labels.
- Keep the bounded worker, native adapter and activity record formats.

## Risks / Trade-offs

An operating system can visually truncate a summary. Retain the complete count in the title and the original records in Recent activity.
