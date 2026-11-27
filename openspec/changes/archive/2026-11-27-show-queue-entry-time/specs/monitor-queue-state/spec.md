## ADDED Requirements

### Requirement: Show the observed queue entry time

Both monitor layouts SHALL show the UTC entry time for a current queue item with a valid positive Unix timestamp in milliseconds. An absent, invalid or unrepresentable time SHALL leave the other queue details available. The time SHALL disappear with the current queue cue when the item is no longer current. Queue identity, stuck state, cancellation eligibility and tray status SHALL be independent of the timestamp.

#### Scenario: Timestamp is present without a cancellation ID
- **WHEN** Jenkins reports a current queue item with a representable entry time and no ID
- **THEN** the row shows the entry time and does not offer cancellation

#### Scenario: Timestamp is unusable
- **WHEN** Jenkins omits the timestamp or returns a value that cannot represent a positive whole millisecond UTC date
- **THEN** the row omits the entry time and still shows the current queue details

#### Scenario: A dated item becomes stale
- **WHEN** a failed check retains the previous snapshot
- **THEN** the monitor omits the entry time along with the queue cue
