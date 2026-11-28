# Offline signed release verification review

The verifier tests first failed because the command only generated unsigned
metadata. The new mode reuses the updater's exact-byte authentication and
artifact validation. It checks the expected release version and the complete
target set before opening ZIPs. Every ZIP passes the same byte and structure
checks used by the updater. Tests confirm that the source files remain intact.

An independent OpenSSL Ed25519 fixture signed newly generated metadata for
actual Apple silicon and Intel development app ZIPs and a previously built
Windows portable ZIP. The command accepted all three in a different argument
order and refused swapped macOS archives. The disposable key tested the
manifest signing contract. The ZIPs still carry their development signatures.

Review reproduced an incorrect archive error when the signed metadata
expired during inspection. The regression now expects the freshness error
both during inspection and at the final check. Bounded-read fixtures cover
file growth beyond the signature limit and redaction of I/O failures.
The integration tests exercise the same bounded reader as the command.
They also cover non-Unicode arguments, an authenticated document with an
invalid artifact URL and a correctly signed payload without ZIP structure.

Formatting, strict Clippy and the Windows GNU source check passed. The Apple
silicon gate passed 648 test executions, including explicit native smoke,
with all 10,748 lines, 1,141 functions and 16,367 regions covered. Windows
PowerShell orchestration and package-verifier contract fixtures passed on
macOS. Interactive Windows acceptance and OS publisher signing remain open.
