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

The version-one JSON format contains server/selection arrays, never password or token fields:

```json
{
  "version": 1,
  "servers": [{
    "url": "https://ci.example/jenkins/",
    "display_name": "Production",
    "selected": [{
      "relative_url": "job/repo/job/feature%2Fmain/",
      "path": ["repo", "feature/main"]
    }]
  }]
}
```

Unknown fields and unsupported versions are rejected. Loaded controller and selection data passes through normal validation; malformed files are not silently overwritten. Native credential storage and the desktop default settings path/server editor are implemented; legacy import, credential lifecycle controls remain required work. The desktop now discovers and selects projects from Settings; choices are preserved when a job is absent from discovery.

The store creates missing parent directories and uses atomicwrites to sync a temporary file and replace the destination in the same directory. Readers see complete old or new JSON. Failed mutations never write; save failures retain old in-memory state. A filesystem error after replacement (for example a directory-sync error) can leave a complete new file on disk, so reopen the store to resolve uncertain disk state after a storage error.

Own one writable store per path. Cross-process locking and multiple-application-instance policy belong to the desktop lifecycle cycle. Tests exercise actual local files; Windows CI is configured but has not run.
