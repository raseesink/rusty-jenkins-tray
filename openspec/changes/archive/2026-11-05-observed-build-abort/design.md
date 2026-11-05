## Context

See proposal.md. BuildActions already captures JobKey in one background thread and holds the options command worker. Poll completion refreshes monitoring without fabricating build state. JobView distinguishes stale/error state; PollReport marks cancellation and BuildSummary carries number/building. The original MainForm dispatches StopBuild, which targets lastBuild/stop.

## Goals / Non-Goals

**Goals:** Add numbered stop/confirmation while sharing the established worker, authentication and shutdown boundaries.

**Non-Goals:** Queue cancellation, forced term/kill, server-side job permission changes, applying build tokens to cancel permissions, or proving live-controller/Windows behavior.

## Decisions

- Introduce an immutable AbortTarget built from an eligible PollReport/JobKey. Require building == Some(true), number > 0, no error, no monitoring-service failure and no report cancellation; fail closed on color-only activity. Keep confirmation in Desktop, revalidate it immediately before dispatch and clear it on local dismissal/lifecycle transitions. A changed report disables its captured confirmation rather than replacing its number.
- Extend BuildSource with an explicit abort method and BuildActions with Run/Abort(number) operation identity. Preserve existing job-oriented last results and add operation metadata for correct pending/result labels. Both actions use one request admission path and options-mutation guards; accepted threads finish unchanged.
- Extract shared job validation and authorized POST sending from trigger code. Abort constructs only numbered /stop and uses controller credentials or the existing anonymous crumb session. It does not read job build options: Jenkins cancel permission is a controller/user authorization concern, and saved remote build tokens are for Run build.
- Acknowledge 200/202/204, plus 302/303 only when a single Location header resolves exactly to the validated job or numbered build directory. Do not follow redirects, including normal Jenkins UI responses; login/foreign/missing/invalid redirect locations are failures. Acceptance means the request was acknowledged, not that interruption completed. No extra state read or automatic retry follows POST uncertainty.
- Use a centered, scrollable confirmation window so long identities remain readable at minimum window size. Bind feedback to captured operation/build number; old results can be described explicitly as an action on that numbered build, without rewriting newer observed state.

## Risks / Trade-offs

- [Build completes or changes after confirmation] -> send only captured numbered URL; server response remains advisory and polling determines final state.
- [UI redirect mistaken for successful login] -> require exact job/build directory target, without query/fragment/userinfo differences or follow-up request.
- [Anonymous user lacks cancel permission] -> preserve explicit HTTP failure; do not infer authorization from a job token.
- [Server ignores or delays interruption] -> message says request accepted/check Jenkins; never escalate to term/kill.

## Migration Plan

No persistent changes. Rollback removes abort controls/client API; no vault/configuration entry is created. Run build behavior and its existing tests remain authoritative.

## Source evidence

Jenkins documents POST BUILD_URL/stop and asynchronous interruption at https://www.jenkins.io/doc/book/using/aborting-a-build/ . Core AbstractBuild.doStop/Executor.doStop use a previous-page response, while WorkflowRun.doStop can return 202. Reviewed current upstream source under jenkinsci/jenkins and jenkinsci/workflow-job-plugin. These guide the response contract; actual live Jenkins validation remains outstanding.
