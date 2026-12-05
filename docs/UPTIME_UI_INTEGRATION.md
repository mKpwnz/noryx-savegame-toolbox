# Tools integration with the NORYX UI library

Tools owns discovery, save data, routes and editor state. The toolkit owns visual
geometry, fonts, icons, controls, focus and popup rendering. Application cards
belong in noryx-uptime-ui. Preserve unrelated work in the shared checkout.

## Component inventory (5 December 2026)

| Tools surface | Shared implementation |
| --- | --- |
| Native window and overlays | catalog::Root; existing NORYX native header/window controls |
| All library, editor, Settings, Sandbox and Diagnostics sidebars | Sidebar, SidebarGroup, SidebarItem |
| Sidebar counters and BETA, entry/day/mod status badges | Badge; Primary for BETA; automatic compact sidebar slots |
| Theme and editable service enums | catalog::controls::select::{Select, SelectState} |
| Buttons, switches, input frames/editable text | Theme controls and persistent noryx_ui::input entities |
| Activity and portable folder dialogs | catalog::dialog::open_if with shared Dialog/blur |
| Operation steps | TaskList with domain-supplied state/labels |
| License download feedback | catalog notifications; version-pinned GitHub link |
| Update notes | shared Markdown renderer |
| Scrollbars, motion, status islands, typography and icons | noryx-ui renderers/tokens |
| Savegame, snapshot and mod cards | noryx-uptime-ui composed from shared controls |

No local select popup, operation modal shell or folder modal shell remains.
Select entities are created outside render and persist while their field is
editable. Save/Reset/Restore discard a field select; route changes dismiss its
menu. A deferred dialog predicate rejects stale async blur completions. The shared
caption stays available above modal hitboxes. Sidebar::area preserves independent
list viewport identities; Sidebar owns padding, overflow and scrollbar behavior.

All text inherits the central FontProfile without consumer baseline offsets.
The native Root uses the shared 16 px rem grid; mod lists explicitly use 8 px
gaps and nonshrinking cards. The former intrinsic-width grouped-sidebar issue is
addressed in the shared library, without consumer width/padding patches.

## Application additions

Each service page puts supported access/unlock and replica fields before advanced
settings. Existing native validation and safe unlock-removal rules remain.
Sidebar count badges cover mods, hardware/parts, network, customers and findings.
BETA marks individual experimental routes; service routes preserve drafts and
the single Review/Save pipeline.

Snapshot cards add a middle date/customer row. Known metadata customers=0 stays
zero; unknown counts show a dash. Supported snapshots can fill absent counts
asynchronously. Dates prefer saved_at metadata, then filesystem time. Long titles
and unknown status wrap rather than clip.

## Validation and delivery

Run strict scoped Clippy, Windows tests, in-memory GPUI event/layout regressions
and the complete Windows Tools build. Native captures require specific user
consent and isolated synthetic data. Review evidence is recorded under
review/final-ui-integration-2026-12-05. No signing, push, CI or publication is part
of this local integration; Linux distribution validation remains a release step.

## UI-library recheck after resume

Read docs/SESSION_HANDOFF_2026-12-05_UI_BADGES.md and the final library receipts.
The later changes retain Badge as the standard return type, appendable compact
sidebar badges, full-width groups and font calibration. Stable Badge IDs and
literal semantic contrast colors (including Light Warning) are inherited by the
Tools build. All Tools badge helpers already return Badge, BETA uses Primary
and counts use the same compact right-hand slot; no duplicate consumer geometry
or palette repair is needed. Native review includes Light/Dark Settings, actual
open Selects and a grouped service page.


## Device-table follow-up

Hardware now lists physical devices. Its owned component/module badges and
same-modal part selection are Tools domain composition over the shared Badge,
tooltip and Dialog APIs. Semantic colors remain toolkit-owned. The generic table
row action uses XS; the domain Fields-count column was removed. Source identity,
filters, sorting, double-click and central field staging remain unchanged.


## Measured package-size follow-up (0.1.4)

The Windows 0.1.2/0.1.3 packages measured 17,624,576 / 34,927,104 bytes. PE code grew by 7,447,040 bytes and read-only data by 9,501,696 bytes. The current shared icon registry embeds its complete 6,200,074-byte SVG pack; a runtime asset registry keeps all those bytes reachable even when Tools uses only some icons. Tools also enables the catalog and its shared initialization. Component Lab itself is not linked or delivered. The full notice text is about 4.6 MB in 0.1.3 and is externalized for 0.1.4. No toolkit-owned icon/initialization implementation was changed here; a future targeted-assets/init API belongs to the shared UI work.
