## 1. Reliable fixtures and diagnostics

- [x] 1.1 Replace the timeout race with an owned held-response fixture; verify actual POST admission, uncertain completion before response release, no replay and cleanup after assertion unwind for both build submission and queue cancellation.
- [ ] 1.2 Add an explicitly invoked isolated renderer probe and a failure-only Windows CI diagnostic step; verify default runs do not launch it, explicit local invocation initializes/closes, and formatting/strict Clippy/full native coverage gates remain unchanged.

## 2. Hosted evidence and review

- [ ] 2.1 Review fixture lifecycle and diagnostic isolation, fix findings with regressions and commit; trigger current commits on a dedicated verification branch, follow exact live job handles and record actual macOS/Windows quality/package outcomes or a concrete underlying native failure diagnosis.
- [ ] 2.2 Update roadmap/evidence with exact revision/run links and remaining production/platform work; archive the completed technical change without a spec delta and commit, preserving separate unfinished publisher/signing gates.
