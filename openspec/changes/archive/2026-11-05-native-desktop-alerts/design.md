## Context

See proposal.md for motivation. Desktop already produces filtered Notification values and retains 100 recent events. NotificationSettings currently controls activity recording. Version-two configuration can gain a defaulted independent delivery section without rewriting older files on read. Native startup assembles live services, while smoke is isolated. mac-usernotifications 0.3.1 safely wraps UserNotifications, checks bundle identity and supports explicit authorization; Windows 0.62.2 is already a transitive dependency.

## Goals / Non-Goals

**Goals:** Real macOS/Windows delivery adapters, durable opt-in settings and a responsive, bounded, injectable delivery boundary with no project-source coverage exclusions.

**Non-Goals:** Notification click actions, custom sounds, release installers or a claim that OS acceptance guarantees a banner under Focus/Do Not Disturb. Real positive delivery requires OS permission; tests must state its verification limit.

## Decisions

- Add independent DeliverySettings { enabled, sound }, default false/false, as an optional defaulted version-two document section. Legacy version one also defaults off. Keep activity-only UI/policy unchanged; native delivery consumes its filtered events. Preference-only changes compare controller settings, not just activity fields, to avoid extra polling.
- Use a persistent single worker with a 32-entry nonblocking queue, injected backend and typed permission/result updates. Check authorization before sending; prompt only for Allow. Generation-tag sends so configuration changes invalidate backlog. Stop flag plus wake command discards queued work and permits nonblocking lifecycle polling before join. Bound result feedback to 32 entries too, preserve permission-operation completion and retain warnings until an explicit check. No automatic retries.
- Bound/sanitize notification title/body and omit controller URLs and raw build descriptions. Use fixed test content. Render native delivery errors in monitor and Settings without raw OS errors.
- macOS uses mac-usernotifications with futures-lite/futures-timer to bound authorization/settings/send waits to five seconds. Unbundled API calls fail explicitly. Blocking waits belong only on the delivery worker; eframe continues pumping the main event loop. Sound uses the OS default. Never modify another application's identity or permission state.
- Windows uses safe WinRT APIs from windows 0.62.2 and a current-user AppUserModelId registration through winreg on explicit Allow. Query ToastNotifier.Setting and escape toast XML. Windows notification setup does not have the same prompt model as macOS; denied settings require the OS Settings UI.
- Inject services only for normal startup; smoke supplies no native alert backend. Test native macOS unbundled failure paths without prompts and query-only signed-bundle integration where feasible. Native adapters remain in production coverage. Windows source/checks remain subject to a Windows runtime/CI run, not inferred from macOS results.

## Risks / Trade-offs

- [OS timeout leaves a permission prompt open] → report timeout rather than denial; permit a later Check, and keep shutdown bounded.
- [Focus/settings suppress presentation] → UI reports permission/request outcomes, not a claim of visible delivery.
- [Disabling cannot retract an in-flight OS request] → invalidate queued work only and document this limit.
- [Large refresh floods delivery] → cap queue; preserve in-app activity and show a redacted overflow rather than blocking or replaying.

## Migration Plan

Read old documents without writing them. Successful edits retain version two and add explicit delivery settings. Rollback to an older executable requires removing the new delivery section because old readers reject unknown fields; retain a settings backup when downgrading.
