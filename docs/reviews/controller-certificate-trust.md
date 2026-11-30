# Per-controller Jenkins CA review

The Windows review moved certificate input and fingerprint confirmation into a
modal. At the minimum window size, the original inline editor could push the
review controls below the visible area. The modal shows the saved controller
address and wraps the full fingerprint. A bounded, scrollable text field keeps
the controls reachable with a large paste. Input and fingerprint review were
rendered and inspected at 640 × 420 in both themes.

The parser accepts one bounded public PEM certificate, checks CA basic
constraints and certificate-signing key usage when present, and computes the
fingerprint from DER. Regression tests cover malformed and oversized PEM,
multiple certificates, trailing DER, duplicate or malformed extensions, and
end-entity certificates. Review and cancellation leave disk state untouched.
A failed save leaves the committed certificate intact and permits retry.

Loopback TLS tests exercise polling, discovery, build submission, numbered
abort and queue cancellation using the saved CA. An adjacent controller
context with the same issuer and a peer with the wrong hostname both fail.
Removing trust invalidates prior polling observations for that controller.
An action accepted before removal finishes using its captured certificate.

Windows verification at `78174ab` passed strict Clippy, all 677 ordinary tests,
four native desktop smokes, one native audio smoke, four Credential Manager
smokes, and the extracted static-CRT Windows x64 ZIP smoke. LLVM measured
11,500 of 11,500 lines, 1,228 of 1,228 functions and 17,491 of 17,491 regions.
The three disposable Jenkins profiles passed with Jenkins LTS 2.580.2 and
JDK 25. macOS-native desktop and TLS execution of this revision require a
macOS host.
