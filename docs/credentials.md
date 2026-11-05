# Controller credentials

`credentials::CredentialVault::native()` explicitly selects macOS Keychain or Windows Credential Manager. It does not change keyring's global default store or fall back to an in-memory/file store. Construction alone does not read a credential; operations can fail if the secure store is locked or unavailable.

`Credentials::new(username, token)` rejects blank fields, username colons and control characters. Unicode and significant non-control text are preserved. Both fields have redacted Debug output and zeroizing owned storage. Public credentials have no Serialize implementation. The private codec stores a version-one username/token JSON blob as native secret bytes, not in application settings.

Operations:

- `save(controller, credentials)` creates/replaces the controller's pair.
- `load(controller)` returns Some(pair), None for a genuine missing entry, or an explicit error.
- `delete(controller)` deletes the pair; deleting an absent entry succeeds.
- `client(controller, timeout)` creates a Jenkins client using the saved pair or anonymous access for genuine absence. Credential errors and client setup errors are distinguishable; a locked/corrupt store never silently becomes anonymous access.

Identity uses the shared normalized controller directory URL and fixed service `RustyJenkinsTray.credentials.v1`. The native account is `controller:` followed by a lowercase hexadecimal SHA-256 digest of that URL's UTF-8 bytes. This keeps case-sensitive URL contexts independent even though [Windows credential target names ignore case](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw), and bounds native account-name length. Different origins/context directories have independent credentials. Changing an endpoint does not implicitly copy its credentials. Settings now exposes presence, replacement and explicitly confirmed Forget controls for saved controllers. Credential entry starts empty, the API token is masked, and retrieved native secrets are never prefilled. Saving credentials and saving server details are independent actions. Endpoint edits never copy credentials; server removal keeps the address-scoped entry unless it is explicitly forgotten first. Forget always targets the saved address, even while the URL draft has changed. There is no cross-resource transaction with the non-secret configuration store.

Credential mutations are serialized on a dedicated command worker. Polling/discovery resolve credentials on their background workers; a successful credential change requests fresh discovery and monitoring revisions. `with_store` is explicit dependency injection used for isolated tests; production must select the native provider. Owned strings in the vault and Jenkins client, encoded payload buffers, decoded fields and retrieved buffers zeroize on drop. Native libraries and reqwest may make their own copies, so this is not a claim about every allocation in the process.

Native verification is a separate explicit command because it creates a generated disposable secure-store item:

```sh
cargo test --test credentials_native --locked -- --ignored
```

The two tests verify absence, save, fresh-provider readback, replacement, deletion, case-distinct context identities and asynchronous worker save/presence/forget under a unique `.invalid` controller identity, with cleanup on failure. It passed against real macOS Keychain locally. Windows CI is configured to run it but has not executed. Deterministic tests use isolated keyring stores for corruption/errors and real loopback HTTP for authentication; no existing user credentials are searched or modified.

Owned username/token drafts zeroize on submission, controller switches, discard, leaving/hiding Settings and exit. Sensitive widget undo history is cleared after each frame. Credential mutations block controller edits/removal until completion. Quit finishes accepted writes in order before joining the credential worker; native authorization cannot be forcibly interrupted. UI framework, HTTP and OS libraries may make transient copies outside application-owned buffers. The [masked fixture form](screenshots/authentication.png) is a real app-viewport capture using an injected backend; it does not access user credentials.
