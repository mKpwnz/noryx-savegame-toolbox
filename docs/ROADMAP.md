# NORYX | Uptime Tools roadmap

## Implemented — savegame mod manager

Automatic discovery, integrated group/snapshot selection, validated hardware additions, unused hardware removals, separate named variants and verified backups. Existing-world gameplay data remains untouched.

## Implemented — native sandbox creator

Dynamic native maps and EDD profiles, title, starting cash and seed. EDD selection automatically determines the start line and compatible upgrades. Creates a fresh native sandbox with no customers, hosts, switches or workloads, retaining fixed map infrastructure. Native reload verifies the result before new files and a new run-index entry are published.

## Possible extensions

Additional initial sandbox settings such as starting reputation, optional equipment or further difficulty controls are not currently exposed. They require native compatibility checks before implementation. Existing player worlds will remain outside the creator's scope.

## Planned — Linux build

Provide a native Linux build. Validate GPUI window integration, Steam/Uptime discovery, SDK runner compatibility, packaging and updates on Linux before claiming support. Windows remains the currently supported platform.

## Planned — cursor-free release screenshots

Replace provisional UI captures with clean app-only screenshots without a mouse cursor or Computer Use highlight. Refresh README and Discord images together after the layout is final.
