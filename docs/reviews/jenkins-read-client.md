# Review: Jenkins read client

Reviewed implementation commit `30b602b` against the four read-client requirements, HTTP request construction, error propagation, and the original JenkinsService color/queue semantics.

## Findings and fixes

- The authentication assertion lowercased the entire header, including the case-sensitive Base64 credential value. Fixed it to compare the header name without case sensitivity and the exact value `Basic dXNlcjp0b2tlbg==`.
- The size test proved rejection above four MiB but did not prove acceptance at the exact boundary. Added a valid, padded child-list response exactly four MiB long; it succeeds.
- Timeout coverage initially delayed the entire response, leaving post-header body reads untested. Added a fixture that sends successful headers immediately, then stalls its body; the configured deadline returns Transport as required.
- Added a custom-builder regression proving redirect refusal overrides a caller's permissive redirect policy. Added password-only URL userinfo rejection.
- No additional production logic defect found in this review. Builder customization still enforces timeout/redirect/TLS settings; errors retain no raw HTTP or JSON error data.

## Evidence and limits

22 tests pass after review. Formatting, Clippy with warnings denied, and 100% line/function/region coverage pass with no project-source exclusions (308 regions, 14 functions, 182 lines). Loopback fixtures exercise the actual reqwest transport; no live Jenkins, TLS endpoint, Windows runner, native tray, or UI has been verified.

## Next assessment

Next implement bounded recursive discovery of folders and multibranch projects, including duplicate/cycle handling and explicit failure on incomplete discovery. Then implement durable server/project selection and polling before connecting the desktop shell.
