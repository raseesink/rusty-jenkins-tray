# Project build options review

Reviewed original AuthenticationTokenForm/JenkinsService behavior, native vault namespace and encoded controller/job-pair identity, payload limits and zeroization, generic credential command ordering, HTTP form encoding/CSRF, UI draft/undo cleanup, background build publication and Quit.

## Findings and fixes

- Save trimmed drafts before validation, silently turning a control-bearing token into another token. A failing regression reproduced it; validation now receives exact drafts, rejects controls and clears owned sensitive text.
- Identity construction removed all trailing slashes, merging two distinct saved relative directories. A failing identity regression reproduced the collision; only a missing directory slash is appended, preserving existing path bytes and separate controller/relative components.
- Long job identities pushed Close beyond the minimum viewport. A failing real-widget scroll/click regression reproduced it. The centered form now has a bounded height and vertical scrolling, and the minimum-window interaction passes.
- Closed editor storage errors remain visible on the monitor. Tests verify hidden error presentation, worker panic/join, pending-mutation guards, accepted build completion while the options worker remains alive, stale updates and chrome-close/undo cleanup.
- The build source validates the navigation target once, serializes its controller/job pair and lets the vault canonicalize that identity before loading. Corrupt/inaccessible options cannot dispatch a crumb or build request. There is no secret-bearing URL or anonymous fallback on error.

## Verification

Four requirements across project-build-options and the modified Jenkins build-trigger capability are implemented with regression evidence. Vault tests cover validation, exact/case/encoded identity isolation, controller independence, replacement/delete, strict corrupt payloads and backend failures. Real loopback HTTP covers reserved/Unicode form fields, token-only/cause-only/absence, controller API authentication, anonymous crumb/cookie preservation, one-shot uncertain failures and source-level no-network corruption failure. Existing credential worker regressions pass after payload generalization.

Widget/session tests verify keyboard access, masking, presence-only display, replacement/confirmed Forget, failed/obsolete results, sensitive draft and seeded undo cleanup, long-path scrolling, unchanged configuration/no monitoring refresh or POST on options saves, identity retention, mutation/build guards, responsive Quit and worker panic cleanup. The actual fixture-window capture is retained in `docs/screenshots/project-build-options.png`; temporary preview sources were removed.

Formatting, strict Clippy and strict change validation pass. Final clean coverage passes 243 default tests plus three explicit macOS desktop/notification smoke executions (246 total). Measured macOS production totals are 6570/6570 regions, 481/481 functions and 4402/4402 lines, all 100%, with no project-source exclusions. Branch coverage is not measured. Three separately invoked disposable native Keychain tests pass, including a fresh-provider build-options round-trip, maximum escaped token payload, case separation and independent controller credentials.

## Limits

HTTP is verified against loopback fixtures, not live Jenkins. The options form's native preview uses a mock vault; native persistence is verified separately with generated Keychain entries only. Windows native execution and positive notification presentation remain unverified. OS/UI/HTTP internals may copy sensitive data outside owned zeroizing buffers. No unresolved implementation findings remain for this cycle.
