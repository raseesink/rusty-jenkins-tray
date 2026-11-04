# Jenkins read client

`jenkins::JenkinsClient` reuses a blocking HTTP transport. Construct it with a controller URL, optional `(username, API token)`, and a positive timeout. Run its calls on a worker thread; do not call it from the desktop event loop or inside an async runtime.

- `children(resource_url)` returns the immediate child entries for a controller or folder, including names, URLs, and optional Jenkins classes. It does not recurse yet.
- `snapshot(job_url)` returns color, queue stuck state, and optional last/last successful/last failed build metadata. `snapshot.status()` converts Jenkins colors into the portable status consumed by the tray renderer.
- `with_builder` accepts a reqwest builder for enterprise trust roots/proxies while enforcing timeout, redirect refusal, and TLS certificate/hostname verification.
- `discover(max_resources)` traverses the configured controller's folders, workflow multibranch projects and organization folders, using missing color as a fallback for custom containers. It returns unique leaf jobs with a vector of ancestor/local name components in depth-first server order. Encoded branch URLs are preserved; a slash inside a branch name remains within one name component.

Resource URLs must stay on the configured HTTP(S) origin and under its context directory. A base of `https://ci.example/jenkins` means the `/jenkins/` directory, not `/`. Existing percent escapes in branch/job URLs are preserved. Credentials in URLs, queries, and fragments are rejected. Use HTTPS when configuring authenticated servers.

The JSON API uses explicit tree filters. Missing builds stay absent; missing optional build metadata is represented by `Option`, rather than fabricated values. Unknown fields and job classes are retained/tolerated for plugin compatibility.

Errors are closed variants: InvalidUrl, InvalidTimeout, Http(status), Transport, InvalidPayload, BodyTooLarge. Transport covers initialization, connection, TLS, truncated response, and timeout failures. Errors contain no URLs, credentials, or server response text. Responses are limited to four MiB; redirects are reported as HTTP failures so tokens cannot follow them to another server.

Discovery validates every destination, including leaves, against the controller context. Normalized directory URLs are deduplicated; controller self-links and cycles terminate. The first depth-first encounter owns metadata/path. The budget counts unique controller/container/leaf URLs; duplicates are free. Zero forbids even the controller read. DiscoveryError is either Read(redacted read error) or LimitExceeded; an unreadable subtree or exhausted budget never returns a successful partial list. Directory slashes, default ports and URL dot segments are normalized; not all possible server-side URL aliases are resolved.

Polling, persistent selection/credentials, causes/culprits and richer build detail, job actions, native tray/UI, and platform delivery are still required.
