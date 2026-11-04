# Jenkins read client

`jenkins::JenkinsClient` reuses a blocking HTTP transport. Construct it with a controller URL, optional `(username, API token)`, and a positive timeout. Run its calls on a worker thread; do not call it from the desktop event loop or inside an async runtime.

- `children(resource_url)` returns the immediate child entries for a controller or folder, including names, URLs, and optional Jenkins classes. It does not recurse yet.
- `snapshot(job_url)` returns color, queue stuck state, and optional last/last successful/last failed build metadata. `snapshot.status()` converts Jenkins colors into the portable status consumed by the tray renderer.
- `with_builder` accepts a reqwest builder for enterprise trust roots/proxies while enforcing timeout, redirect refusal, and TLS certificate/hostname verification.

Resource URLs must stay on the configured HTTP(S) origin and under its context directory. A base of `https://ci.example/jenkins` means the `/jenkins/` directory, not `/`. Existing percent escapes in branch/job URLs are preserved. Credentials in URLs, queries, and fragments are rejected. Use HTTPS when configuring authenticated servers.

The JSON API uses explicit tree filters. Missing builds stay absent; missing optional build metadata is represented by `Option`, rather than fabricated values. Unknown fields and job classes are retained/tolerated for plugin compatibility.

Errors are closed variants: InvalidUrl, InvalidTimeout, Http(status), Transport, InvalidPayload, BodyTooLarge. Transport covers initialization, connection, TLS, truncated response, and timeout failures. Errors contain no URLs, credentials, or server response text. Responses are limited to four MiB; redirects are reported as HTTP failures so tokens cannot follow them to another server.

The next discovery cycle will validate/traverse child URLs, handle folder and multibranch classes, detect cycles/duplicates, and report partial discovery failures explicitly. Polling, persistent selection/credentials, causes/culprits and richer build detail, job actions, native tray/UI, and platform delivery are still required.
