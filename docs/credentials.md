# Controller credentials

`credentials::CredentialVault::native()` explicitly selects macOS Keychain or Windows Credential Manager. It does not change keyring's global default store or fall back to an in-memory/file store. Construction alone does not read a credential; operations can fail if the secure store is locked or unavailable.

`Credentials::new(username, token)` rejects blank fields, username colons and control characters. Unicode and significant non-control text are preserved. Both fields have redacted Debug output and zeroizing owned storage. Public credentials have no Serialize implementation. The private codec stores a version-one username/token JSON blob as native secret bytes, not in application settings.

Operations:

- `save(controller, credentials)` creates/replaces the controller's pair.
- `load(controller)` returns Some(pair), None for a genuine missing entry, or an explicit error.
- `delete(controller)` deletes the pair; deleting an absent entry succeeds.
- `client(controller, timeout)` creates a Jenkins client using the saved pair or anonymous access for genuine absence. Credential errors and client setup errors are distinguishable; a locked/corrupt store never silently becomes anonymous access.

Identity uses the shared normalized controller directory URL and fixed service `RustyJenkinsTray.credentials.v1`. The native account is `controller:` followed by a lowercase hexadecimal SHA-256 digest of that URL's UTF-8 bytes. This keeps case-sensitive URL contexts independent even though [Windows credential target names ignore case](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw), and bounds native account-name length. Different origins/context directories have independent credentials. Changing an endpoint does not implicitly copy its credentials. The future settings/application workflow must explicitly manage removal, reauthentication and cleanup; there is no cross-resource transaction with the non-secret configuration store yet.

The application worker must serialize operations on a controller. `with_store` is explicit dependency injection used for isolated tests; production must select the native provider. Owned strings in the vault and Jenkins client, encoded payload buffers, decoded fields and retrieved buffers zeroize on drop. Native libraries and reqwest may make their own copies, so this is not a claim about every allocation in the process.

Native verification is a separate explicit command because it creates a generated disposable secure-store item:

```sh
cargo test --test credentials_native --locked -- --ignored
```

It verifies absence, save, fresh-provider readback, replacement, deletion and case-distinct context identities under a unique `.invalid` controller identity, with cleanup on failure. It passed against real macOS Keychain locally. Windows CI is configured to run it but has not executed. Deterministic tests use isolated keyring stores for corruption/errors and real loopback HTTP for authentication; no existing user credentials are searched or modified.
