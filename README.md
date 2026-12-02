# NORYX Savegame Toolbox

A standalone Rust + GPUI desktop app for managing hardware mods in a **copy** of an existing [Uptime](https://store.steampowered.com/app/4813880/) save.

No new run required. Add hardware packs or remove unused hardware packs in a new variant. Your original save stays untouched.

## Use

1. Run `noryx-savegame-toolbox.exe`. No Rust, Python or Godot installation is required.
2. The app automatically reads Uptime's save library and opens the newest snapshot for inspection. Choose a saved snapshot from the rounded pills in **Save library**. Saves are grouped under collapsible Uptime thread names. Each snapshot shows its saved title, scenario, location and balance.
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

Original saves, their metadata, `threads.json`, installed packages and `enabled.json` are never edited. An interrupted write can leave newly created files; retain the backup and choose a different output name on retry.

## Compatibility

Windows x64, with a working DirectX-capable GPU and an installed Uptime copy containing `ModSDK/bin/uptime-mod.exe`. The app uses that official validator; it does not redistribute the SDK or game assets. The Windows build uses GPUI 0.2.2.

The migration path was tested with **Uptime 0.1.87**, protocol 83, save version 67 and the named MessagePack `CSIMC` format. Other formats are refused. Earlier or future game builds have not been independently certified.

Adding gameplay mods marks the new variant as modded and can affect achievement or leaderboard eligibility. This does not change the original.

For multiplayer, joining players need matching file hashes for art/locale packs. Reload the host's world after a package update. Save updates must remain within the caret-compatible version range (for example `0.1.6` → `0.1.7`, but not `0.2.0`). Hardware changes and removed SKUs follow Uptime's native reconciliation rules; this app does not bypass them. See the bundled SDK's `CONTENT_PACKS.md` and `MULTIPLAYER.md`.

## Interface and branding

The English GPUI workspace has a tool navigation rail, a single **Save library** with rounded snapshot pills under collapsible run groups, and colored **Installed mods** / **In this save** cards. Blue marks available actions, green marks additions/registered content, red marks removal, and amber explains protected/unavailable content. Animated activity dialogs cover discovery, reading, review and writing; they close on success or failure while work runs in the background. Settings opens as a dedicated page. Windows owns the native caption, drag/resize behavior, minimize, maximize/restore and system menu. The original NORYX symbol is embedded as a multi-resolution EXE resource and assigned to the window's title/taskbar icons. The primary color is **#0792f1**. Neutrals, interaction shades and status colors come from the user-specified [Immortal color map](https://immo-brand-dashboard.vercel.app/colorMap); the exact tokens are stored in [assets/palette.json](assets/palette.json). Muted text uses the font token with reduced opacity.

Save rows display Uptime's saved **note/title** (or `Day N`), scenario, location and balance. Groups use real thread IDs and names. New variants receive a distinct NORYX Modded title automatically; existing titles and source metadata are not overwritten.

## Next step

A custom sandbox creator is planned as **step 2**, including map/site, EDD and starting cash selection. It is not part of this release. See [the roadmap](docs/ROADMAP.md).

See [native validation](docs/VALIDATION.md) for what was actually tested. A successful preview is a staging check; the receipt explicitly leaves native validation of each individual user save pending.

## Build

Install the stable Rust toolchain, Visual Studio C++ Build Tools and the Windows SDK, then run:

```powershell
./build.ps1
```

This runs formatting, strict Clippy, tests, a complete optimized build and portable packaging. The fixed local test executable is `target/release/noryx-savegame-toolbox.exe`; each successful release build refreshes it. Start that EXE directly without extracting a ZIP. Versioned portable packages remain under `dist/`. No installation or publishing happens during a build.

The source is MIT licensed. GPUI is Apache-2.0 licensed; third-party license notices accompany portable packages.

## CLI

The same executable supports automation with redirected output:

```text
--discover
--verify-assets
--inspect SAVE
--dry-run SAVE MODS_FOLDERS SDK_EXE PACK_ID...
--stage-auto SAVE MODS_FOLDERS SDK_EXE PACK_ID...
--stage SAVE MODS_FOLDERS SDK_EXE NEW_OUTPUT.save PACK_ID...
```

Use absolute paths. Separate multiple mod roots with `;`. Use `--remove=PACK_ID` in place of a package ID to queue removal. `--stage` has the same reference checks, backup and no-overwrite rules as the GUI.

`--verify-assets` loads the executable's embedded NORYX icons without opening the GUI. The full build checks those resources and the Windows product/version metadata.

This is an independent community utility, not an official Uptime product.
