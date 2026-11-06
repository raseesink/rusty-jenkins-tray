# Disposable real Jenkins acceptance

This explicit test starts a **new, owned loopback controller** under `/rjt/` with
a temporary home and synthetic core jobs. It never accepts a controller URL,
uses user settings or touches native vault entries. Default `cargo test` and
native smoke do not download or start Jenkins.

The controller deliberately permits anonymous operations, with a synthetic user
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
cargo test --test live_jenkins --locked -- --ignored --nocapture
```

Windows PowerShell, using the actual local JDK path:

```powershell
$env:RJT_LIVE_JAVA = 'C:\path\to\jdk-25\bin\java.exe'
$env:RJT_LIVE_WAR = "$PWD\.toolchain\jenkins\jenkins-2.580.2.war"
cargo test --test live_jenkins --locked -- --ignored --nocapture
```

The manual `Disposable Jenkins acceptance` GitHub workflow provisions the pinned
WAR and Java and defines macOS/Windows runners. It does not run on ordinary push
or pull-request events. Workflow configuration is not evidence of execution.

## What the test establishes

- Actual core-job discovery, anonymous/API-token reads and invalid-token rejection.
- Never-built/friendly-name fields and successful/failed build snapshots,
  history references, timing and causes.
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
