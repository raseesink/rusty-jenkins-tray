# Jenkins discovery Specification

## Purpose

Find selectable Jenkins leaf jobs throughout folder and multibranch hierarchies while retaining their identity and complete name paths.

## Requirements

### Requirement: Traverse Jenkins containers
Discovery SHALL traverse ordinary folders, workflow multibranch projects, and organization folders. Entries lacking color SHALL also be treated as containers for compatibility with the original. Other entries with a color SHALL be leaves, regardless of unknown or absent class. Containers SHALL NOT be returned as selectable jobs. Empty controllers and empty folders SHALL succeed with no leaf jobs.

#### Scenario: Nested organization and multibranch
- **WHEN** an organization contains folders and multibranch projects with branch jobs
- **THEN** every leaf is returned and containers are traversed rather than listed as leaves

#### Scenario: Plugin fallback
- **WHEN** an unknown plugin entry lacks color and contains a leaf with a color
- **THEN** discovery traverses the unknown container and returns the leaf

### Requirement: Preserve hierarchy and stable identity
Discovery SHALL return leaf metadata with a vector of name components including all ancestor container names. Embedded slashes in branch names SHALL remain within one component. Results SHALL follow depth-first server order. Validated destination URLs SHALL be normalized to directory URLs; each normalized destination SHALL be visited at most once, with first encounter winning metadata/path. Controller self-links and cycles SHALL terminate without extra reads.

#### Scenario: Identical local job names
- **WHEN** two folders contain jobs named main at different URLs
- **THEN** both are returned with distinct full name-component paths

#### Scenario: Duplicate and cyclic URLs
- **WHEN** responses repeat a URL with and without a trailing slash or link back to an ancestor
- **THEN** that resource is read or returned once, with no infinite recursion

### Requirement: Bound and validate discovery
Discovery SHALL accept a maximum count of unique normalized resources including the controller, containers and leaves. A zero budget SHALL fail without a request. Exactly the budget SHALL be allowed; encountering one additional unique resource SHALL return a limit error. Duplicate resources SHALL NOT consume additional budget. Traversal SHALL use bounded HTTP reads and avoid call-stack recursion. Every returned child URL, including leaf URLs, SHALL pass the read client's origin/context validation before use or return.

#### Scenario: Resource limit
- **WHEN** discovery encounters more unique resources than its configured budget
- **THEN** it returns an explicit limit error instead of a truncated successful list

#### Scenario: Unsafe child destination
- **WHEN** a container or leaf URL is invalid or outside the controller context
- **THEN** discovery fails before sending a request to or returning that destination

### Requirement: Report incomplete discovery
Any HTTP, transport, or payload failure while reading the controller or a subtree SHALL fail the whole discovery operation with the underlying redacted read error. Discovery SHALL NOT silently omit unreadable subtrees or return partial results as a successful complete list.

#### Scenario: Inaccessible subtree
- **WHEN** an earlier subtree succeeds but a later folder returns 403
- **THEN** the operation returns the read error and no successful partial list

### Requirement: Cancel incomplete traversal cooperatively
Discovery SHALL offer a cancellation predicate checked before the root request, between resource reads and before publishing success. Cancellation SHALL return an explicit cancelled result without partial successful output. An already-running bounded HTTP read MAY finish before cancellation takes effect. Existing non-cancellable discovery SHALL preserve its behavior.

#### Scenario: Cancel after the controller read
- **WHEN** cancellation is requested while reading the controller's children
- **THEN** no later subtree request starts and no successful partial list is returned
