## Context

See proposal.md. `run_with` prepares settings/vault/workers before the native event loop and currently permits duplicates. `ConfigStore` atomically replaces JSON but explicitly requires a single writer. The existing native shell supports hidden-window logic and tray-driven Open; smoke always starts visible. The original installer creates a per-user Startup shortcut. This cycle establishes the runtime prerequisites for equivalent explicit registration on both target platforms.

## Goals / Non-Goals

**Goals:** One cooperating native session per resolved settings file, safe background duplicate exits and observable hidden-start lifecycle.

**Non-Goals:** Login registration, cross-process focus/IPC, protection against noncooperating editors, network filesystems without locking semantics, hard-link aliases or hostile directory replacement.

## Decisions

- Use stable `std::fs::File::try_lock` (available in the pinned compiler) with a read/write handle retained in a non-clone guard. Normal guard drop explicitly unlocks before closing, so a concurrent child spawn temporarily inheriting the handle cannot delay normal release; process termination still relies on OS cleanup. This provides OS release on crash and avoids stale PID files, port collisions and a new native dependency. Distinguish contention from storage errors; never treat a lock failure as permission to start unlocked.
- Normalize the chosen configuration once: absolute path, canonical parent, and canonical file if it exists. Create missing parent directories first; reject dangling configuration symlinks. Retain the resolved path for subsequent settings I/O. Place a stable adjacent `<filename>.instance.lock` artifact and never remove it, avoiding split-inode races during normal release. Reject nonregular/symlink lock artifacts and do not truncate file contents. Reserve resolved configuration filenames ending in `.instance.lock` (ignoring ASCII case), including symlink aliases, so a second cooperating settings writer cannot replace the live artifact inode. Validate required bundle identity before ownership or duplicate admission.
- Scope ownership per settings target to allow independent intentional custom configurations. Ordinary duplicates report AlreadyRunning and advise tray Open; background duplicates return success. Both return before prepare. Keep the guard in the launcher across the entire event loop and cleanup, including errors.
- Add --background with default false, set initial viewport visibility and desktop visibility consistently, and create the tray before retaining the hidden session. Existing tray-update failure reveals the window. Do not perform persistent registration as part of launching.
- Extend smoke with initial-hidden evidence. The background fixture opens at the first phase before the normal capture, then follows the existing animation/hide/reopen/shutdown checks. Exempt only fixture mode from real ownership, not production code from coverage.
- Test actual file contention across handles/processes, recovery after killed owner, alias resolution, no configuration mutation and distinct paths. Launcher injection verifies admission precedes parsing/services and ownership outlives the event loop. An additional ignored native background smoke is included in the existing coverage script's desktop smoke selection.

## Risks / Trade-offs

- A lock file remains after exit → intentional stable artifact; its existence does not indicate a running process and must not be deleted to bypass a live owner.
- Paths can be moved or changed externally → resolve once for a session; external hard links and noncooperating writers remain outside the guarantee.
- No cross-process focus → interactive duplicate error directs users to tray Open; startup safety does not require IPC.
- Windows execution is unavailable locally → portable APIs and CI gates provide implementation intent, not runtime proof. Keep that limitation explicit.

## Migration Plan

No settings-schema change. The first ordinary launch may create its parent directory and lock artifact. Rollback can run older binaries but removes cooperating single-owner guarantees. Login registration remains a subsequent cycle.
