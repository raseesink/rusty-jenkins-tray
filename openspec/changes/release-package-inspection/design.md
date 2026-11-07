## Context

See proposal.md. DownloadService saves byte-verified ZIPs. The Windows packager emits three fixed portable files; the macOS packager emits an XML scalar Info.plist, supported Mach-O and Resources, with codesign adding its signature directory. Existing native smoke already bundles/archives/extracts a real app. The ZIP dependency supports header consistency checks, but its indexed constructor can allocate before callers inspect entry counts.

## Goals / Non-Goals

**Goals:** Establish reusable offline package evidence from one private authenticated snapshot for both product formats.

**Non-Goals:** Extracting files, launching installers, accepting arbitrary third-party packages or certifying OS publisher identity. Later installation must inspect its own private input again.

## Decisions

- Reuse signed-byte publication inside a private temporary directory, then parse that owned snapshot. Bound input to signed size plus one and retain the existing cooperative freshness/cancellation checks. This avoids a second read of an externally mutable downloaded file.
- Preflight the ordinary single-disk ZIP end record before constructing the indexed ZIP reader: verify count, central-directory size/offset and ordinary ZIP limits. Reject ZIP64/multipart rather than allocating from unbounded declarations. Current product packages fit this explicit contract.
- Require whole-archive local/central-header consistency and consume every entry body with CRC/control checks. Limit entries to 4096, central metadata to 4 MiB and total expansion to 1 GiB. One executable may be buffered up to 256 MiB for the existing structural validator; metadata buffers are 64 KiB. Other bodies stream through 64 KiB scratch space.
- Use portable ASCII path rules and case-insensitive collision checks for both targets; reject links/special types and file/parent conflicts. App code/resources remain beneath the exact app root. Ditto AppleDouble files are validated paths/data only and never interpreted.
- Reuse existing PE/Mach-O structural validators with an explicit requested architecture check. Use quick-xml (already locked transitively) with serde support for the generated scalar XML plist vocabulary; reject duplicate keys and nested/binary documents. Strict manifest fields/version/digest identify Windows packages.
- Keep the API offline and return only a summary of entry count/expanded bytes and target/version; no path or installation capability escapes. A future preparation worker will call this core before extraction, OS signature checks and publication.

## Risks / Trade-offs

- Incompatible generic ZIP/plist forms → define the supported product package contract explicitly and exercise actual producer output.
- Decompression bombs or malformed metadata → bounded central preflight, expansion limits and full CRC reads.
- Caller mutates saved source → inspect only private bytes after revalidation.
- Parser success mistaken for publisher approval → fixed documentation and no install/execution API in this cycle.

## Migration Plan

No settings or desktop changes. Add the inspector and shared validation access, then validate both synthetic targets and actual macOS packaging. Retain public signing/Windows execution as separate evidence.
