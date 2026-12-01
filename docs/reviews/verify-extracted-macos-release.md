# Extracted macOS release package review

The manual macOS script verifies the local ZIP before its first GitHub release
write. It restores the bundle with `ditto` in a private temporary directory,
checks the code signature and matches the signing identifier and sealed
Info.plist fields through a native requirement. The size and SHA-256 must
match across verification and are checked again against GitHub's uploaded
asset. The temporary extraction is removed on success and failure.
[Apple code-signing requirements](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements/)

Review reproduced a ZIP with a valid signature and expected bundle identity
whose main executable had lost its execute permission. The verifier now also
requires the restored main executable to be a regular file with owner
execute permission. The added failure fixture preserves the local ZIP and
the counterpart attachment in the draft and observes no release writes.

## Validation

The original release script accepted all 12 new fixture cases covering ZIP
damage, missing apps, changed ZIP bytes, unsealed bundle content and
mismatched signed identifiers or versions. The initial gate passed all 24
fixture tests. The permission regression failed against that gate, and all
25 fixture tests passed after the fix. Bash syntax, ShellCheck, Rust
formatting, strict Clippy and both Windows PowerShell fixture contracts
passed.

The local arm64 release ZIP passed the verifier at 6,992,208 bytes and SHA-256
`d3814b28fb575e1bb5a7cf60ac6de73427f355621b4e53bbc054803a94caa57d`. Its
extracted app passed the native bundled desktop smoke and produced light and
dark captures. The release script also accepted the real app in a disposable
fixture with simulated GitHub writes. An Intel development ZIP from the
x86_64 coverage build passed the verifier under Rosetta.

The unchanged Rust sources, tests, lockfile and toolchain retain the arm64
and Intel coverage evidence. Each report shows 100% of 11,672 production
lines, 1,240 functions and 17,792 regions covered. Live GitHub publication
and interactive Windows acceptance remain pending.
