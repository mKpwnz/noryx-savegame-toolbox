# Native migration validation

Tested on 2 December 2026 with Uptime 0.1.87, protocol 83, save version 67 and the bundled SDK. All worlds were independent development fixtures. No player save or installed package was modified by these tests.

## Reproduced limitation

Selecting additional installed gameplay packs before loading an existing save does not add them. The native runner logs that the pack is not part of the world and loads without it. Merely installing or enabling a mod does not extend an existing save's registered pack set.

## Verified path

1. A separate native world was created without either NORYX hardware pack. A second fixture included an existing vanilla host, switch, rack, uplink, one customer, one workload and one hour of simulated progress.
2. The Rust migration core appended the validated hardware registrations to a copy, including ID, version, native SDK hash, gameplay/client requirements and pack kinds. All bytes outside the `mods` value were preserved.
3. Uptime's native load path accepted the copy and rebuilt its catalog: all 37 Server Collection SKUs and all 14 Networking SKUs appeared.
4. Native control and migrated worlds, loaded and saved without advancing time, differed only in `mods`. Cash, existing equipment, customer/workload data, progression, RNG and every other saved root field were identical.
5. A NORYX NX-AERO-1 host and NORYX NX-SW-1G switch were bought through native commands, delivered and racked in the test world. Native telemetry resolved six host ports and 46 switch ports, as well as their rack positions. This proves more than a metadata-only catalog listing.
6. The purchased/racked world was saved and loaded again natively; both devices and their connectors remained present.
7. Hardware bundles NORYX AI 0.1.8 and Game Hosting 0.1.3 were added with both hardware collections. The native catalog contained 37 Server Collection, 10 AI and 24 Game Hosting hosts. Compared with native control, only `mods` changed: scenario, rules, customer catalog, cash and progression remained identical.
8. A separate loopback co-op server accepted a joiner with matching art hashes, rejected a missing art pack and rejected a different hash at the same version. The local bootstrap seat was excluded from joiner assertions. No Steam or public networking was involved.

Selected user saves are **not** automatically declared natively validated. Each receipt records `staged_pending_native_load`; the user must load the new variant with the registered packs enabled. The tool does not launch Uptime or operate a player's live world.

The official SDK documents compatible version ranges, hardware reconciliation on update and matching art/locale hashes for multiplayer. The app preserves these rules and does not promise that arbitrary later hardware changes are lossless.

## Automated and UI checks

The thirteen Rust tests cover byte preservation (including non-JSON MessagePack map keys and floats), unknown registry fields, retention/removal of selected registrations, live-reference scans, automatic collision-free output names, SDK-style version ranges, dependency cycles, hardware/scenario bundles, malformed/truncated/trailing data, Steam VDF parsing, independent run/snapshot grouping and native caption style flags. The complete build runs formatting checks, strict Clippy, tests and an optimized build before producing portable output.

The built executable was also exercised end-to-end: four hardware packs added and natively loaded; unused AI/Game Hosting registrations removed and natively loaded; removal of racked NORYX hardware blocked; exact source and backup bytes checked; existing output overwrite refused; variant title and original thread ID checked.

The GPUI interface is in English and uses the user's NORYX branding and dark palette. Unused hardware registrations can be queued for removal; live equipment/scenario references and remaining dependencies block unsafe removal. Real thread metadata and saved titles are read from Uptime's `threads.json` and per-save metadata. Neither is modified in place.

Version 0.2.1 uses tool navigation, one grouped save library with individual snapshot pills, colored mod cards, animated activity dialogs and a dedicated Settings page. Discovery, snapshot loading, review and saving run on background tasks; activity state clears in both success and error paths. The dialogs use the GPUI animation scheduler without adding polling loops or fake progress percentages. The migration core remains identical to the natively verified 0.2.0 source. The Windows caption is OS-owned: the app explicitly enables caption, system menu, resizing and minimize/maximize styles. Unit tests check the style contract. The build renders the original NORYX vector symbol into seven icon sizes (16–256 px), embeds the icon/version resources, and verifies that the final EXE loads its small/large icon resources. Windows file metadata is checked as well.

The new GUI was not opened or operated automatically, respecting the user's stopped UI-testing session. Native caption interaction, visual layout and click testing remain pending manual review. The resource/style tests do not claim to replace those checks.

No copyrighted game models, SDK binaries, player saves or private test artifacts are distributed in this repository.
