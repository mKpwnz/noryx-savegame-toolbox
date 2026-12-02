# NORYX | Uptime Tools v0.1.0

Create custom sandboxes and manage hardware mods in your Uptime saves with a standalone Windows app.

## Manage your saves

- Automatically find Uptime, installed mods and saved games.
- Browse savegames and snapshots with their title, map, day, cash and modded status.
- Add compatible hardware packs to an existing run, or remove unused hardware packs.
- Review your changes and save a separate variant beside the original, with a backup and change receipt. Existing money, equipment, customers and progress are preserved.

## Create a custom sandbox

Choose your map, save title, starting cash, seed and EDD. The starting line and compatible upgrades are filled automatically from the installed game. MMR 16×400G is available on maps with suitable racks.

## Make it yours

Use System, Light or Dark appearance, resize the savegame columns and follow progress while changes are checked and saved.

## Getting started

1. Download and extract `noryx-uptime-tools-0.1.0-windows-x64.zip`.
2. Run `noryx-uptime-tools.exe` — no Rust, Python or separate Godot installation is needed.
3. Choose a snapshot in **Mod manager**, or open **New sandbox** to create a new world.

## Requirements and limitations

- Windows x64, a DirectX-capable GPU and an installed Uptime copy with its bundled SDK/native runner.
- Tested with Uptime 0.1.87 and its CSIMC save format.
- Existing-save changes support compatible hardware packs. Scenarios, customer types and scripts cannot be added retroactively. Packs with equipment still in use cannot be removed.
- Enable matching packs in Uptime before loading a new variant. Gameplay-modified variants remain marked as modded.
- This is a community tool, not an official Uptime product. Game and SDK binaries are not included.
