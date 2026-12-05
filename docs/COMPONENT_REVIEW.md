# Component review — 2026-12-04

Current local v0.1.3 refinement. No signing, push or release publication is part of this review.

## Shared size scale

| Name | Height | Font |
| --- | ---: | ---: |
| XS | 24 px | 13 px |
| SM | 28 px | 14 px |
| Normal (default) | 32 px | 14 px |
| LG | 36 px | 15 px |
| XL | 40 px | 16 px |

Heights are logical pixels. Native inputs/buttons and advanced controls share the same metrics. Every supported size has a simultaneous independent live example. One full-width workbench uses the direct Light/Dark header switch, preserving edited values.

## Current changes

- Primary and semantic hover fills use a larger contrast shift; neutral hover surfaces are distinct in both themes. Disabled controls retain their non-interactive state.
- Top-level Lab navigation clears the previous sidebar search/scroll and opens alphabetic index zero. The initial Components route is Accordions.
- Alerts use borderless semantic surfaces.
- The color picker uses the shared TabBar for Presets, Color field and Values. Eighteen families with eleven shades plus eight brand/neutral presets restore broad color choice. HSV selection and synchronized HEX/RGB/HSL editing remain available.
- Data-table titles are labels. A compact right-side funnel icon opens filters; a separate original sort control handles sorting. Clearing sorting restores source order. The original three-column example and capacity formatting remain.
- Filter operators compose the shared NORYX select trigger/options inside the existing popup with keyboard support. GPUI 0.2.2 rejects nested deferred drawing; the previous advanced Select caused that assertion. Standalone advanced selects retain their established rendering.

## Ownership and validation

Generic controls stay in noryx-ui and the attributed compatible GPUI control base. Application-specific cards remain in noryx-uptime-ui. Tools keeps the optional catalog disabled; public review builds keep Diagnostics disabled.

Current evidence belongs under review/component-scale-2026-12-04. Earlier refinement receipts describe previous candidates. Windows workspace validation, complete builds, final binary hashes and isolated own-window capture results are recorded in the new receipt after completion. Native captures are limited to the authorized isolated Component Lab without activation or desktop input takeover. Linux test-context checks do not certify a new Linux distribution or native compositor appearance.

## Final resumed review

The restart checkpoint is completed. Final Windows workspace Clippy/format checks pass with 86 tests; the saved final isolated Lab run passes all 13 tests, including the numeric filter mouse path and Boolean sizing. The complete optimized Lab build includes the last Checkbox/Radio touch-area and XL-glyph adjustments. Its dev export matches the audited release executable by SHA-256.

The renewed authorized native audit passes all 114 page captures and six overlays. Final own-window evidence is under review/component-scale-2026-12-04/resumed-final; exact hashes and scope are in review/component-scale-2026-12-04/verification.json. Dark Boolean controls were visually inspected in the final build. Earlier captures also document the unchanged Buttons, Alerts, Tables and light Inputs.

Current review executable: dev/component-lab/noryx-component-lab.exe. Restart an already-open instance to use the new build. Tools remains diagnostics=false. All changes remain local and uncommitted; no signing, push, CI dispatch or publication occurred.


## Overlay refinement candidate

The next local review replaces notification outlines with semantic filled surfaces, uses full-height inset side sheets with a scrollable body, and switches the color editor to segmented Presets / Color field / Values tabs. Dialogs and sheets share the same app-owned, memory-only Windows blur; Linux retains the existing dim fallback. Settings rows now use the same background token as islands in both applications.

Shared tooltip timing is 120 ms instead of GPUI's fixed 500 ms. The optional catalog registers this host for button/switch tooltip metadata; both native app captions use the same core host without enabling the optional catalog in Tools. The provider has no global input or desktop capture access.

Validation and final executable hashes for this refinement are recorded separately under review/component-overlays-2026-12-04. The completed scale review above remains historical evidence for its own binaries. No commit, push or release publication is included.


### Overlay candidate verified

Strict Windows workspace checks and all 86 tests pass; 15 isolated Lab tests pass, including full-height sheet geometry/Escape dismissal and actual short-delay tooltip paint/dismissal. GPUI 0.2.2 retains stale debug bounds, so the latter regression observes drawing directly. Both complete optimized Windows builds were exported and matched by hash.

The renewed authorized native audit passed 114 Light/Dark pages and six overlays, plus four synthetic Tools pages. Windows Sheet and Dialog memory blur was confirmed in both themes; notification outlines are absent. Tools Settings rows use the shared island surface. Native logs are empty. Evidence and exact hashes: review/component-overlays-2026-12-04/verification.json. Tools avatar samples are synthetic placeholders, not release media. No Linux distribution was rebuilt; Linux retains dim overlays. Nothing was signed, pushed or published.


## Tools Settings islands

Uptime Tools now composes each setting/read-only row as a separate 8 px-radius island, retaining the shared row/control renderer. The former full-page filled container is removed; the scroll canvas uses the workspace background. Page title and Game & mods actions are separate islands. Row gaps remain 8 px, including repeated mod-location rows. This is a Tools-only composition change; the Component Lab executable remains the previously verified build.

Windows build and isolated synthetic Tools capture evidence for this follow-up are saved under review/settings-islands-2026-12-04 after verification. No signing, push or publication is part of this follow-up.

## Icons catalogue — 2026-12-04

The independent Icons area and shared `noryx_ui::icons::{Icon, IconName}`
component are ready for local review. Application labels and the public API use
Icons; provider attribution appears only in licensing and source provenance.

The pinned Hugeicons Core Free Icons 4.4.0 package contributes all 6,100 actual
icon definitions in Stroke Rounded. A versioned offline snapshot preserves the
59 official website categories. 211 package entries without a proven website
assignment remain accessible under Uncategorized. Thirteen website names absent
from this package are recorded in source provenance rather than fabricated.
Category counts refer to the embedded package, including its compatibility names.

The browser provides live combined name/category filtering, bounded 96-card pages,
selected-icon previews at XS 24 / SM 28 / Normal 32 / LG 36 / XL 40 px and a Copy
code action. Appearance changes retain browser state. Input focus/caret changes
do not reset pagination; only an actual search-text or category change does.

Validation: strict Windows Clippy and format checks pass; 33 UI/Lab tests pass,
including rasterization of every embedded SVG at 24/32/40 px. An additional
19 core-library tests pass with catalog disabled. The importer reproduces the
generated source outputs after validating the upstream SHA-512. The complete
optimized Lab-only build and fixed dev export match by SHA-256. The newly
authorized six-view app-owned Icons audit passes with empty stderr, and all six
captures were visually inspected. This was performed without activation,
desktop input takeover or desktop locking; no native Linux claim is made.

Evidence: `review/hugeicons-2026-12-04/verification.json`.
Review executable: `dev/component-lab/noryx-component-lab.exe`.
Tools EXE and `dev/windows-build.json` remain byte-identical to their pre-build
hashes. No Tools source, runner, CI, vendor control, release or installation was
changed by this task. All changes remain local and uncommitted.

## UI library refinement — 2026-12-04

Current local candidate completes the independent UI/Lab requests:

- Notifications use neutral application islands and shared text colors, with semantic
  internal icons, an always-visible close action and wrapped content. Default minimum
  reading time is 8 seconds for info/success, 12 for warnings and 15 for errors.
  Title/message length increases this to 30 seconds; explicit duration overrides
  accept 1–300 seconds. Owned timer tasks pause on hover and resume the remainder.
  Persistent notifications and the native-root NotificationList API remain compatible.
- All 109 functional compatibility SVG paths, including all 86 advanced-control
  icon names, resolve to the one internal Icons catalogue. The old separate icon
  asset dependency/fallback is removed. Original NORYX branding SVGs are preserved.
- Select labels have explicit centered line-height; checkmark slots use centered
  flex layout. The existing popup layering and table filter composition are retained.
- Icons uses a continuous virtualized grid, without pagination or an inline details
  panel. Clicking an icon opens the existing shared modal with all five sizes and
  Copy code. Selected marks are positioned outside text flow, and long captions are
  bounded to three lines so uniform rows remain stable. Full names remain in the modal.
- Core TextInput now handles Unicode/grapheme-safe double-click word selection,
  whole-word dragging and triple-click selection. Advanced inputs retain their
  existing implementation. The actual double-click event path is regression-tested.
- Sidebar, SidebarGroup and SidebarItem supply the flat/grouped navigation API.
  Both actual Lab navigation surfaces use the shared frame. The Sidebars route has
  independent live examples. Bounded height, pinned header/footer and overflowing
  content have a real composition regression.
- Agent guidance ships in crates/noryx-ui/AGENTS.md and API recipes in
  crates/noryx-ui/docs/COMPONENTS.md. They document ownership, persistent state,
  integration, licensing, safe validation and application boundaries.
- Visible branding bounds confirmed the symbol was approximately 2 px too low in
  the supplied Tools screenshot. The common brand renderer now applies a -2 logical
  px optical correction. Final Lab visible centers differ by only 0.5 px; SVG geometry
  is unchanged. The Tools adapter delegates to this renderer and inherits the fix
  on its next build; this task did not build/export Tools.

Validation: scoped format and strict Windows Clippy pass; 36 Windows UI/Lab tests,
21 core-library tests without catalog, and 56 Linux in-memory UI/Lab tests pass.
The Linux suite includes real notification hover/timing, word-selection, last-icon
scroll/modal and bounded-sidebar events/layout. No Linux distribution was built.
The complete optimized Windows Lab build is exported at the fixed dev path.

Freshly authorized final native audits pass: 118 Light/Dark component/settings
views, two open select popups, six overlay views and eight targeted virtual-grid/
modal views. Both stderr logs are empty. Selects, notifications, sidebars and
Light/Dark icon modals were visually inspected; branding pixel bounds were measured.
All captures are synthetic app-owned windows, without activation, desktop input
takeover or desktop locking. Exact hashes and evidence:
review/ui-icons-notifications-2026-12-04/verification.json.

Workspace-wide format checking encountered the other chat's in-progress
apps/noryx-uptime-tools/src/editor/probe.rs; it was preserved. UI/Lab package-scoped
format checking passes. Nothing was signed, committed, pushed or published.


## Sidebar, popup motion and global font alignment — 2026-12-05

The shared SidebarItem now uses neutral active surfaces, accent active icons and
no navigation checkmark. Flat/grouped row gaps are both 4 px. A right-aligned
`.badge(...)` slot accepts shared badges; actual Components, App-specific and Icons
navigation use this renderer. Icon category counts/representative icons are cached
instead of recomputed across every render.

Dropdown options have 2 px separation, 70 ms pointer/keyboard highlight tweens and
90 ms opening fades with immediate input. Selects, popovers, menus and the existing
table-filter surface retain their popup/deferred layering. Menu routing hover and
the animated child's hover use matching wrappers to respect GPUI's single-listener
rule. Disabled entries have no routing hover/actions; separators retain their fill.

Text alignment was audited across all 58 components. Exo 2's asymmetric ascent/descent
caused the visible low baseline. `fonts::FontProfile` now applies -0.10 em once when
registering an in-memory copy: hhea/OS/2 metric pairs shift equally, keeping line
heights, widths, outlines, kerning and variation data unchanged. The licensed source
TTF remains hash-identical. This covers core labels, raw strings/badges, catalog
controls, tables, tooltips, modals and editable text together. System comparison
retains native Segoe UI metrics (zero profile adjustment). Removed the intermediate
navigation-only top offset. Future bundled fonts get one central profile rather
than offsets in components. The original symbol's separate geometric alignment
remains unchanged. README, COMPONENTS.md and crate AGENTS.md document the contract.

Validation: scoped format/strict Clippy, 38 Windows UI/Lab tests, 23 core tests without
catalog and 60 Linux in-memory UI/Lab tests pass. Regressions include real dropdown
hover/click during opening fade, disabled menu items, equal sidebar gaps/right badge
bounds and the nested numeric table-filter path. Full optimized Windows Lab build
passes. No Linux release/native compositor certification.

Fresh user consent covered all Lab components, both themes, five sizes and both
font options without activation/global input/desktop locking. Native matrices pass:
126 Exo 2 views + 126 System views + 8 targeted Icons views, with empty stderr.
All Exo 2 pages were reviewed in component overviews; sidebars, inputs, open selects,
Icons categories/modal and Light/Dark examples received detailed inspection.
After a Linux-test-only selector correction, the repeated full build has identical
.text/.data/.pdata/.rsrc/.reloc sections. Only PE debug metadata and the diagnostic
source-line constant differ; the final exported EXE additionally passes 16 focused
Icons/select/overlay views. Both artifact hashes and comparisons are preserved in
review/sidebar-navigation-2026-12-04/verification.json. The final executable is
`dev/component-lab/noryx-component-lab.exe` with its own windows-build.json.

This task did not write/build/export Tools or alter its build manifest, runners or
CI. Concurrent pending work remains intact. No signing, commit, push or publication.


## Global font baseline calibration corrected — 2026-12-05

User review showed the preceding -0.10 em profile raised main-menu text, regular/
password inputs and buttons too far. The shared Exo 2 profile now references the
cap-height band: source ascent 999, signed descent -201, cap height 690, 1000 units/em
give -0.054 em geometrically. A geometric-only native comparison still left a 1 px
error in regular 14 px inputs. A new GPUI layout regression proves editable lines
are centered in all five frame sizes. GPUI Windows/Linux glyph painting has one
vertical subpixel variant and floors baseline origins, explaining the raster loss.
The profile therefore adds a shared +0.036 em raster allowance (about half a pixel
at 14 px), for a **final -0.018 em** baseline adjustment. This supersedes -0.10 em.

The calibration belongs only to the font profile. No input/button/menu/caret offset
was added. Original font bytes, glyph outlines, horizontal metrics and line heights
remain unchanged. Future fonts use the same cap-height reference with real raster
verification. README, COMPONENTS.md, provenance and crate agent instructions explain
this; regressions protect both the font band and editable-line/frame centering.

Scoped format, strict Clippy, 38 Windows tests, 61 Linux in-memory tests and the
complete optimized Windows Lab build pass. With renewed, specific user consent,
126 final native Light/Dark component/settings/select/overlay views pass with empty
stderr (164 app-owned captures including overflowing-page bottoms). Main-menu,
normal inputs/buttons in all five sizes, and password inputs were inspected.
Final pixel comparisons cover the menu, all five button/input sizes and the live
input: visible cap centers differ from control centers by at most 0.5 px, compared
with 1–1.5 px high in the preceding user-reviewed build. Exact source/artifact hashes
and evidence: review/font-baseline-2026-12-05/verification.json and
pixel-alignment-final.json. Intermediate captures are retained as diagnostic history.

Only dev/component-lab/noryx-component-lab.exe and its own windows-build.json were
exported. No Tools edits/build/export, no CI changes or Linux distribution builds,
no signing/commit/push/publication. Preserve the active checkout and pending work.


## Badge, sidebar and component-module batch validated — 2026-12-05

The approved Badge component now replaces the old Div badge factory. It measures
styled text/padding at layout time, remains content-wide in columns and respects
parent alignment in title rows. Standard badges are 24 px; SidebarItem applies the
18 px compact preset (12 px font, 16 px line-height, 6 px horizontal padding).
Repeated .badge calls append, .badges accepts a list, and a 4 px right-slot gap
keeps multiple badges together. Groups and rows fill the available viewport.
Primary is filled NORYX blue; Accent is subtle blue. The complete shared semantic
palette is supported, along with explicit GPUI styling. Examples and the approved
Div-to-Badge helper migration are in crates/noryx-ui/docs/COMPONENTS.md.

The resumed regression found and fixed an ID-lifetime issue: Badge retains its
assigned ID after moving the inner Div into layout state, so Stateful<Badge>
works through prepaint/paint. Its compact preset is now covered by the ID-assigned
count fixture. Native palette inspection also found literal RGB foregrounds being
remapped as Theme tokens (white Warning ink in Light). PaletteEntry::filled_colors
now supplies literal colors to both filled badges and buttons; a regression guards
the dark Light-Theme Warning foreground. FontProfile remains unchanged.

Base renderers are organized into 16 focused components/ modules and their existing
component-specific root modules. The simple Theme convenience API is retained;
the user explicitly approved Badge's new concrete return type. All 41 moved method
bodies were preserved mechanically; only button_variant subsequently changed for
the intentional palette correction. Other application/chat changes remain intact.

Final validation: scoped format and strict Clippy pass, 39 Windows tests and 63
Linux in-memory UI/Lab tests pass, and the complete optimized Windows Lab build
passes. Renewed specific consent covered title badges, all colors, full sidebar
rows/multiple compact badges and Icons counts in both themes. Six final native
app-owned views pass with empty stderr; all six were visually inspected. No global
input, window activation, desktop capture/locking or real game/save data was used.
Only the canonical dev/component-lab EXE and its own manifest are exported. No Tools
EXE/build manifest, CI, signing, commit, push or publication was performed here.
Exact evidence: review/badges-sidebar-2026-12-05/verification.json.
