# Jenkins read client

`jenkins::JenkinsClient` reuses a blocking HTTP transport. Construct it with a controller URL, optional `(username, API token)`, and a positive timeout. Run its calls on a worker thread; do not call it from the desktop event loop or inside an async runtime.

- `children(resource_url)` returns the immediate child entries for a controller or folder, including names, URLs, and optional Jenkins classes. It does not recurse yet.
- `snapshot(job_url)` returns color, optional queue identity, queue stuck state, queue reason and optional last/last successful/last failed build metadata. `snapshot.status()` converts Jenkins colors into the portable status consumed by the tray renderer.
- `with_transport` accepts additional roots for HTTPS controllers and supports system, direct or explicit proxy routing. The client merges the roots with system trust and verifies the certificate chain and hostname. The desktop uses the standard constructor and follows platform trust.
- `discover(max_resources)` traverses the configured controller's folders, workflow multibranch projects and organization folders, using missing color as a fallback for custom containers. It returns unique leaf jobs with a vector of ancestor/local name components in depth-first server order. Encoded branch URLs are preserved; a slash inside a branch name remains within one name component.

Resource URLs must stay on the configured HTTP(S) origin and under its context directory. A base of `https://ci.example/jenkins` means the `/jenkins/` directory, not `/`. Existing percent escapes in branch/job URLs are preserved. Credentials in URLs, queries, and fragments are rejected. Use HTTPS when configuring authenticated servers.

The JSON API uses explicit tree filters. Missing builds stay absent; missing optional build metadata is represented by `Option`, rather than fabricated values. Unknown fields and job classes are retained/tolerated for plugin compatibility.

Queue snapshots request `queueItem[id,stuck,why,inQueueSince]`. The optional `id` retains exact unsigned 64-bit integers, including zero. Missing or null IDs remain absent and incompatible values produce `InvalidPayload`. Missing, null and non-string reasons leave the rest of the queue item readable. The client reads `inQueueSince` as an optional positive Unix timestamp in milliseconds. The monitor displays it when it can represent the date in UTC. Identity does not change health, running state or history. Cancellation requires a current eligible observation and explicit [desktop confirmation](desktop.md#cancel-an-observed-queued-build).

Snapshots also request `property[_class]` and `buildable`. The client retains
the presence of the exact Jenkins core parameter property and an optional
buildability flag. Jenkins serves the parameter fields to the browser.

Errors are closed variants: InvalidUrl, InvalidTimeout, Http(status), Transport, InvalidPayload, BodyTooLarge. Transport covers initialization, connection, TLS, truncated response, and timeout failures. Errors contain no URLs, credentials, or server response text. Responses are limited to four MiB; redirects are reported as HTTP failures so tokens cannot follow them to another server.

Discovery validates every destination, including leaves, against the controller context. Normalized directory URLs are deduplicated; controller self-links and cycles terminate. The first depth-first encounter owns metadata/path. The budget counts unique controller/container/leaf URLs; duplicates are free. Zero forbids even the controller read. DiscoveryError is either Read(redacted read error) or LimitExceeded; an unreadable subtree or exhausted budget never returns a successful partial list. Directory slashes, default ports and URL dot segments are normalized; not all possible server-side URL aliases are resolved.

Polling, persistent selection/credentials, causes/culprits and richer build detail, job actions, native tray/UI, and platform delivery are still required.

## Build submission

`JenkinsClient::trigger_build` posts once to the validated job's `build?delay=0sec` endpoint. It retains the controller context and encoded job path and refuses redirects. HTTP 201/202 indicate acceptance. Other statuses stay typed; a POST transport failure is `TriggerError::Uncertain`, because Jenkins may already have queued the build. Automatic HTTP retries are disabled.

Saved credentials are username/API token pairs and use Jenkins' documented CSRF exemption. Genuine anonymous access first fetches `crumbIssuer/api/json` and retains the transient session cookie for the crumb-bearing POST. Only crumb 404 permits a crumb-free attempt. Preparation errors, malformed/reserved headers and bodies over 64 KiB prevent POST. Tokens, crumbs, cookies, response bodies and raw URLs are absent from returned errors. Application-owned crumb bodies and strings zeroize on drop. HTTP libraries may copy headers and cookies; session cookies remain in the client's in-memory HTTP cookie store and none are persisted. The production action creates a fresh client per submission.

Each HTTP operation has the existing positive timeout (10 seconds in the desktop action), with certificate validation enabled. Anonymous preparation plus submission can take up to two request timeouts; native credential-store interaction may take longer. See [Jenkins CSRF protection](https://www.jenkins.io/doc/book/security/csrf-protection/) and [remote API submission](https://www.jenkins.io/doc/book/using/remote-access-api/).

## Queue cancellation

`JenkinsClient::cancel_queue_item(id)` posts once to the configured controller's `queue/cancelItem?id=<decimal ID>` endpoint. It takes no job URL or build options. IDs must be positive and fit Jenkins' signed 64-bit `long` (maximum 9223372036854775807); zero and larger unsigned observations return `TriggerError::InvalidQueueId` before any networking. This does not alter read-side ID decoding.

The same controller API-token or anonymous crumb/session rules, bounded preparation, timeout, TLS verification and no-retry policy apply. Only HTTP 204 acknowledges cancellation, matching [Jenkins Queue.doCancelItem](https://github.com/jenkinsci/jenkins/blob/master/core/src/main/java/hudson/model/Queue.java). A 404 remains `Http(404)`: the item may have left the queue or be unreadable, so it does not prove cancellation. Other statuses, including 200/202 and redirects, remain HTTP failures; redirects are never followed. POST timeout/response loss remains `Uncertain` without replay. No fallback can stop a build or cancel a replacement item, and no monitored state is rewritten by the client.

This API and the desktop source adapter are exercised with loopback fixtures. Desktop confirmation/shared action admission have widget and worker tests; live Jenkins cancellation and Windows runtime verification remain outstanding.

## Build investigation metadata

The snapshot requests `culprits[fullName]` for the latest, last successful and last failed builds. It also requests `lastBuild.actions[causes[shortDescription,userName,upstreamProject,upstreamBuild]]`. These values arrive with the rest of the snapshot.

Null/missing lists and null entries are tolerated; unrelated plugin action fields are ignored. Wrong non-null types in known fields still fail as invalid payload. Negative or out-of-u64 estimated durations become unavailable while valid nonnegative millisecond values are preserved; invalid estimate types fail. Missing provenance remains absent rather than inferred from status.

`trigger_build_with_options(resource, options)` keeps the same validated absolute resource policy and one-shot build endpoint. Nonempty job `token` and `cause` fields use reqwest's form encoder in the POST body; they are omitted from the URL. The compatibility `trigger_build(resource)` supplies no options. Controller API-token Basic authentication still uses the documented CSRF exemption, while anonymous requests still obtain and send a crumb/session even when a job token is present. See [Jenkins remote access](https://www.jenkins.io/doc/book/using/remote-access-api/) and [scripted-client CSRF rules](https://www.jenkins.io/doc/book/security/csrf-protection/).
