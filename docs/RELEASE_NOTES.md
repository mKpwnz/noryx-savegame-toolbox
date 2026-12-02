# NORYX | Uptime Tools v0.1.0

The first public release brings a standalone Windows toolbox for Uptime save variants and custom native sandboxes.

- Automatically discovers Uptime, installed mods and saved games. Browse savegames and snapshots with map, scenario, day, cash and modded status.
- Add compatible hardware mods or remove verified unused hardware registrations in a new save variant. Original save/metadata bytes stay intact, with verified backups and an audit receipt.
- Create a new empty sandbox with map, title, starting cash, seed and EDD. Start lines and compatible upgrades are filled from installed native game data, including MMR 16×400G on supported maps.
- NORYX-branded English GPUI interface with System, Light and Dark appearance, resizable library columns, real progress checklists and explicit Windows window controls.
- Public navigation includes Mod manager, Settings and New sandbox. Diagnostics and Components are hidden for now.

Requires Windows x64 and an installed Uptime copy with its bundled SDK/native runner. Existing-save migration is limited to supported additive hardware changes and the tested CSIMC format; scenarios, customer types and scripts are not retrofitted. Enable matching packs in Uptime before loading a new variant. No game/SDK binaries are redistributed.

Validation: full build, strict Clippy and 40 tests; synthetic save/metadata preservation checks and the earlier native catalog, hardware-placement, sandbox/EDD and multiplayer hash evidence documented in VALIDATION.md. Manual UI interaction is tracked separately.

The public version sequence starts here: **0.1.0 → 0.1.1 → 0.1.2 → …**. Earlier internal preview deliveries remain historical and are not the public release numbering.
