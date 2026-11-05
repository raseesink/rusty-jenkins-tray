## Why

Authenticated Jenkins setup still requires using the vault outside the app. Settings needs secure credential controls that keep OS authorization off the event thread and make endpoint/removal behavior explicit.

## What Changes

- Add background credential presence, save/replace and explicitly confirmed forget operations using the native vault.
- Add username and masked API-token entry for a saved controller, without reading stored secret values back into widgets or writing them to JSON.
- Clear owned credential drafts on submission, controller changes, leaving/hiding Settings and exit; remove text-widget undo history after drawing sensitive fields.
- Publish successful credential changes to discovery and polling under fresh revisions. Keep failures explicit and redact backend details.
- Block controller identity edits/removal while a credential mutation is pending; finish accepted mutations before Quit joins the worker.
- Make lifecycle policy visible: endpoint edits never copy credentials; server removal retains its address-scoped vault entry, with Forget available before removal. No distributed file/vault transaction is claimed.

## Capabilities

### New Capabilities
- `desktop-authentication`: responsive secure-store credential controls, protected drafts and monitoring integration.

### Modified Capabilities

None. Existing vault identity and configuration-file contracts remain unchanged.

## Impact

Adds a credential command worker/model/UI, integrates settings/native startup/desktop tick and shutdown, and extends widget/thread/native-store tests. Reuses existing vault/zeroizing types and does not change the version-one settings schema. Credential lifecycle is explicit rather than implicit cross-store deletion. Native notifications, preferences, actions and delivery remain later work.
