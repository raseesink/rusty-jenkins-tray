## Context

The old app chooses one WAV per update. The Rust app already emits typed events for accepted report revisions and has a bounded native playback worker.

## Goals / Non-Goals

Restore configurable outcome sounds and preserve the existing banner and event policy.

## Decisions

Store a four-key sound map separately from desktop delivery switches. Validate portable absolute path syntax before saving or importing. The player validates the path on its actual platform and opens the file only during a playback operation. This keeps Windows paths available after Mac migration.

Choose one path before submitting notifications for a batch. Queue the custom sound independently from banners and treat it as ordinary delivery for cancellation. A batch using custom sound sends silent banners, which avoids a system chime over the selected file.

## Risks / Trade-offs

A path may refer to a missing file or another platform. Keep the saved choice and show a redacted playback error. A saved WAV choice takes effect only on a future accepted batch.

## Migration Plan

Older Rust settings load an empty map. Both legacy decoders feed the same validated candidate and the explicit preference replacement flow.
