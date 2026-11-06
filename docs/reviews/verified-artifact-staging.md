# Verified artifact staging review

## Contract and evidence

The new tests failed against the absent artifact API before implementation. Signed fixtures exercise the metadata-to-byte path, including exact and fragmented streams, retryable interruptions, digest/length/read failures, endless oversized sources, cancellation/expiry and native file publication. Observed read requests never exceed 64 KiB or the signed size plus one byte overall. Existing destinations and ordinary temporary-file cleanup are inspected directly in isolated directories.

## Review findings and improvements

1. **Storage fault tests bypassed the public trust entry.** The first private test setup directly constructed a verified value and coverage identified unexercised production error paths. Expose the trusted ArtifactStorage adapter contract and its native implementation; ordinary publication still selects native storage. Run write/sync/publish fault tests through the same public engine with genuinely authenticated fixtures. Custom adapters are trusted application code and must honor private staging, sync and no replacement; downloaded metadata cannot select one.
2. **Terminal control coverage.** Add cancellation at EOF with a sync-failing adapter: the cancellation result must win before synchronization or publication. Keep explicit cancellation/expiry during sync and exact publication-inclusive/expiry-exclusive timestamp tests.
3. **Late non-file competitors.** Expand final-publication races beyond regular files to directories and, on macOS/Unix, dangling symlinks. Each remains intact and staging is discarded. Windows may classify a racing directory error differently, so the invariant is failure without replacement rather than an assumed OS error code.

No source exclusions, ignored production error paths, automatic networking, ZIP extraction or installer behavior were added. The published digest covers the complete outer archive; it is distinct from a Windows package's internal executable digest.

## Limits and next work

Cancellation cannot interrupt a blocking Read or file operation. The caller must supply accurate current time and a deadline-bound reader on a background worker. A control change after the final check is not transactional with publication. Later filesystem mutation invalidates the earlier byte-integrity evidence; use controlled cache paths and revalidate before installation. Hostile parent-path replacement, power-loss durability and an unusable filesystem's cleanup are not established by these tests.

The native adapter uses private temporary files on macOS; Windows code is portable and covered by configured CI, but actual Windows execution remains unverified. This verifies bytes and publication, not ZIP structure, platform code signing or actual update delivery. Next: bounded authenticated HTTPS transport without Jenkins credentials, then trust-root/feed provisioning and responsive manual/startup/hourly checks.

## Final verification

Formatting and strict all-target/all-feature clippy pass. The final clean `bash scripts/coverage.sh` run passes all tests plus native macOS foreground/background/bundled window/tray and native-alert integration checks. Production coverage is 100% for lines, functions and regions with no exclusions. Fourteen artifact integration tests include actual signed metadata, filesystem faults, final publication races and separate-process relative-path behavior. These macOS results do not establish Windows runtime or real HTTP update delivery.
