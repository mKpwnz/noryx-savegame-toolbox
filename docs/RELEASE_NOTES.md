# NORYX Savegame Toolbox 0.2.0

Rebuilt the GPUI workspace around a persistent tool navigation rail, separate Runs and Save snapshots columns, and two compact mod tables. Run names, saved titles, scenario/map, day and balance remain visible. Settings is a dedicated page instead of an overlay.

- Replaced the custom caption with native Windows window controls for dragging, resizing, minimize and maximize/restore.
- Embedded the original NORYX symbol at seven resolutions in the EXE, assigned title/taskbar icons, and added NORYX Windows product/version metadata.
- Applied the NORYX #0792f1 palette to compact selection rows, navigation and actions.
- Preserved automatic discovery, safe additions/removals, uniquely named variants beside the original, backups and byte-preserving migration.

Validation: full optimized build, strict Clippy and 13 Rust tests; embedded icon resources and Windows metadata checked without opening the GUI. Synthetic native migration results are recorded in VALIDATION.md. The new GUI has not been opened or clicked automatically; window interactions and visual approval remain pending manual review. This release remains a draft.

Tested save format: Uptime 0.1.87 / CSIMC. The custom sandbox creator remains planned for step 2.
