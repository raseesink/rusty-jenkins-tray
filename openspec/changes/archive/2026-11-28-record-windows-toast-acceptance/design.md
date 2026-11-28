## Context

The current ignored probe displays three disposable WinRT notifications and prints a PASS line for each observed control. The acceptance runner already records bounded process-stage outcomes and checks that HEAD and worktree cleanliness remain intact.

## Goals / Non-Goals

Capture the existing interactive native test with the same acceptance run. Publisher signing and real Jenkins checks keep their separate procedures.

## Decisions

- Add `-InteractiveToast` to the local entry point. Record the requested option even if an earlier stage fails. The default stage order stays intact.
- After extracted-package smoke, run only the fully qualified ignored test through ordinary pinned Windows Cargo. Stream prompts and store the log. Require the one-test success summary and all three native probe markers before completing the stage.
- Keep the existing final source check after the optional stage. Use the disposable probe's existing bounded waits and cleanup. Preserve prior automated outputs on failure.

## Risks / Trade-offs

An operator must attend the toast stage and click the notification body. A missing click or absent permission produces a failed manual stage. Portable orchestration tests do not establish native clicks.
