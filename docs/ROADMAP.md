# NORYX Savegame Toolbox roadmap

## Step 1 — savegame mod manager

Current scope: automatically discover and group Uptime saves, add validated hardware packs, remove unused hardware packs, and create separate named variants beside the original with backups and receipts. No player-world gameplay values are edited.

## Step 2 — custom sandbox creator

Requested next step, **not implemented in the current release**:

- Create a new standalone sandbox instead of modifying a campaign.
- Choose its map/site and starting EDD.
- Choose starting cash.
- Consider additional initial options such as a seed, starting reputation, uplink and optional initial equipment.

The creator should use Uptime's native scenario/world creation path, resolve selected hardware and dependencies through the installed SDK, and validate the resulting world by loading and saving it natively. It must not rewrite an existing player's world or silently turn a campaign into a sandbox.
