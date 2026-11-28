## Context

The download service holds a captured destination and version. The release inspector already revalidates bytes and structure from a private snapshot.

## Goals / Non-Goals

Connect saved archives to the offline inspector and show verifiable package information in About. Publisher approval and installation have their own evidence requirements.

## Decisions

Keep the complete authenticated release in the service's existing capture. Dispatch either transfer or inspection through one owned worker slot, retaining separate outcome state so failed inspection preserves the fact of publication. Keep the accepted capture through navigation and clear prior inspection feedback on a new download.

Reuse the package inspector and its cancellation flag. Use a regular-file check and nonblocking opens on macOS to avoid a substituted named pipe. Keep file access on the worker and show structural evidence only.

## Risks / Trade-offs

A local file and its metadata can change while an operation is pending. Rechecking the exact bytes and expiry against the captured release makes the result point-in-time evidence. Blocking filesystem operations remain cooperative.

## Migration Plan

No settings format or trust configuration changes.
