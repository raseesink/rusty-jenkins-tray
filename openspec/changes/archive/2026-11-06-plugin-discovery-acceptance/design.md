## Context

See proposal.md. The owned Jenkins harness already verifies the WAR, creates a temporary loopback /rjt controller and reaps its process group/tree on failure. JenkinsClient discovery recognizes folder/multibranch/organization classes and retains API name components and validated URLs. ConfigStore persists normalized relative paths. Official plugin metadata currently resolves 16 mandatory archives for cloudbees-folder/workflow-multibranch compatible with Jenkins 2.580.2.

## Goals / Non-Goals

**Goals:** Prove existing read/identity behavior on real plugin objects while retaining core-only acceptance and deterministic local ownership.

**Non-Goals:** Public SCM repositories, checkout/indexing certification, plugin UI features, new application dependencies or Claim integration.

## Decisions

- Add a pinned plugin manifest from official update-center metadata, including the mandatory dependency closure. The ignored plugin test accepts only a local archive directory; preflight checks digests, and installation copies/verifies only listed archives into the new temporary plugins directory. Java bootstrap checks active versions before emitting the existing readiness marker. Downloads are explicit provisioning/CI work, never test startup.
- Keep Controller startup shared with an optional validated plugin set. A separate bootstrap script runs within the existing init hook only for that profile, before token/readiness publication. This avoids importing absent plugin classes in the core-only run.
- Use Folder APIs plus real OrganizationFolder/WorkflowMultiBranchProject objects. Use the actual branch factory and NameEncoder, register seeded children via the public addLoadedChild API, and disable computed containers to avoid asynchronous indexing pruning them. Seed nested duplicate leaves, empty containers, and main/slash/literal-percent/Unicode-space branch jobs. This exercises genuine JSON models and URLs without needing Git/SCM plugins.
- Assert independent known relative URL encodings for slash and literal-percent cases, not only values echoed from JSON. Read each discovered branch, persist/reload choices and poll the selected originals through production components. Friendly labels may use raw branch names while API identity components stay encoded.
- Preserve current core entry-point invocation by naming it explicitly in docs/CI; add a second explicit plugin step and directory environment input. Keep the same ownership marker, deadlines and cleanup guard, and continue to report unexecuted Windows/SCM/version cases.

## Risks / Trade-offs

- Incomplete dependency closure or detached core dependencies → pin official mandatory metadata, preflight all entries and check loaded active versions.
- Source artifact changes between validation and copy → verify staged copies before Java starts.
- Computed folder background work removes seeded branches → disable fixture computed containers and avoid claiming indexing behavior.
- Encoded names silently merge identities → independently assert distinct exact paths and successful real snapshot/polling reads after saved-state reload.

## Migration Plan

No application settings migration. Plugin archives stay in ignored tooling storage and are copied only into owned temporary controller state. Default/core-only execution remains available without a plugin directory. Any demonstrated application correction is isolated behind regression tests.
