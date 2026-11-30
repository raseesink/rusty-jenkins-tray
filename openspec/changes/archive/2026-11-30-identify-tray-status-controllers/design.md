## Context

The monitor already displays the canonical address below the controller heading. The tray view groups by health and can interleave controllers, so the address belongs to each row.

## Goals

Keep the path, display name, activity labels and canonical address together at the minimum window width.

## Decisions

Use the configured controller key to obtain the exact address, including scheme, port and Jenkins context path. A host alone could be shared by several controllers. Display the address as a separate wrapping label, using the monitor's secondary text style. Each configured row gets the address so its identity can be read independently while scrolling.

## Risks / Trade-offs

Addresses take vertical space in the scrollable view. Giving them the full available width after the path and activity labels keeps long endpoints readable without crowding the other labels.
