# Background monitoring

`polling::Worker::spawn(configuration, Box::new(JenkinsSource::new(vault, timeout)))` starts a dedicated thread and returns its handle plus a report receiver. The first refresh starts immediately; automatic refreshes start the configured interval (15 seconds by default) after the preceding refresh completes. Blocking credential/HTTP operations stay on this thread. One batch runs at a time, with one cached client or setup error per controller per batch; credentials reload in the next batch.

`worker.refresh(configuration)` wakes an idle worker and returns an opaque selection request ID. Pending requests coalesce to the latest configuration. Startup reports use ID zero and automatic repeats retain the current ID. A desktop consumer must accept only reports matching its latest requested ID, since an old batch can finish after the selection changes. Reports contain selected jobs only, keyed by controller and relative URL, with hierarchical labels and monotonic times measured since worker startup.

On ordinary errors, the last successful snapshot and timestamp remain available alongside the redacted error. Stale activity flags clear, and tray severity is at least indeterminate, preserving a previous failed/unstable result. Other jobs continue refreshing. Successful reads clear the error; deselected jobs disappear. Empty selection aggregates to unknown.

`cancel()` affects the active batch, discarding all its staged results and reporting cancellation while retaining prior snapshots. Cancellation while idle does not poison the next batch. Checks occur before and after each read; blocking HTTP or native secure-store calls cannot be preempted. HTTP uses the configured timeout; native credential authorization follows OS behavior.

`request_stop()` wakes the worker without blocking and suppresses interrupted reports. A UI can poll `is_finished()` before calling `shutdown()` to join. `shutdown()` and dropping the handle wait for any current blocking operation; repeated shutdown succeeds. Worker errors expose closure/panic categories without carrying a panic payload. Dropping the report receiver stops the worker when it next attempts publication.

`Poller`, `SnapshotSource` and `PollControl` also expose the state boundary independently for deterministic clocks and alternate sources. A standalone control remains cancelled/stopped once requested; the worker resets its own cancellation flag before each batch.

This is application infrastructure. Native tray/window event wiring, persisted configuration ownership, notifications, acknowledgements and real-controller/Windows runtime verification remain separate roadmap work.
