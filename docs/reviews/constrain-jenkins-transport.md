# Jenkins transport options review

The Jenkins client now constructs its own reqwest transport. Trusted Rust callers can add root certificates to platform trust and choose system, direct, or explicit proxy routing. Every construction path retains certificate and hostname verification, context and origin confinement, redacted errors, redirect refusal, and the existing timeout and retry policy. Desktop callers continue to use platform trust.

The initial TLS test failed to compile before the typed options existed. The Windows loopback fixture then passed for an authorized private issuer and confirmed that an unknown issuer and a mismatched certificate name received no HTTP request. The explicit-proxy fixture confirmed routing and redirect refusal. An invalid root returned a redacted transport error.

Review reproduced additional roots being accepted for an HTTP URL and added an HTTPS-only check. Strict Clippy also found that the explicit proxy enlarged every routing variant. The final code boxes the proxy only when supplied.

The exact Windows x64 MSVC revision `27fbcd5da92ffa421b69aad6916c18c437de0e91` passed formatting, strict Clippy, 670 ordinary test executions, nine native fixtures, three pinned Jenkins profiles, and the extracted-package smoke. Production coverage was 11,189/11,189 lines, 1,199/1,199 functions and 17,060/17,060 regions. Logs are under `target/windows-acceptance/win-tls-27fbcd5/` and `target/windows-acceptance/live-tls-27fbcd5/`. Matching native macOS verification remains pending.
