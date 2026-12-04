# NORYX | Uptime Tools

Make your Uptime worlds your own. Add hardware mods to an existing run, remove unused packs, or create a sandbox with the map, starting money and EDD you choose.

[Download for Windows or Linux](https://github.com/mKpwnz/noryx-uptime-tools/releases/latest) · [Release notes](docs/RELEASE_NOTES.md) · [Roadmap](docs/ROADMAP.md)

## Manage mods in your saves

Uptime Tools finds your game, installed mods and savegames automatically. Choose a savegame, then a snapshot, to see which mods are installed and which are already in that save.

- Find savegames instantly by name, map or scenario.
- Add compatible hardware packs to an existing run.
- Remove hardware packs that are no longer used.
- Review your changes before saving a separate variant.
- Keep your original save, money, equipment, customers and progress.

![Manage hardware mods in a separate save variant](docs/screenshots/01-mod-manager.png)

## Create your own sandbox

Choose a map from the sidebar, then set the save title, starting money, seed and EDD. The starting connection and available upgrades follow your selected EDD automatically.

The new world starts without customers, servers or switches. Fixed map infrastructure and your chosen EDD remain. You can add hardware mods afterward through **Manage its mods**.

![Sandbox setup and automatic connection upgrades](docs/screenshots/04-sandbox-creator.png)

## Get started

1. Download the file for your platform from [Releases](https://github.com/mKpwnz/noryx-uptime-tools/releases/latest): `noryx-uptime-tools.exe` for Windows or `noryx-uptime-tools-linux-x64.AppImage` for Linux. Run it from a writable folder; on Linux, open **Properties → Permissions → Executable as Program**, then double-click the AppImage.
2. In **Mod manager**, choose a savegame and snapshot and select your changes.
3. Click **Review changes**, then **Create modded variant**. The new variant is saved beside the original, with a backup.
4. Enable the matching mods in Uptime before loading your new variant.

Or open **New sandbox** to create a fresh world. Switch between tools and Settings directly in the top navigation. There is no need to choose save-file or output paths.

## Follow your changes

Reviewing and saving show the full checklist, the changes you selected and the current activity. Added packs are green; packs selected for removal are red.

![Reading a snapshot with the complete progress checklist](docs/screenshots/02-snapshot-progress.png)

Choose **System**, **Light** or **Dark** appearance in Settings. Choose a savegame to open its snapshots in the same sidebar. Use **Back to savegames** to return and clear the current selection and planned changes. In the sandbox form, use **Tab** and **Shift+Tab** to move between inputs.

## Updates

When a newer version is available, a blue **Update available** action appears in the header. It opens the target version and formatted release notes. To check manually, use **Settings → About → App updates**. Confirm **Update and restart** to continue, or download the latest app from Releases yourself.

## Compatibility and important notes

- **Windows 64-bit:** requires DirectX and installed Uptime. Game integration checked with **Uptime 0.1.88**, including saves from 0.1.87.
- **Linux x86-64:** AppImage built on Ubuntu 24.04 with desktop libraries included; requires glibc 2.39+, Vulkan and X11 or Wayland. Requires a native Linux Uptime installation and its matching SDK tools. App startup was confirmed in an Ubuntu VM. Linux game integration has not yet been checked on a native game installation; [platform details](docs/PLATFORMS.md).
- Existing saves support compatible **hardware** changes. A bundled scenario in an AI or Game Hosting pack does not replace your current scenario or add its customer types.
- Packs with equipment still in use cannot be removed. Remove that equipment in Uptime and save first. Dependencies and required scenario packs are protected.
- New variants and custom sandboxes are marked as modded, which can affect achievements or leaderboards.
- Multiplayer players need matching mods and versions. After updating a mod, follow its compatibility notes before loading a world.
- **MMR EDD (16×400G)** is temporarily unavailable in the sandbox creator because of an in-game issue.
- Originals are preserved. Keep your backups, and save and reload a new variant in Uptime to confirm it before continuing your run.

If the game or mods are not detected, check **Settings → Game & mods**.

## Community project

NORYX | Uptime Tools is a community-created, third-party project. It is not created, verified, supported or endorsed by the Uptime team.

[MIT license](LICENSE). Third-party notices are included in the app and can be exported from **Settings → About**.

[Development and command-line usage](docs/DEVELOPMENT.md) · [Validation details](docs/VALIDATION.md) · [Discord post and screenshots](docs/SCREENSHOTS.md)

Screenshots currently show v0.1.1; v0.1.2 adds live savegame search. [Workspace and contributor layout](docs/WORKSPACE.md).
