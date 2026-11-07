# Private Package Preparation Specification

## Purpose

Produce an owned temporary application tree from authenticated release bytes for later native publisher verification and explicit update delivery.

## Requirements

### Requirement: Return only complete validated private preparation
Preparation SHALL require authenticated release metadata, a caller-supplied archive reader, current-time callback and cancellation token. It SHALL reuse the private signed snapshot and complete package-inspection contract, streaming a temporary payload alongside entry validation without reopening the caller's source or making a second independent archive interpretation. It SHALL return an owned application root and read-only summary only after every entry, identity, architecture and final control check succeeds. Inspection-only calls SHALL continue to create no extracted payload. No existing app, settings or external destination SHALL be modified.

#### Scenario: Late package rejection
- **WHEN** archive bytes are authentic but a later identity or entry check fails after private files were written
- **THEN** preparation returns no owner and removes the private partial tree

#### Scenario: Preparation succeeds
- **WHEN** the complete package passes all inspection and preparation checks
- **THEN** the returned owner identifies the expected macOS app or Windows portable root and retains its private storage until dropped

### Requirement: Confine and normalize extracted content
Preparation SHALL create new regular files and directories only beneath its new private payload root, using the validated portable names and existing entry/expanded-size bounds. It SHALL not replace existing entries or create links/special files. AppleDouble metadata SHALL be inspected but not materialized. File bytes SHALL be written with bounded buffers and synchronized; Unix modes SHALL be normalized to 0644 or 0755 according to supported app executable bits, without archive privilege bits. Native Windows mode handling SHALL not infer Unix permission guarantees. Source data SHALL remain unchanged.

#### Scenario: Archive contains unsafe or conflicting paths
- **WHEN** inspection rejects traversal, aliases, links, duplicate entries or file/parent conflicts
- **THEN** no prepared owner is returned and no file escapes private storage

#### Scenario: Archive carries privilege bits or AppleDouble metadata
- **WHEN** valid app data includes ordinary executable permissions, privilege bits or AppleDouble entries
- **THEN** prepared app data retains only normalized ordinary file permissions and no AppleDouble paths are extracted

### Requirement: Own cleanup and preserve honest preparation limits
Cancellation, expiry, read/write/create/permission/sync failure or unwinding SHALL release open handles before private storage cleanup. Drop of a successful prepared owner SHALL remove the complete private snapshot/payload. Failures SHALL remain fixed categories without backend text or paths. Preparation SHALL perform no network access, native publisher approval, installation, destination publication or application launch. Its API and documentation SHALL identify the need for later platform verification and that ordinary temporary ownership does not establish immutability against the owning user or durability after power loss.

#### Scenario: Cancellation or filesystem failure
- **WHEN** a control check or file operation fails during preparation
- **THEN** no partial tree is returned as ready and ordinary cleanup removes its temporary state

#### Scenario: Actual generated macOS app
- **WHEN** the development app ZIP is prepared through the library and exercised in the owned native smoke
- **THEN** its file bytes, bundle identity and existing development signature/runtime behavior are preserved without claiming public publisher trust or Windows execution
