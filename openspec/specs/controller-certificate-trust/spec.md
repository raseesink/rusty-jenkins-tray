# Controller certificate trust

## Purpose

Connect to HTTPS Jenkins controllers with privately issued certificates while retaining certificate verification and scoping additional trust to individual saved controllers.

## Requirements

### Requirement: Manage an additional Jenkins CA certificate

Controller Settings SHALL let a user explicitly add, replace or remove a bounded public CA certificate for a saved HTTPS controller. The user SHALL be able to confirm the certificate's SHA-256 fingerprint before saving. Invalid input or failed storage SHALL leave committed trust unchanged and report a redacted error. The accepted certificate bytes SHALL persist atomically with the controller settings. Existing configurations and imported controllers SHALL default to platform trust.

#### Scenario: Save and reopen a private controller

- **WHEN** the user confirms and saves a valid certificate for a saved HTTPS controller
- **THEN** reopening the configuration restores the same certificate and fingerprint for that controller

#### Scenario: Change the controller address

- **WHEN** a saved controller's normalized address changes
- **THEN** the new address uses platform trust until a new certificate is explicitly saved

### Requirement: Apply committed trust to the selected Jenkins controller

Polling, discovery and build actions SHALL use the additional root captured with the committed identity for their request. Chain verification, hostname verification, controller context confinement and one-shot write behavior SHALL continue to apply. A trust edit SHALL invalidate superseded read results. Removal SHALL restore platform trust for later requests. Controller trust SHALL remain independent of other controllers and release update trust.

#### Scenario: Privately issued controller certificate

- **WHEN** a saved controller presents a valid certificate with the correct hostname and a chain to its additional root
- **THEN** requests to that controller can use the verified connection

#### Scenario: Certificate configured for a different controller

- **WHEN** a second controller presents a certificate issued by the same private issuer
- **THEN** it needs its own explicit certificate or a platform-trusted chain
