# Release package inspection review

The offline inspector now revalidates signed size/SHA-256/freshness into private
temporary storage, then checks ZIP structure, paths, entry types, expanded limits,
body integrity and platform identity without reopening the caller's source.
The returned summary carries no file handle, extraction or installation capability.
Default storage is native; a trusted InspectionStorage boundary permits host
storage policy and failure tests through the same shipping entry point. Metadata
never selects an adapter. Private directories and partial files are owned and
cleaned on success/failure.

Supported contract: ordinary single-disk ZIP, 4096 entries, 4 MiB central metadata,
1 GiB expanded contents, 256 MiB executable and 64 KiB identity document. Windows
requires the exact portable layout and manifest/version/digest/x64 PE agreement.
macOS requires the fixed app root, one complete scalar XML plist with matching
identity/version, executable permission and compatible Mach-O architecture.
ZIP64/multipart, links/special entries, encryption, unsupported compression,
header/CRC errors, path traversal/aliases and file/parent conflicts are rejected.
Every entry is consumed under controls. ZipFile's bounded CRC reader enforces its
declared maximum; the inspector additionally requires exact actual size at EOF.
Fixtures exercise both smaller and larger declared sizes through that real path.

TDD: `/tmp/package-red.log` records the missing public inspector API. Both target
formats have independent structural fixtures. The Windows producer creates a
real ZIP from a structural PE fixture and inspection leaves its bytes unchanged.
The actual macOS development-bundle smoke now inspects its genuine codesigned
app/ditto archive against synthetic authenticated metadata before the existing
extraction/signature/runtime checks. `/tmp/package-native.log` records initial
execution; the final clean gate repeats it.

Review reproduced three acceptance defects (`/tmp/package-review-red.log`):

- AppleDouble matching accepted an app-name prefix instead of an exact component.
  Matching now respects the complete app root, including legitimate root metadata.
- Serde XML decoding alone accepted an incorrect root or trailing document.
  A bounded-depth complete-document pass now requires the plist root and rejects
  malformed/trailing XML before scalar metadata decoding.
- A universal image could advertise arm64 while embedding an x64 slice.
  Structural Mach-O validation now checks each slice against its fat header.
  Positive fixtures cover a genuine two-slice container for both requested targets.

Integration faults cover directory/open failures, private-state cleanup and every
snapshot read/seek boundary through the shipping API, with fixed output even for
arbitrary backend error text. Interrupted reads and signed expiry at every control
checkpoint are exercised. Entry type/name disagreement and malformed raw names,
declared expansion, duplicate metadata, missing files and unsupported forms also
have regressions. Test-only helpers follow the repository's support-module layout;
no production source is excluded from measurement.

Final clean gate `/tmp/package-final-gate.log`: **505 passing executions**, including
four actual macOS native smoke executions. Production coverage is **8,708/8,708
lines, 907/907 functions, 13,278/13,278 regions (100% each)**. Formatting, strict
all-target/all-feature Clippy and strict OpenSpec validation pass. Branch coverage
is not measured.

Executed host: macOS arm64 with the pinned Rust toolchain. Windows format/producer
checks do not execute Windows code. XML scalar plists and the current product ZIP
layouts are deliberate format boundaries. This does not establish OS publisher
trust, notarization, public signing, a configured feed/key or installation. Future
private extraction/preparation must revalidate its own input and perform platform
verification before installing; Windows runtime evidence remains outstanding.
