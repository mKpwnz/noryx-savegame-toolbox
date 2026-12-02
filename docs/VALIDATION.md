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

The eighteen Rust tests cover byte preservation (including non-JSON MessagePack map keys and floats), unknown registry fields, retention/removal of selected registrations, live-reference scans, automatic collision-free output names, SDK-style version ranges, dependency cycles, hardware/scenario bundles, malformed/truncated/trailing data, Steam VDF parsing, independent run/snapshot grouping, native caption style flags, Workshop image URL/payload limits failed-review progress, native frame limits, sandbox cash validation and automatic EDD upgrade filtering. The complete build runs formatting checks, strict Clippy, tests and an optimized build before producing portable output.

The built executable was also exercised end-to-end: four hardware packs added and natively loaded; unused AI/Game Hosting registrations removed and natively loaded; removal of racked NORYX hardware blocked; exact source and backup bytes checked; existing output overwrite refused; variant title and original thread ID checked.

The GPUI interface is in English and uses the user's NORYX branding and System/Light/Dark appearances. Unused hardware registrations can be queued for removal; live equipment/scenario references and remaining dependencies block unsafe removal. Real thread metadata and saved titles are read from Uptime's `threads.json` and per-save metadata. Mod management preserves both. Sandbox creation adds only its own new run-index entry, preserving existing entries and unknown fields and saving an exact index backup.

Version 0.5.0 uses rounded workspace islands, wider resizable Savegames/Snapshots columns, a top menu, full pending-change fills, readable versions/status badges, optional Steam previews and separate Settings categories. System appearance is the default, with persisted Light/Dark overrides and sidebar widths. Small text and status pairs are checked for a 4.5:1 minimum contrast in both modes. Editable settings use explicit controls; read-only information is marked and rendered as plain values. Inputs have borders and hover/focus feedback.

Activity dialogs receive a complete bounded step plan before the background operation starts. Actual scanning, validation and writing events advance a monotonic checklist and update bounded detail. Large change sets are summarized. Tests verify initialization, event ordering, detail bounds and failure behavior. Success/error callbacks close dialogs; operation identities ignore stale messages. The Windows caption remains OS-owned, with explicit caption/system-menu/resize/minimize/maximize styles. DWM caption/background/text colors follow the effective appearance. Icon rendering embeds seven sizes (16–256 px); the build loads final EXE resources and checks Windows product/version metadata.

The new GUI was not opened or operated automatically, respecting the user's stopped UI-testing session. Native caption interaction, visual layout and click testing remain pending manual review. The resource/style tests do not claim to replace those checks.

No copyrighted game models, SDK binaries, player saves or private test artifacts are distributed in this repository.

## Native sandbox creation

The Rust application directly communicates with a private installed SDK runner over bounded uncompressed JSON stdio frames. The runner is never started with Steam or a public listener. Maps and line choices come from its native catalog; each map supplies a newly booted native EDD profile. No game assets or runtime executable are bundled.

A 24-combination matrix covers four discovered maps × six native EDD profiles. Twenty-two compatible combinations succeed; MMR on Garage/Basement is refused because the chassis is deeper than the fixture rack, with no new save/index writes. Each successful result is reloaded a second time natively and checked for selected map, exact starting cash, matching root-level slots, exact index backups, zero customers/hosts/switches/workloads, chosen EDD/start line, matching power ports/cables/rack anchors, native modded marker, metadata title and new run name. Existing synthetic world bytes, index entries and unknown index fields remain intact. Native Metro EDD upgrades to 100 and 200 Gb/s succeed; 400 Gb/s is rejected by the actual handoff port limit.

The EDD is also recorded in the native sandbox progression step. Without that binding, the engine replaces it with the map's default on reload. Native site caps are preserved; the active EDD's WAN port constraints govern actual line upgrades. New worlds retain their fixed uplink rack and power infrastructure. No existing player world is an input to the creator.

Workshop preview lookup was verified for the four installed NORYX Workshop items, including actual cached image bytes. The GUI renders those files asynchronously and uses a neutral icon if preview lookup or image decoding fails.

Carrier and MMR equipment templates are produced through temporary private SDK scenarios. Known built-in SKU identifiers are used to ask the installed engine to instantiate equipment; port counts, media, chassis dimensions, power, start line and compatible upgrades are read from the resulting native saves/catalog. No proprietary template is distributed. The final sandbox copies only native equipment state and its progression binding, and has no temporary discovery-pack registration.

MMR is verified as 16 × 400G QSFP-DD, 2U, placed at U41–42 in full-depth Data Center/Campus racks. Native upgrades to 100, 200 and 400 Gb/s succeed and the 400G line survives another native save/load. Power ports, cables, rack routing, exact starting cash, empty customers/hosts/switches/workloads, run-index backups and preserved existing entries are checked. Metro EDD's 400G refusal remains independently checked.


## Version 0.5.1 workspace and modded status

The full build runs strict Clippy, 26 Rust tests, optimized compilation and embedded EXE asset/version checks. The new tests distinguish saved true/false markers, a historically modded save with no active packages, pending/unknown states and unsupported bytes. An unsupported synthetic file remains byte-identical after inspection. Both appearance contrast tests remain passing after darkening the palette.

Status lookup is asynchronous and scoped to the selected library group. A refresh advances its generation, so a response from an earlier library generation cannot update the refreshed list. Status is derived through the existing bounded CSIMC reader. Neither filenames, titles nor installed packages are used to infer the flag. New variants and creator outputs are already known to be gameplay-modded; no synchronous world parse is added to their UI completion callbacks.

The Components page reuses the actual visual factories and live text-input entity, not a second visual implementation. It does not write saves or change real sandbox inputs. No Computer Use was performed. Floating margins, layout alignment, image appearance, input focus and mouse behavior still require manual review.

The SDK transport, native sandbox creation, package validation and surgical migration modules are unchanged from 0.5.0. Their prior hash-bound native evidence remains identified separately in validation.json. New release metadata does not relabel old native test runs as a new binary test.


## Version 0.5.2 integrated controls and scroll viewports

Full build: 28 Rust tests, strict Clippy, optimized executable and embedded asset/version checks. The integrated-style test proves that system-menu/resize/minimize/maximize bits remain while WS_CAPTION is cleared. Source inspection of the pinned GPUI 0.2.2 Windows backend confirms that transparent titlebars use its non-client layout path and WindowControlArea Drag/Min/Max/Close map to native Windows hit tests/actions. The app uses disjoint regions: logo/free space for dragging, and dedicated controls for each action. No duplicate button click handlers or app-specific window subclass are installed.

The shared scrollbar implementation attaches persistent GPUI ScrollHandles to ten viewports. It paints from post-layout viewport/range/offset data, reserves a gutter and handles thumb drag/track click. Pure geometry tests cover content ratios, exact ends, overscroll clamping, short tracks and invalid/non-overflow inputs. These tests are not a claim of manual scrollbar interaction verification.

The GUI was not opened automatically. Actual hit testing, dragging, window state changes, scroll wheel/thumb/track behavior, two-column modal appearance and single-row EDD layout remain pending manual review. Synthetic CLI checks and byte-normalized comparisons keep the unchanged native/migration core evidence separate from UI interaction evidence.
