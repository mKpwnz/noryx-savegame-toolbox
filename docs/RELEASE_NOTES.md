# NORYX Savegame Toolbox 0.1.0

Standalone Windows x64 release candidate, built with Rust and GPUI.

- Automatically discovers Uptime, Steam/Workshop mods and the save library.
- Groups saves by their real threads and shows saved titles, scenario, location and balance.
- Adds validated hardware packs, including the hardware in NORYX AI and Game Hosting, without changing the existing scenario.
- Removes unused hardware registrations after checking saved references and dependencies. In-use content is blocked.
- Saves a uniquely named variant beside the original automatically, with a separate visible title, backup, preserved thread metadata and audit receipt.
- Compact English dark UI, original NORYX logo and the #0792f1 palette.

Full build, strict Clippy and ten Rust tests pass. Native test worlds confirm addition/removal, catalog population, purchase, rack placement, save/reload and multiplayer package hash checks. No player saves were migrated by these tests.

Tested with Uptime 0.1.87 / CSIMC. Global customer/service/event content, script migration, in-use removals and unsupported save formats are excluded. The final UI interactions await manual review; this release remains a draft.

The custom sandbox creator is planned for step 2 and is not included.
