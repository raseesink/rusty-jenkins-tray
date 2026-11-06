# Launch at login

In Settings, **Start at login** offers **Check login launch**. Nothing is registered by opening the application, Settings or this section. Inspection distinguishes not configured, configured for this app/settings, a recognized different installation/settings target, and unrecognized content.

Use **Enable login launch** after an absent entry is confirmed, or **Disable login launch** for this exact inspected target. If a recognized prior installation is registered, **Replace login launch** shows its app and settings paths beside the current target. **Confirm login replacement** deliberately replaces it; **Keep existing login launch**, leaving Settings, Hide or Quit discards an undispatched confirmation. Foreign content is preserved; inspect the operating-system entry directly before removing an unrelated/manual registration.

The entry stores only the captured executable and absolute settings path with `--background --config PATH`. It contains no Jenkins controller data or credentials. It does not add a configuration JSON boolean. Current OS storage is the source of registration state, and the existing per-settings ownership protocol prevents duplicate background sessions from competing with a running monitor. Moving the app or choosing another configuration requires a new inspection and deliberate replacement.

Changes apply to a later login and do not start, restart or stop the current monitor. **Configured for login** describes the stored entry; it does not prove OS permission or that a login session actually executed it. Check OS startup controls if a configured entry does not launch.

## macOS

Run the expected Rusty Jenkins Tray `.app` bundle from a location you intend to keep. Unbundled development executables cannot enable registration. The application writes only `~/Library/LaunchAgents/org.rustyjenkinstray.login.plist`, using an argument array with `--background --require-bundle --config PATH`, `RunAtLoad` and the Aqua session restriction. It does not use a shell, KeepAlive or immediate launchctl bootstrap/unload. This preserves the existing macOS 11 packaging baseline. See [Apple's per-user agent model](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingLaunchdJobs.html).

Reads are bounded to 16 KiB of UTF-8 and reject symlinks, directories, oversized files and invalid encoding. Writes publish a complete file atomically. Disable removes only the exact inspected current entry. The generated fixture was parsed successfully by native `plutil`; no real login session was initiated by the tests.

## Windows

The app uses its `org.rustyjenkinstray.login` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, never machine-wide startup or RunOnce. It quotes executable/settings paths for direct execution without cmd.exe, preserves normal drive/UNC and Unicode paths and normalizes extended drive/UNC prefixes. The command is limited to 260 UTF-16 code units; quote/control/percent/device ambiguities and unsupported paths are rejected. Components with leading/trailing ASCII spaces, trailing periods or reserved DOS device names are rejected so removing an extended prefix cannot retarget the command. Extract portable packages to a location you intend to retain before configuring startup. See [Microsoft's Run-key contract](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys).

Only the application value is changed, and only supported bounded REG_SZ content is read. Task Manager or system policy can prevent a stored Run entry from launching; this UI does not override those controls. The Windows module and disposable-registry tests compile against real dependencies; actual Windows registry/runtime and login-session execution remain unverified locally.

## Failures and verification

Management runs on a background thread with one outstanding command. Accepted writes finish through navigation/hide and responsive Quit. Changes do not start Jenkins builds or refresh monitoring. Failures clear the cached inspection and require another Check rather than automatically retrying a mutation.

Cooperating mutations share a separate ownership gate under the OS application configuration directory. The full inspected value is compared again before mutation and read back afterward. A changed value, held gate or failed readback cannot be reported as a successful change. Noncooperating external edits during the native write itself are outside that serialization guarantee.

Tests use disposable files/registry paths and fixture services. Smoke does not construct a registration service, and the [native Settings preview](screenshots/login-launch-settings.png) uses an in-memory store. No test or preview registers the development checkout in the user's startup locations.
