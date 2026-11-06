# Original Jenkins Tray import API

`legacy_import::decode` prepares an independent migration candidate from supplied
bytes. It accepts the original JSON `jenkins.configuration` file, normally at
`%APPDATA%/Jenkins Tray/jenkins.configuration`, including an optional UTF-8 BOM.
The repository's `Configuration.xml` is dependency wiring, not user settings.
The still older `jenkins.properties` format is not accepted by this adapter.

The API performs no I/O, requests, registration, settings replacement or vault
writes. Normal startup continues to read only the Rust versioned settings format.
There is no desktop import command yet. A subsequent cycle will add an explicit
preview/confirmation and conflict-safe persistence workflow; a decoded candidate
alone is not a completed migration.

Candidates retain normalized endpoints, labels, selected job URLs and known leaf
names, supported refresh/update-check settings and native alert preferences. The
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
sound paths, unstable-notification policy, window-icon/display-name preferences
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
