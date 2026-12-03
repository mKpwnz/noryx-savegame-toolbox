# NORYX | Uptime Tools

**v0.1.1 · Windows x64**

A standalone Rust + GPUI desktop app for creating custom sandboxes and managing hardware mods in a **copy** of an existing [Uptime](https://store.steampowered.com/app/4813880/) save.

No new run required. Add hardware packs or remove unused hardware packs in a new variant. Your original save stays untouched.

## Use

Download `noryx-uptime-tools.exe` from [GitHub Releases](https://github.com/mKpwnz/noryx-uptime-tools/releases) and run it from a writable folder. No extraction or installation is required. License notices are embedded and can be exported from **Settings → About**.

1. Run `noryx-uptime-tools.exe`. No Rust, Python or Godot installation is required.
2. The app automatically reads Uptime's save library. Select an Uptime thread in **Savegames**, then its saved snapshot in the adjacent **Snapshots** column. The mod workspace appears after both selections. Each snapshot shows its saved title, scenario, location and balance.
3. In **Installed mods**, select hardware packs to add. **In this save** shows current mods and pending changes. **Remove** queues an eligible unused hardware pack for removal; **Undo** cancels a queued change.
4. Choose **Review changes**. The app checks package versions, SDK validation, real package hashes and dependencies.
5. Choose **Create modded variant**. The app saves directly beside the selected original, without a file dialog. The title becomes, for example, **No switch — NORYX Modded**. Numbered suffixes avoid existing filenames and earlier variants.
6. Enable the listed packs in Uptime before loading the new variant. Save and reload it in the game to confirm your world.

The app finds Steam libraries, Uptime's bundled SDK, local mods, Workshop packages and `%APPDATA%/Uptime/saves` automatically. The dedicated **Settings** page provides installation and mod-location overrides if detection needs help. Identical local/Workshop copies are checked against each other; conflicting copies stop the operation.

Keyboard shortcuts: `Ctrl+R` refresh, `Ctrl+Enter` preview, `Ctrl+Shift+S` save variant. No manual save-file loading or output-path selection is needed in the GUI.

## What can change

Only the selected variant's mod registration changes, and its gameplay-modded marker stays set. Existing entries not explicitly removed are retained exactly. The source save is never written. All bytes outside the `mods` value are preserved, including money, equipment, customers, workload data, RNG state and campaign progress.

Removal is limited to unused additive hardware packs. Live references, scenario ownership and remaining dependencies are checked. If the save still contains the mod's equipment, sell/remove that equipment in Uptime first and save the game. The app does not delete devices, refund money, remove scenario-defining packs, strip scripts or change customer types. Removing a missing installed pack is not supported because its content type cannot be verified.

The tool accepts additive hardware content packs, optionally carrying art, locale content or scenario definitions. **NORYX AI and Game Hosting are supported for their hardware**: their bundled scenarios do not replace the current save's scenario, rules or customer roster. Global customer/service/event content, scripts and hardware overrides are excluded from changes. Such packs already present in a save remain registered and are checked as existing dependencies.

## Files created

For `original-noryx-modded.save`:

- `original-noryx-modded.save`: new variant, awaiting native game load.
- `original-noryx-modded.save.source-backup`: verified original save bytes.
- `original-noryx-modded.save.migration.json`: local audit receipt with package versions and hashes.
- `original-noryx-modded.meta.json`: preserved source metadata with the new slot and visible title. Its thread ID is retained.
- `original-noryx-modded.save.source-backup.meta.json`: original metadata backup.

Mod management never edits original saves, their metadata, `threads.json`, installed packages or `enabled.json`. The separate sandbox creator adds its own new run entry to `threads.json`, preserving existing entries and unknown fields and backing up the previous index. An interrupted write can leave newly created files; retain the backup and choose a different output name on retry.

## Compatibility

Windows x64, with a working DirectX-capable GPU and an installed Uptime copy containing `ModSDK/bin/uptime-mod.exe`. The app uses that official validator; it does not redistribute the SDK or game assets. The Windows build uses GPUI 0.2.2.

The migration path was tested with **Uptime 0.1.87**, protocol 83, save version 67 and the named MessagePack `CSIMC` format. Other formats are refused. Earlier or future game builds have not been independently certified.

Adding gameplay mods marks the new variant as modded and can affect achievement or leaderboard eligibility. This does not change the original.

For multiplayer, joining players need matching file hashes for art/locale packs. Reload the host's world after a package update. Save updates must remain within the caret-compatible version range (for example `0.1.6` → `0.1.7`, but not `0.2.0`). Hardware changes and removed SKUs follow Uptime's native reconciliation rules; this app does not bypass them. See the bundled SDK's `CONTENT_PACKS.md` and `MULTIPLAYER.md`.

## Interface and branding

The English GPUI workspace uses a top menu and integrated **Savegames** → **Snapshots** → **Mods** columns. Clean mod surfaces have colored action/status fills without colored outlines. Workshop preview images are looked up from installed package IDs through Steam's [published-file API](https://partner.steamgames.com/doc/webapi/ISteamRemoteStorage), cached separately under `%LOCALAPPDATA%/NORYX/SavegameToolbox/workshop`, and loaded asynchronously. Missing images use a neutral package icon. Settings has its own category navigation for General, Game & mods, Save protection and About. Activity dialogs show the selected additions/removals and a prefilled checklist with a highlighted current step and bounded live detail from actual scanning, validation, backup, write and verification steps; no fake percentage is shown. GPUI draws the integrated header and posts explicit native Windows system commands for move/minimize/maximize/restore/close. The separate system caption is hidden; native resize and system-menu styles remain. The original NORYX symbol is embedded as a multi-resolution EXE resource and assigned to the window's title/taskbar icons. The primary color is **#0792f1**. Brand colors and interaction/status families follow the user-specified [Immortal color map](https://immo-brand-dashboard.vercel.app/colorMap); the source palette and appearance-specific readability tokens are stored in [assets/palette.json](assets/palette.json). Dark and light appearances use opaque readable text colors. System appearance is the default, with persistent Light/Dark overrides. Broader Savegames and Snapshots islands have draggable width handles; widths are remembered. Pending mod additions/removals use green/red card fills. Versions and equipment-use status have separate readable text and badges.

Save rows display Uptime's saved **note/title** (or `Day N`), scenario, location and balance. Group selection uses real thread IDs and names. New variants receive a distinct NORYX Modded title automatically; existing titles and source metadata are not overwritten.

## New sandbox

Open **New sandbox** in the top menu. Maps, native EDD profiles and line options are read from your installed game's SDK runner. Choose a map and EDD, enter a title, starting cash and seed, then select **Create sandbox**. Selecting an EDD automatically fills its native start line and the faster lines its WAN ports support.

The creator starts an isolated native sandbox at time zero. It contains no customers, servers, switches or workloads; fixed map infrastructure and the EDD remain. The EDD profile includes its actual ports, power connection and progression binding, so it survives native reload. Native profiles include Residential ONT, Business ONT, Aggregation EDD, Metro EDD and Carrier EDD; their actual data is read at runtime. The Metro profile starts at 25 Gb/s, supports 100/200 Gb/s upgrades and rejects 400 Gb/s natively.

Every world is loaded and saved again by the native runner before a new `noryx-sandbox-<UUID>.save` and matching metadata are written directly to Uptime's save directory. A creation receipt and the previous run-index backup accompany it. Its new run name is registered without replacing existing entries. Existing world files are never used as creator inputs. Custom worlds remain marked as modded. Starting cash is limited to 0–1,000,000,000 USD.

No Uptime UI, Steam session, Python or additional Godot runtime is needed. The installed `bin/x86_64-pc-windows-gnu/sim-runner.exe` supplies native creation and validation. New hardware mods can be added afterward using **Manage its mods**.

See [native validation](docs/VALIDATION.md) for what was actually tested. A successful preview is a staging check; the receipt explicitly leaves native validation of each individual user save pending.

## Build

Install the stable Rust toolchain, Visual Studio C++ Build Tools and the Windows SDK, then run:

```powershell
./build.ps1
```

This runs formatting, strict Clippy, tests, a complete optimized build and portable packaging. The fixed local test executable is `target/release/noryx-uptime-tools.exe`; each successful release build refreshes it. Start that EXE directly without extracting a ZIP. Versioned standalone EXE deliveries remain under `dist/`. No installation or publishing happens during a build.

The source is MIT licensed, except the adapted GPUI text-input component, which retains Apache-2.0 licensing. GPUI is Apache-2.0 licensed; third-party license notices are embedded in the executable.

## CLI

The same executable supports automation with redirected output:

```text
--discover
--verify-assets
--inspect SAVE
--sandbox-options GAME_DIRECTORY CACHE_DIRECTORY
--create-sandbox GAME_DIRECTORY CACHE_DIRECTORY SAVE_DIRECTORY REQUEST.json
--dry-run SAVE MODS_FOLDERS SDK_EXE PACK_ID...
--stage-auto SAVE MODS_FOLDERS SDK_EXE PACK_ID...
--stage SAVE MODS_FOLDERS SDK_EXE NEW_OUTPUT.save PACK_ID...
```

Use absolute paths. Separate multiple mod roots with `;`. Use `--remove=PACK_ID` in place of a package ID to queue removal. `--stage` has the same reference checks, backup and no-overwrite rules as the GUI.

`--verify-assets` loads the executable's embedded NORYX icons without opening the GUI. The full build checks those resources and the Windows product/version metadata.

This is an independent community utility, not an official Uptime product.

The previous fixed path `target/release/noryx-savegame-toolbox.exe` remains a byte-identical compatibility alias, refreshed by the build. The local project directory remains stable.

MMR EDD (16×400G) is temporarily unavailable because of an in-game issue. Choose one of the other native EDD profiles.


## Interface

Savegames and snapshots have separate, resizable columns. Snapshot badges show the save type and modded status; unsupported or unreadable status stays unknown. The mod workspace shows installed packs, current registrations and planned additions/removals with distinct action colors.

Choose System, Light or Dark appearance in Settings. You can drag the header to move the window, use its minimize/maximize/close buttons and scroll overflowing lists with visible scrollbars. Progress dialogs show the planned steps and current activity during reading, review and saving.

## App updates

The app checks this project's stable GitHub releases at startup and periodically while running. When a newer version is available, a blue **Download update** button appears beside the logo; you can also check in **Settings → About**. Click it to download the standalone EXE, verify its GitHub SHA-256 checksum, replace the current executable and restart. A verified copy of the previous executable is kept locally for recovery. Update checks and failures do not modify saves. Internet access and a writable executable folder are required; downloading and replacing the EXE manually remains available.

Linux support is planned; see the [roadmap](docs/ROADMAP.md).

[Application screenshots](docs/SCREENSHOTS.md)
