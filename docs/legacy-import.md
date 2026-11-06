# Original Jenkins Tray import API

`legacy_import::decode` prepares an independent migration candidate from supplied
bytes. It accepts the original JSON `jenkins.configuration` file, normally at
`%APPDATA%/Jenkins Tray/jenkins.configuration`, including an optional UTF-8 BOM.
The repository's `Configuration.xml` is dependency wiring, not user settings.
The still older `jenkins.properties` format is not accepted by this adapter.

## Desktop workflow

Open Settings → Import original settings, paste the source file path, then select
Inspect file. Inspection runs in the background, reads only regular files (not
symlinks/directories/pipes), and never changes settings or credentials. Review the
server/project counts, protected-secret counts and compatibility notices. Secret
values, usernames, build causes and sound file paths are not displayed.

Confirm import adds new server addresses and their selected projects. Any address
already in the destination rejects the entire import before vault writes; resolve
the overlap separately. Existing unrelated servers, selections and activity filters
stay intact. Refresh/update-check/project-display-name/native-alert preference replacement is off by
default and has a separate checkbox. Secret import is on by default and can be
declined; existing vault payloads are always kept. Native notification permission
is not requested. The preview owns the decoded candidate, so changing the source
file after inspection does not change what confirmation applies. Editing the path
field discards the old preview and requires a new inspection.

New secrets are saved before settings are atomically published. Failure feedback
reports confirmed new/kept counts. Prior saves remain in the vault for retry;
a failed vault call itself may have taken effect. There is no destructive rollback
and no cross-store atomicity claim. A panic or failed settings recovery requires
restart before further settings writes, because the outcome may be uncertain.
Successful background completion updates the monitor even when the window is
hidden. Accepted writes finish during cooperative shutdown. Cancel, Back, About,
hide or quit discards an unconfirmed preview; a commit already accepted continues.
The source file is never edited.

Cooperating native vault mutations share the fixed per-user
`RustyJenkinsTray/vault-mutations.instance.lock` gate beneath the OS configuration
folder, in addition to in-process serialization. Import existence checks and saves
hold that gate together. Contention/storage errors fail explicitly. Gate artifacts
remain after exit; do not delete them to bypass a live owner. Older binaries,
external vault writers and hostile filesystem replacement are outside this
coordination guarantee. Ordinary source I/O and native authorization may wait on
OS behavior; background ownership preserves rendering, not a forced I/O deadline.

## Portable decoder

The decoder API itself performs no I/O, requests, registration, settings replacement
or vault writes. Normal startup continues to read only the Rust versioned settings
format; migration is always explicit.

Candidates retain normalized endpoints, labels, selected job URLs and known leaf
names, supported refresh/update-check/project-display-name settings and native alert preferences. The
original file lacks hierarchy components, so names such as `feature/foo` remain
one component; later discovery can refresh their display paths. Omitted settings
use original constructor defaults: 15 seconds, update checks enabled, native
balloons/sound disabled. Current in-app activity recording defaults remain intact.

Controller passwords were merely Base64-encoded by the original app. Decoding
retains validated credentials and project token/cause in existing protected secret
types, separate from `Configuration`. Candidate Debug contains counts only and
errors are closed categories. The API does not serialize candidates or downgrade
invalid credentials to anonymous access. A caller must protect and clear its
source buffer; decoder-owned secret fields and the Base64 output buffer use
zeroizing containers. This is not a guarantee of erasing allocator/parser scratch
storage, OS copies, original files or caller-created copies.

Compatibility notices identify certificate-bypass controllers and flag custom
sound paths, unstable-notification policy, window-icon preferences
and persisted acknowledgements. A separate notice identifies legacy sound-only
settings: Rust sounds require enabled desktop alerts, while the original played
sounds independently. Import retains both switches without silently enabling
balloons. No certificate bypass, custom sound file access
or acknowledgement policy is enabled. Claim plugin state is ignored as excluded
from product scope. Notices must be shown by the later confirmation workflow.

The decoder rejects malformed, unknown or duplicate fields, invalid preferences,
URLs/selection identities and unsupported secrets. It accepts at most 4 MiB,
128 controllers and 4096 total projects; limits reject the whole candidate rather
than truncating it. Failures return no partial result and never change source or
Rust settings. The caller should read files with the same byte bound rather than
loading an arbitrary file and checking its size afterwards.
