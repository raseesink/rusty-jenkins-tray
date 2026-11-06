## Context

See proposal.md. Original JenkinsService reads the job's displayName; its ProjectWrapper conditional returns DisplayName in cases that do not match the checkbox intent. Rust instead stores validated hierarchical name components in selections and JobView.path, uses them for monitor search/title, and keys every action/policy by JobKey. Snapshot JSON fields are already optional for decorative metadata. ConfigStore preserves version-two optional preferences without rewriting on load; Settings publishes only after persistence.

## Goals / Non-Goals

**Goals:** Predictable opt-in friendly names with visible raw identity and no monitoring side effects. Preserve legacy flag when the user opts to replace preferences.

**Non-Goals:** Rename Jenkins projects, change hierarchy/selection keys, use friendly names in credential identities/requests, change activity/alert labels, implement the original conditional bug, or retrieve aliases during project discovery.

## Decisions

- Add Option<String> display_name to JobSnapshot and displayName to the existing snapshot tree request. Missing/null are absent; incompatible types remain InvalidPayload. Retain exact source metadata. Old fixtures/controllers remain readable without it.
- Add show_project_display_names default false to Configuration and optional version-two JSON. Version-one/older version-two default false without rewriting. Use existing atomic update semantics; Presentation checkbox rolls back visibly on failure and preserves unrelated drafts. No-op edits do not write.
- Derive the title from immutable JobView and the preference: a trimmed, nonempty, control-free alias of at most 512 Unicode scalar values replaces only the known leaf component. Do not split slash-containing aliases or alter parents. Absent/invalid/identical aliases fall back to the full raw path. Friendly titles additionally display a muted raw Project path label; searches match both visible titles and raw hierarchy when enabled, raw hierarchy only when disabled.
- Stale snapshots may retain their known alias, just as they retain build details, with existing stale/error indication. A newer accepted snapshot without an alias immediately falls back to raw. No alias is written into selections or used as a job/action identity.
- Extend the existing update-preference fast path to locally apply combinations of update-check/display-name changes. Compare the entire candidate configuration so mixed server/polling/notification edits still use existing publication. Pure name preference changes preserve accepted reports, worker revisions, acknowledgements, activity, pending actions and alert validity.
- Decode showProjectDisplayNameInMainUI into the candidate boolean, remove ProjectDisplayNames notice, and copy the preference only through the existing explicit replacement choice. Keep original serialized project displayName ignored: it may be stale and new snapshots provide authoritative metadata. Update import choice wording to include display names.

## Risks / Trade-offs

- Aliases can collide or contain slashes → keep raw hierarchy visible and URL keys unchanged; verify independent actions for similarly named jobs.
- Arbitrary alias text can harm readability → plain text only, bounded length/control rejection and raw fallback. This is not HTML rendering or an identity change.
- Preference edits can accidentally invalidate monitoring → assert no refresh, report/acknowledgement/activity or pending target changes, including combined local preferences and suspended-store failures.

## Migration Plan

Read old settings unchanged; write the new field only on accepted updates. No persisted job metadata migration or secret copying. Verify both themes/minimum window, real loopback metadata reads, full 100% production line/function/region/native smoke gate and actual native fixture captures. Windows runtime/live Jenkins evidence remains separate.
