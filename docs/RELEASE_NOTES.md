# NORYX Savegame Toolbox 0.4.0

The new sandbox creator reads maps, EDD profiles and line choices from the installed game. Choose map, title, starting cash and seed; selecting an EDD fills its start line and compatible upgrades automatically. New empty worlds are natively reloaded before publication, retain fixed map infrastructure, have their own run names and remain marked modded. Existing save files are untouched.

The workspace now uses a compact top menu and integrated Groups → Snapshots → Mods selection. Mod surfaces and action fills have no colored outlines. Real Steam Workshop previews load asynchronously with a bounded local cache and a neutral fallback. Settings has Windows-style categories.

Loading dialogs show planned changes and real activity events from scanning, validation, backup, writes and verification. The native Windows caption and embedded NORYX icons remain.

Validation: full optimized build, strict Clippy and 18 Rust tests. A 16-case native sandbox matrix verifies all discovered map/EDD combinations, second load, empty world, cash, power routing and preserved existing run entries. Native upgrades accept 100/200 Gb/s and reject 400 Gb/s on the Metro EDD. Four real Workshop previews were fetched and cached. The latest visual/window/input interaction review remains pending manual testing; no GUI was opened automatically.

Fixed local test EXE: `target/release/noryx-savegame-toolbox.exe`.
