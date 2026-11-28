## Why

The original monitor makes status easy to spot in a dedicated icon column. Both layouts of the Rust monitor currently use colored inline text with a repeated Jenkins prefix. An explicit status badge will make results easier to distinguish when scanning many jobs.

## What Changes

- Give each job a compact badge with the full result and any current activity qualifiers in both monitor layouts.
- Use a distinct surface with readable contrast in both themes and keep the details tooltip.

## Capabilities

### Modified Capabilities

- `desktop-tray-shell` gains a dedicated visual treatment for job status.

## Impact

Monitor job rendering, shared status wording, presentation and widget tests. The badge follows the same raw observation and activity rules as the current row.
