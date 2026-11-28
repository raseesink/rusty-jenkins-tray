# Original Jenkins Tray import API

`legacy_import::decode` prepares an independent migration candidate from supplied
bytes. It accepts the original JSON `jenkins.configuration` file, normally at
`%APPDATA%/Jenkins Tray/jenkins.configuration`, including an optional UTF-8 BOM.
The repository's `Configuration.xml` is dependency wiring, not user settings.
`legacy_import::decode_properties` also accepts the older `jenkins.properties`
format. `decode_with_format` selects explicitly; the original `decode` API remains
strict JSON. Both use the same validated candidate and persistence workflow.

## Desktop workflow

Open Settings → Import original settings, choose Original JSON or Legacy
properties (JSON is the initial default), paste the source file path, then select
Inspect file. File extensions do not select a parser and a failed parse never
falls back to the other format. Inspection runs in the background, reads only regular files (not
symlinks/directories/pipes), and never changes settings or credentials. Review the
server/project counts, protected-secret counts and compatibility notices. Secret
values, usernames, build causes and sound file paths are not displayed.

Confirm import adds new server addresses and their selected projects. Any address
already in the destination rejects the entire import before vault writes; resolve
the overlap separately. Existing unrelated servers, selections and activity filters
stay intact. **Replace the preferences shown above** defaults off. It covers
refresh, updates, presentation, unstable notification classification and
native alert preferences. Secret import is on by default and can be
declined; existing vault payloads are always kept. Native notification permission
is not requested. The preview owns the decoded candidate, so changing the source
file after inspection does not change what confirmation applies. Editing the path
field or source format discards the old preview and requires a new inspection.
Format/path controls are unavailable while inspection or commit is running.
The preview shows the source refresh/update-check/display-name/alert/sound values
before the optional preference replacement choice.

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
names, supported refresh/update-check/project-display-name settings, unstable
notification classification and native alert preferences. The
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

Compatibility notices identify certificate-bypass controllers, invalid WAV
paths, and persisted acknowledgements. The preview counts valid custom WAV
paths without exposing them. Both input formats retain supported paths across
platforms, and confirmation applies them only when you replace preferences.
The importer preserves the alert and sound switches independently. A
sound-only source with no saved WAV choice displays a notice. Import performs
no playback and keeps certificate validation and acknowledgements at their
normal defaults. Claim plugin state is ignored.

Window-icon preferences are supported: JSON defaults off and indexed properties
default on, matching their respective original loaders. Preview discloses
**Status window icon: On/Off**. The current choice is replaced only when the
explicit preference-replacement checkbox is selected; server-only imports retain
it. Native window-icon presentation depends on the platform and does not change
the macOS Dock icon.

The decoder rejects malformed, unknown or duplicate fields, invalid preferences,
URLs/selection identities and unsupported secrets. It accepts at most 4 MiB,
128 controllers and 4096 total projects; limits reject the whole candidate rather
than truncating it. Failures return no partial result and never change source or
Rust settings. The caller should read files with the same byte bound rather than
loading an arbitrary file and checking its size afterwards.

## Older properties format

The original file is `%APPDATA%/Jenkins Tray/jenkins.properties`. This adapter
accepts UTF-8 with an optional UTF-8 BOM and CR/LF/CRLF line endings, as produced by
the original properties writer. It is not a general Java-properties reader:
blank lines and column-zero `#` comments are skipped, the first `=` separates
key/value, both are trimmed, and later equals/backslashes/inline `#` remain literal.
There are no escapes or continuation lines. Missing separators/invalid UTF-8 fail
with a fixed error category. Other encodings are not guessed.

Recognized keys match the original loader:

- `servers.count` and `servers[index].url`, `.displayName`,
  `.ignoreUntrustedCertificate`, `.username`, `.passwordBase64`.
- `projects.count` and `projects[index].server`, `.name`, `.url`.
- `general.RefreshTimeInSeconds`, `general.UpdateMainWindowIcon`.
- `sounds.Failed`, `sounds.Fixed`, `sounds.StillFailing`, `sounds.Succeeded`,
  `sounds.TreatUnstableAsFailed`.

Indexes and required server references use the original signed-32-bit integer
syntax. Counts default zero, must be nonnegative and obey the shared limits.
A supplied username requires Base64 credentials, with interior ASCII spaces/tabs
accepted as by the original decoder. Current URL/name/credential validation still
applies to the complete candidate; failures never imply anonymous authentication.

Repeated keys use their last definition like the original, with an explicit
count-only notice. Unused keys also produce a count-only notice, including orphan
password fields when no username exists. No unknown key/value text is exposed.
The excluded `general.IntegrateWithClaimPlugin` key is recognized and ignored.
Newly owned credential fields/buffers are zeroizing; no intermediate secret JSON
is created. Caller-owned bytes and opaque allocator/parser copies retain the
limitations described above.

Only case-insensitive `true`, `1` or `yes` mean true; every other present boolean
string means false. Missing refresh defaults to 15 seconds, update checks to on,
project display names/native alerts/sound to off, and window-icon/unstable policy
to on. Preview shows the source choices before preference replacement. Sound paths do
not imply enabled alerts or sound; those switches, project tokens/causes and
acknowledgements were not consumed by the old properties loader. Such added keys
are reported as unused rather than guessed. An explicitly selected empty
properties file therefore prepares the original empty/default candidate; JSON
mode continues to reject empty input.
