# Persistent project configuration

`config::Configuration` validates controller settings and monitoring choices in memory. `config::ConfigStore::open(path)` loads them from disk; only a missing file initializes an empty configuration. Empty paths and paths without a destination filename are rejected at open. `store.update(|config| ...)` stages edits on a clone and atomically saves them before publishing the new in-memory state.

Operations:

- `add_server(url, display_name)` returns a normalized directory URL; duplicates are rejected.
- `edit_server(old_url, new_url, display_name)` preserves selections as relative job paths when the controller endpoint changes.
- `remove_server(url)` removes that controller and its choices.
- `set_selected(server, discovered_jobs, selected)` selects/unselects one job or a batch. Pass the full discovery result to select all. Unmentioned saved choices remain unchanged, including jobs temporarily absent from discovery.
- `clear_selected(server)` clears every choice for that controller, including absent jobs.
- `servers()` exposes a read-only map of display names and selected relative paths/name components. Combine the controller directory URL and relative job path when polling. Embedded branch slashes remain within their name component and encoded URL path.

Each operation validates URLs with the same origin/context rules as the Jenkins client. Controller roots cannot be selected as jobs; name paths must contain nonempty components. Invalid batches and rejected server edits do not partially change configuration. Use ConfigStore updates to get persistence and rollback across multiple operations.

The store reads legacy version-one files with default event filters and writes version two after a successful edit. Version two retains server/selection arrays and explicit notification preferences, never password or token fields:

```json
{
  "version": 2,
  "servers": [{
    "url": "https://ci.example/jenkins/",
    "display_name": "Production",
    "selected": [{
      "relative_url": "job/repo/job/feature%2Fmain/",
      "path": ["repo", "feature/main"]
    }]
  }],
  "notifications": {
    "enabled": true,
    "muted": ["started"]
  },
  "delivery": {
    "enabled": false,
    "sound": false
  }
}
```

Unknown fields and unsupported versions are rejected. Loaded controller and selection data passes through normal validation; malformed files are not silently overwritten. Native credential storage and the desktop default settings path/server editor are implemented; legacy import remains required work. Explicit native credential controls are available in Settings. The desktop now discovers and selects projects from Settings; choices are preserved when a job is absent from discovery.

The store creates missing parent directories and uses atomicwrites to sync a temporary file and replace the destination in the same directory. Readers see complete old or new JSON. Failed mutations never write; save failures retain old in-memory state. A filesystem error after replacement (for example a directory-sync error) can leave a complete new file on disk, so reopen the store to resolve uncertain disk state after a storage error.

## Private Jenkins certificate authorities

For a saved HTTPS server, open **Settings → HTTPS trust → Add CA certificate**.
Paste one public CA certificate in PEM format, up to 32 KiB, and choose
**Review certificate**. Compare the displayed SHA-256 fingerprint with a value
from your Jenkins administrator before choosing **Save CA certificate**.
The same section shows the saved fingerprint and offers replacement and removal.

The trust root applies to polling, project discovery and build actions for the
saved address, including its Jenkins context path. TLS still checks the
hostname and certificate chain. Removing the certificate restores platform
trust. Changing the server address clears its additional certificate and a
display-name edit preserves it. Legacy imports use platform trust.

The optional server field `ca_certificate_pem` stores a copy of the public
certificate in version-two settings. Older settings default to platform trust.
For a downgrade to a strict reader that predates the field, remove the
certificate in Settings or remove the field from a backup copy first.

Own one writable store per path. The desktop now takes an OS-backed exclusive guard before opening its resolved settings target and retains it through shutdown; duplicate launches never open a second store. The adjacent `.instance.lock` file remains after exit and must not be deleted to bypass a live owner. Direct `ConfigStore` consumers and external editors do not participate in that protocol. See [desktop lifecycle](desktop.md). Tests exercise actual local files and child-process locking/recovery; Windows CI is configured but has not run.

Notification event IDs are `started`, `successful`, `regressed`, `fixed`, `improved`, `still_failing`, `still_unstable` and `aborted`. Version two requires the notification object and both fields; unknown kinds/fields and wrong types are rejected. Version one permits only its original fields, loads with recording enabled/no muted kinds, and is left unchanged on open. The next successful mutation writes version two atomically. Older binaries reject version-two documents; keep an older-format copy when planning a downgrade. Activity entries and build acknowledgements remain session-only. Each selected project accepts an optional boolean `acknowledged`, defaulting to false in version one and two. Project acknowledgements persist atomically in version two; endpoint/name edits retain them and deselection/removal discards them. Older readers that reject this field require an exported copy with the field removed before downgrade.

The independent version-two `delivery` section controls desktop alerts and default notification sound. It is optional when reading old version-two files and defaults to false/false; once present both boolean fields are required and unknown fields are rejected. Version one also defaults delivery off. Successful edits write the explicit section without changing the version. Alert/sound choices persist but OS authorization remains managed by the operating system, not the JSON file. Binaries from before native-alert support reject the new section; remove it from a backup copy before downgrading.

`refresh_interval_seconds()` returns the validated automatic delay. `set_refresh_interval_seconds(seconds)` accepts 1..=1000000; use it through ConfigStore for durable updates. Version-two JSON includes `refresh_interval_seconds`; version-one and older version-two documents without it default to 15 and open without rewriting. Malformed or out-of-range values fail explicitly. To roll back to an older executable whose strict decoder predates this optional field, remove only this field from the file first.

`automatic_update_checks()` returns whether configured builds should check automatically at startup and hourly. `set_automatic_update_checks(bool)` changes that preference; use ConfigStore for persistence. Version-one and older version-two documents default to true without being rewritten. Version-two saves include the strict boolean `automatic_update_checks`; null, non-booleans and duplicates are rejected. Before downgrading to an older strict executable, remove only this optional field from a backup copy of the settings file. This preference does not configure a release feed or change Jenkins polling.

The monitor saves Compact or Table in the optional version-two `monitor_layout`
field as `compact` or `table`. Selecting Detailed removes the field. Version-one
files open in Detailed. Version-two files without `monitor_layout` restore Compact
if the earlier `compact_monitor` flag is true and Detailed otherwise. An explicit
`monitor_layout` takes precedence. Legacy preference imports preserve the current
layout. Before downgrading to a strict reader that predates `monitor_layout`,
select Detailed or remove the field from a backup copy of the settings file.
