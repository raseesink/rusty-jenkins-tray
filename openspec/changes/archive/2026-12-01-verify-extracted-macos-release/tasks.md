## 1. Release fixture and gate

- [x] 1.1 Add macOS fixture cases for a damaged or mispackaged ZIP, invalid restored signature, incorrectly signed or versioned bundle and ZIP mutation during verification. Confirm the new cases fail against the existing release path.
- [x] 1.2 Verify the local ZIP using a private native extraction before any release write and carry its fingerprint into the existing upload check. Pass the manual-release fixture suite against the new gate.

## 2. Maintainer guidance and release ZIP check

- [x] 2.1 Update the release instructions and check the verifier against an actual locally built macOS release ZIP.
