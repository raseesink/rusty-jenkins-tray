# Toast retirement synchronization review

The retired flag and session Open signal were separate operations. A callback
could read a live ticket, pause, and publish after retirement completed.
Each ticket now protects retirement and publication with the same guard.
Callbacks try the guard once and never wait for retirement, another callback,
or OS work. The backend retires the ticket before releasing the event token.
The service-wide atomic close stays independent of individual tickets.

The first unit regression failed against the previous atomic flag. A
bounded thread test now checks prompt rejection while the guard is owned.
It also verifies that an already published Open request survives ticket
retirement and a later callback cannot submit another. Review added a poison
test to verify fail-closed callback behavior, retirement teardown and
independence of other tickets. Closing the service discards their pending
requests even when individual tickets remain live.

Formatting, strict Clippy, all instrumented macOS tests, native desktop smokes
and the signed-bundle notification permission query passed. The coverage gate
records 9,582/9,582 lines, 1,012/1,012 functions and 14,559/14,559 regions.
Windows all-target, all-feature source and strict Clippy checks passed. The
interactive three-click probe remains part of the Windows activation change.

The reviewed revision `24dbd7062b078b6f9574f7a171303e5f877f7dfd` is running
in [hosted CI 45850171308](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45850171308)
for the exact Windows and macOS gates.
