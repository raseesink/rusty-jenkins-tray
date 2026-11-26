# macOS delivery-only alert scheduling review

The pinned mac-usernotifications 0.3.1 two-phase API queues response
registration on its dispatcher. If the app times out before the dispatcher
runs, dropping the response guard sees no entry, and the later dispatch can
still add a response sender. The delivery-only API passes no response sender
to the same request path. The adapter now uses that API and discards the
delivery identifier after the same five-second wait.

The regression first failed because the adapter had no delivery-identifier
boundary. The new test confirms that boundary and checks unbundled rejection
with and without sound. The public native integration regression continues to
verify no unbundled prompt or send. Review added an explicit drop witness for
the timed-out future. The initial async test ended with an unreachable
completion region, so the final test uses a pending poll function that
retains the same drop witness.

Formatting, strict Clippy, the full native macOS suite and the signed-bundle
permission query passed. Coverage is 9,542/9,542 lines, 1,007/1,007 functions,
and 14,478/14,478 regions. The isolated native Glow window and tray probe
also passed on the same application code. The existing alert requirements
still apply. Visual OS delivery and in-session macOS click handling remain
separate verification and integration work.
