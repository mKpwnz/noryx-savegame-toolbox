# NORYX | Uptime Tools v0.1.3

**macOS Apple Silicon (ARM64) and macOS Intel (x64) builds are EXPERIMENTAL.** Both require macOS 14 or newer and an available Metal GPU. They are not notarized, and desktop/game integration has not been validated. Startup or rendering may fail. macOS updates must be downloaded manually.

## Savegame editor

- Savegame mods and general editing now share one **Savegame editor**. Select a savegame and snapshot, then use its grouped sidebar. General opens first.
- Edit a snapshot title or balance. Each editable field starts locked: choose **Edit**, then **Save** to stage its value, **Reset** to discard the draft, or restore the original value later.
- All pages share one **Review changes / Save snapshot** bar. Confirmed field edits and mod changes are reviewed together and written as one new snapshot, with a verified backup and receipt. The source remains unchanged.
- Seven individual **BETA** service pages expose supported unlocks, replica targets and service settings, including database failover and VM anti-affinity. Boolean values use switches even while locked. Replica targets do not create capacity.
- **BETA** hardware, network and customer tables support searching, sorting, column filters and record dialogs. Supported edits include device/customer names, component condition and wear, host headroom and overcommit, firewall/network settings and customer pricing or policy values.
- Device dialogs group installed parts, including recognized SFP modules, under their owning device. Part numbers restart for each device and part type; color indicates the saved condition, with unknown states kept neutral.
- Numeric fields use number inputs and validate their ranges. Bandwidth values choose a readable unit and display two decimal places. Record dialogs separate editable fields from saved properties.
- **BETA** Overview and Snapshot diagnostics summarize decoded hardware, parts, network and customer data, flag known inconsistencies and distinguish unavailable information from zero. These are offline snapshot checks, not a live health, capacity or SLA simulation.

## Save selection and compatibility

- Savegame and snapshot cards show their save date and customer count when recorded. Savegame summaries use the latest snapshot rather than adding customer counts across snapshots.
- Failed snapshot reads stay on snapshot selection instead of opening an empty editor. Returning to savegames clears the active selection and pending changes.
- Eligible older, unmodded built-in saves offer **Create compatible copy** through the game's own loader. Conversion is explicit, preserves the original and verifies the new copy. Unsupported custom or modded legacy cases remain blocked.
- Save-format errors now show the numeric save version correctly.
- Active and planned mod dependencies protect required packs before Review, with a **Required by** explanation. Packs with equipment in use remain protected.
- A small snapshot hash badge appears only while a snapshot is selected in Savegame editor. Click it to copy the full identifier for support.

## Interface and updates

- Direct **Savegame editor**, **New sandbox** and **Settings** tabs replace the interim Dashboard and nested command menus.
- A slim island status bar shows game detection, activity and errors. Updated typography, compact sidebars, consistent card spacing, shared controls and softer hover effects improve readability.
- The window starts at 1600×900 when it fits with a 5% margin on every side, otherwise uses the largest fitting size. Compact window controls and double-click maximization preserve access to the taskbar.
- Fast snapshot and sandbox-option reads keep their progress dialog visible briefly to avoid flashing. Review and save dialogs use better-sized, independently scrolling sections and padded change summaries.
- Returning from other pages preserves usable library scrolling. Windows paths display native separators.
- License export shows a notification, uses the current application name and no longer replaces the App updates description.
- A compact blue update action appears only when an update is available. Updates open on a normal page with formatted release notes, including changes from skipped versions. Installation targets the latest stable version and starts only with **Update and restart**.
- Internal improvements support the expanded editor and consistent controls.

## Downloads and important notes

| Platform | Download | Status |
| --- | --- | --- |
| Windows x64 | `noryx-uptime-tools.exe` | Main review platform |
| Linux x86-64 | `noryx-uptime-tools-linux-x64.AppImage` | Enable **Executable as Program** once; glibc 2.39+, Vulkan and X11/Wayland required |
| macOS Apple Silicon | `noryx-uptime-tools-macos-arm64.dmg` | **EXPERIMENTAL** |
| macOS Intel | `noryx-uptime-tools-macos-x64.dmg` | **EXPERIMENTAL** |

- Use Uptime 0.1.88 and matching native game tools. Linux app startup was previously confirmed in an Ubuntu VM; native Linux game integration is still unverified.
- BETA editing covers recognized, validated fields only. It does not create topology, contracts or missing hardware, migrate custom scenarios, or convert Career to Sandbox. Load the new copy in Uptime to verify it before continuing a run.
- New edited copies and custom sandboxes are marked modded. Matching mods and versions must be enabled in Uptime; a hardware pack does not replace the current scenario or add its customer types.
- MMR EDD (16×400G) remains temporarily unavailable in the sandbox creator because of an in-game issue.
- Keep backups. This community tool is not an official Uptime product. Only Uptime Tools is included in these downloads; Component Lab is not delivered.
