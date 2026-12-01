# Disposable real Jenkins acceptance

This explicit test starts a **new, owned loopback controller** under `/rjt/` with
a temporary home and synthetic core jobs. It never accepts a controller URL,
uses user settings or touches native vault entries. Default `cargo test` and
native smoke do not download or start Jenkins.

The core and hierarchy profiles deliberately permit anonymous operations, with a synthetic user
and generated API token, while normal CSRF protection remains enabled. This is a
fixture configuration only: never use it for a persistent or public controller.
It binds to `127.0.0.1` and disables inbound agents. A unique fixture display-name
marker and exact Jenkins version must match before any build POST.

## Verified runtime inputs

The checked-in pin is [jenkins-runtime.json](../tests/fixtures/jenkins-runtime.json):
Jenkins LTS **2.580.2**, SHA-256
`d98032d2401c540a35613a82ed358921fcf3166d5e6eaaaf60a7941845be3251`.
The hash is published by the [official Jenkins download](https://get.jenkins.io/war-stable/2.580.2/jenkins.war.sha256).
The test verifies the file before execution and the controller's version afterward.

Provision a supported Java locally; this cycle uses **Temurin 25.0.5+8**.
[Jenkins supports Java 21 and 25](https://www.jenkins.io/doc/book/platform-information/support-policy-java/).
On this macOS arm64 workspace the verified local runtime archive was
`OpenJDK25U-jdk_aarch64_mac_hotspot_25.0.5_8.tar.gz` from the
[Temurin release](https://github.com/adoptium/temurin25-binaries/releases/tag/jdk-25.0.5%2B8),
SHA-256 `36dc14d797aaff6d89aab302cd053fdba6207dfdcf772052fa7b023a94b0e857`.
Java and WAR binaries belong in ignored `.toolchain/jenkins` or another explicit
local location, not in version control. No system Java installation is needed.

## Explicit invocation

macOS shell, after provisioning the runtime:

```sh
export RJT_LIVE_JAVA="$PWD/.toolchain/jenkins/jdk25/jdk-25.0.5+8/Contents/Home/bin/java"
export RJT_LIVE_WAR="$PWD/.toolchain/jenkins/jenkins-2.580.2.war"
cargo test --test live_jenkins owned_real_jenkins_core_acceptance --locked -- --ignored --nocapture
```

Windows PowerShell, using the actual local JDK path:

```powershell
$env:RJT_LIVE_JAVA = 'C:\path\to\jdk-25\bin\java.exe'
$env:RJT_LIVE_WAR = "$PWD\.toolchain\jenkins\jenkins-2.580.2.war"
cargo test --test live_jenkins owned_real_jenkins_core_acceptance --locked -- --ignored --nocapture
```

The manual `Disposable Jenkins acceptance` GitHub workflow provisions the pinned
WAR and Java and defines macOS/Windows runners. It does not run on ordinary push
or pull-request events. Workflow configuration is not evidence of execution.

## What the test establishes

- Actual core-job discovery, anonymous/API-token reads and invalid-token rejection.
- Never-built/friendly-name fields and successful/failed build snapshots,
  history references, timing and causes.
- Build-parameter detection and a browser-form GET for an encoded fixture job
  under the controller context, with unchanged build history and queue state.
- Missing-crumb and missing-session rejection; production anonymous crumb/cookie
  submission and API-token submission with CSRF protection enabled.
- Production selected-only polling and cancellation through an isolated mock vault.
- Production numbered abort, followed by an observed `ABORTED` result.
- Production cancellation of an exact observed blocked queue ID, followed by
  absence of that queue item and no invented completed build.

Requests have finite timeouts; readiness is limited to 120 seconds and each
observation stage to 45 seconds. Build writes are not retried by the harness.
The owned Unix process group or Windows process tree is terminated and the Java
child reaped on unwind; temporary state is removed. The final test deliberately starts another long-running build, then intentionally
unwinds its controller owner and asserts that the home and listener are gone.
On Unix it also verifies the active shell child and owned process group disappear.
The fixed intentional panic diagnostic is expected, caught test behavior.

Only fixed pass stages are retained in the report. Raw controller logs, generated
API token and fixture user data remain in the temporary home and are removed.
The harness cleanup covers Rust assertion unwind, not power loss or forcible
termination of the test runner. Runtime downloads remain available for reuse.

## Evidence boundaries

Execution results and compatibility corrections are recorded in the cycle review.
One core controller version does not prove folder/multibranch plugins, all Jenkins
versions/permission schemes, real user platform interaction or Windows execution.
Keep those roadmap gaps open until directly exercised.

## Optional verified folder/multibranch profile

The separate `owned_real_jenkins_plugin_discovery_acceptance` test requires
`RJT_LIVE_PLUGINS` pointing to a directory of `.jpi` files named by plugin ID.
The complete allowlist, exact versions, SHA-256 digests and mandatory dependencies
are in [jenkins-plugins.json](../tests/fixtures/jenkins-plugins.json), pinned from
[official update-center metadata](https://updates.jenkins.io/current/update-center.actual.json).
It contains 16 mandatory archives rooted at Folders 6.1107.v31f8955765c8 and
Pipeline: Multibranch 842.v3a_b_59b_57b_e6e, compatible with the pinned core.

Provision the archives explicitly before invoking the test; this Python snippet
works from the repository root with a normal verified TLS setup:

```python
import hashlib, json, pathlib, urllib.request
pin = json.loads(pathlib.Path('tests/fixtures/jenkins-plugins.json').read_text())
directory = pathlib.Path('.toolchain/jenkins/plugins')
directory.mkdir(parents=True, exist_ok=True)
for plugin in pin['plugins']:
    destination = directory / (plugin['id'] + '.jpi')
    with urllib.request.urlopen(plugin['url'], timeout=120) as response:
        body = response.read()
    if hashlib.sha256(body).hexdigest() != plugin['sha256']:
        raise SystemExit('Plugin digest differs from pin: ' + plugin['id'])
    destination.write_bytes(body)
```

Then retain the Java/WAR inputs above and set the directory for this invocation:

```sh
export RJT_LIVE_PLUGINS="$PWD/.toolchain/jenkins/plugins"
cargo test --test live_jenkins owned_real_jenkins_plugin_discovery_acceptance --locked -- --ignored --nocapture
```

Windows PowerShell uses the same command after:

```powershell
$env:RJT_LIVE_PLUGINS = "$PWD\.toolchain\jenkins\plugins"
```

Preflight rejects missing or modified pinned archives before Java starts. Only
allowlisted files are copied to the owned home, copied bytes are checked again,
and bootstrap checks exact active versions before fixture readiness. The core
profile explicitly named above ignores this optional directory and remains
plugin-free. The manual macOS/Windows workflow now has separate core/plugin steps.

The real profile seeds nested folders, identical local leaf names, empty folders
and multibranch containers, an organization/repository hierarchy and branch jobs
using actual plugin factories and name encoding. Independent expected paths
distinguish `feature/one` from a literal `literal%2Fone`, and include Unicode,
spaces and a literal plus in a path segment. It verifies discovery, cancellation,
exact resource limits, readable snapshots/friendly labels, saved/reloaded
selection and selected-only polling. Computed containers are disabled so indexing
does not prune the deliberately seeded jobs. This proves API traversal and job
identity; it does not prove remote SCM scanning, Jenkinsfile checkout/execution
or plugin configuration UI behavior. Those remain separate evidence.

## Optional scoped-permission profile

`owned_real_jenkins_permission_acceptance` selects the separate
[jenkins-permissions.json](../tests/fixtures/jenkins-permissions.json) manifest:
the unchanged sixteen hierarchy plugins plus Matrix Authorization **3.3**.
Use the verified provisioning snippet above with that manifest path, retaining
the same `RJT_LIVE_JAVA`, `RJT_LIVE_WAR` and `RJT_LIVE_PLUGINS` inputs. The same
PowerShell environment assignments apply on Windows. Then explicitly run:

```sh
cargo test --test live_jenkins owned_real_jenkins_permission_acceptance --locked -- --ignored --nocapture
```

This profile denies anonymous Overall/Read. Generated API tokens represent a
synthetic administrator, a reader of two jobs and a builder of one job. Actual
production discovery establishes each inventory; hidden direct reads return 404,
and read-only build submission returns 403 without creating a build. One allowed
submission is subsequently observed as build #1.

A fixed file-signalled control in the owned temporary home revokes/restores only
the reader's access to `rjt-success`. The test waits for saved-grant acknowledgement
before polling. Revocation retains Job/Discover, giving an explicit 403 on the
saved URL. Production polling retains the raw snapshot and last-success time;
acknowledgement cannot mask the uncertain tray state. Recovery observes the same
build without fabricated notifications, submission replay or saved-settings changes.
Unsupported control names fail without modifying grants. Each observation uses
the existing 45-second bound. Readiness authenticates the unique owned fixture
probe; the anonymous denial remains independently tested.

The manual workflow provisions the permission superset, then runs hierarchy and
permission profiles separately. The hierarchy profile still stages only its
sixteen pinned archives and the core profile stages none. Tokens and controller
logs remain temporary; retained output contains fixed stages/version/counts only.
Real macOS execution is recorded in the cycle review. Windows execution, other
authorization schemes and SCM checkout are not established by these tests.

The same permission invocation also exercises queue cancellation. The
administrator submits the intentionally blocked job; the reader observes its
actual queue ID but lacks Cancel permission (422), while the builder cannot read
that job (404). Independent administrator snapshots after each denial retain the
same ID with no completed build. Authorized cancellation acknowledges with 204;
bounded snapshots then prove absence without inventing a completed build. An
explicit subsequent request for the cached retired ID returns 500 on this pinned
Jenkins version: the left-queue cache still resolves the item, but removing it
again fails. The client preserves that failure and never interprets it as success
or automatically retries. These statuses describe the executed version, not every
Jenkins release.

Review also submits a deliberately new item for the same blocked job and observes
a different ID. Requesting cancellation of the retired ID retains the replacement
unchanged; cleanup explicitly cancels that new ID and observes absence. See the
[cycle review](reviews/scoped-queue-cancellation-acceptance.md) for execution and
coverage evidence.

## Hosted execution checkpoint (2026-11-11)

The existing manual workflow was dispatched against exact reviewed revision
`6147c542c0d505662f1b2cd1ad4e27fe433c41e8` on the private verification branch:
[run 42980157450](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42980157450).
Both jobs were confirmed live at dispatch: macOS `130388454107` and Windows `130388454591`; completed results follow below.
This is a separate run from desktop quality/native/coverage/package verification
42978901985. No source or workflow was changed to dispatch it, and the remote
default branch remains unchanged. Follow these exact job handles and inspect
actual stage results before claiming hosted or Windows live-controller acceptance.

The macOS job `130388454107` completed successfully at the reviewed revision.
Its direct job log is retained as `target/hosted-42980157450-macos.log`.
The pinned WAR and plugin profile were verified before execution. All three
explicit tests passed against owned Jenkins 2.580.2 controllers:

- Core: anonymous/API-token reads and invalid-token control, CSRF/session controls,
  successful/failed completion metadata, selected polling/cancellation, numbered
  abort, observed-ID queue cancellation and active-build unwind cleanup.
- Plugin hierarchy: 16 active pinned plugins, nested/empty folders, organization
  and multibranch traversal, encoded slash/percent/Unicode identities, budgets,
  cancellation and saved/reloaded selected polling.
- Scoped permissions: filtered inventories and denied writes without side effects,
  permission revocation/stale observation and recovery without replay, denied
  queue cancellation, authorized removal and retired-ID protection of replacement
  work. Every profile confirms owned controller/home/listener cleanup.

The core test deliberately catches an assertion unwind to verify cleanup; the
expected panic diagnostic is followed by the cleanup pass and successful test
result. This establishes hosted macOS acceptance for these profiles, not all
Jenkins versions or SCM checkout/indexing. Windows results are recorded below.


## Hosted Windows acceptance completed (2026-11-11)

Run 42980157450 is terminal with success on both platforms at exact revision
`6147c542c0d505662f1b2cd1ad4e27fe433c41e8`. Windows job `130388454591` passes
all three profiles against pinned Jenkins 2.580.2 and Temurin 25.0.5+8. Its
completed-job log is retained as `target/hosted-42980157450-windows.log`.

The Windows log explicitly confirms all core, plugin-hierarchy and scoped
permission stages listed above, including production reads/polling, CSRF/token
build submission, success/failure metadata, numbered abort, observed-ID queue
cancellation, all 16 active plugins, encoded branch identities, permission
revocation/recovery without replay and retired-ID replacement protection.
Core active-build assertion-unwind cleanup and each profile's owned controller,
temporary home and listener cleanup pass. Core takes 75.22 seconds, hierarchy
16.78 seconds and permissions 20.78 seconds after compilation.

This closes the outstanding hosted/Windows execution gap for these exact
fixture profiles. It does not establish SCM indexing/checkout, other Jenkins
versions or permission schemes, user notification delivery, login sessions,
desktop coverage or package verification; those have separate evidence gates.

## Local Windows acceptance (2026-11-29)

All three disposable profiles passed again on a Windows x64 MSVC checkout at
`cfed2d0`, including both retired-ID checks and replacement protection. The
scoped administrator fixture now uses the desktop action deadline after a
Windows run exposed a timing-sensitive result. See the
[native Windows review](reviews/windows-retired-queue-cancellation.md).
