# NORYX | Uptime Tools 0.5.0

The app and repository now use NORYX | Uptime Tools. The workspace uses separate rounded islands, wider **Savegames** and **Snapshots** columns and draggable, remembered widths. The native Windows caption matches the app canvas while retaining OS-owned drag, resize and window controls.

Appearance defaults to **System**, with persistent **Light** and **Dark** overrides. Settings separates editable preferences from read-only information. Text inputs have visible borders, hover and focus states. Mod versions are larger; equipment-use states have separate readable badges. Pending additions/removals have full green/red card fills, and Steam previews remain supported. Small mod text, status colors and primary action text have tested contrast in both modes.

Loading dialogs show the complete major-step checklist immediately, highlighting the current step and checking off previous steps. Live detail updates beneath the fixed plan. Long mod selections are summarized rather than filling the dialog with hundreds of entries. Events come from actual operations; nested package validation cannot rewind the checklist.

Native sandbox discovery adds **Carrier EDD** and **MMR EDD (16×400G QSFP-DD, 2U)**. MMR uses its native Metro Ethernet start line and compatible 100/200/400G upgrades. It requires a full-depth map rack; incompatible Garage/Basement selections are disabled and backend creation refuses them without publishing a save. Temporary discovery content remains private and is absent from the final sandbox's active mod registry.

Validation: full optimized build, strict Clippy and 23 Rust tests; embedded icon/version resources; a 24-combination native matrix with 22 successful second-load cases and two expected rack-fit refusals. Native MMR 400G upgrades survive another save/load. Existing mod addition/removal, backup and preserved-progress regression checks pass on synthetic worlds. No live GUI or player saves were operated; visual/input/window interaction review remains manual.

Latest test EXE: `target/release/noryx-uptime-tools.exe`. The previous `target/release/noryx-savegame-toolbox.exe` remains a build-refreshed compatibility alias. The build preserves a running executable by renaming its file before replacing the fixed path; it does not stop the running application.
