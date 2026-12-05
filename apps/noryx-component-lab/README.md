# NORYX Component Lab

Development workbench for the shared NORYX GPUI toolkit, using the same Blue #0792F1, Exo 2, neutral navigation and integrated window chrome as Uptime Tools. All examples use synthetic data; the Lab does not discover games or saves.

## Current build

Windows: `dev/component-lab/noryx-component-lab.exe`. This fixed path is refreshed by the developer build. Linux output is refreshed by a full Linux workspace build. The Lab is excluded from Tools release downloads.

## Explore

There are 58 component routes, with one component per page. Generic Components and App-specific components are separate top navigation areas; the latter groups Uptime Tools cards and mod actions. Each sidebar is alphabetically sorted and has a live search. A direct Light/Dark switch in the page header changes the full-width workbench while preserving live values and selections. Workbench appearance/font comparisons do not change Tools' fixed Exo 2 font.

Buttons, text inputs and advanced input controls support XS / SM / Normal / LG / XL (24/28/32/36/40 px). Semantic colors are centralized in the toolkit. Badges fit their label by default; the gallery includes explicit stretching. Tags classify/filter content; badges show a status or count. The tag demo is selectable.

Try the navigation/sidebar live examples, input stepping and reveal, accordion sections, compact date pickers, the three color-picker tabs, resizable panels, selectable tree nodes and the global island status bar. Data tables have column menus with sorting, text/numeric operators and searchable individual enum/array values. Filters combine across columns; selected rows retain their text.

## Verification

`./build.ps1` and `bash ./build.sh` perform complete workspace lint, tests and optimized builds. The catalog depends on the attributed compatible GPUI control patch under `vendor/gpui-component`; consumers do not duplicate implementations.

The Windows-only `--ui-layout-check EMPTY_ABSOLUTE_DIRECTORY` opens only this app and captures its own synthetic-data window, without activation or global mouse/keyboard access. Obtain explicit consent before a new native audit. Headless checks and builds alone do not certify every visual interaction. Windows dialogs use a temporary memory-only blur of this app's own client; Linux uses the dim-overlay fallback until an app-internal capture path is available.

Sized controls appear as XS, SM, Normal, LG and XL live examples on the same page, with independent values and no size-switch buttons. The Light/Dark switch remains in the page header.

## Icons area

The dedicated **Icons** navigation area lists all 6,100 embedded free Stroke Rounded
icon definitions. Its sidebar uses the 59 official categories plus Uncategorized
for package entries without a matching website assignment. Search and categories
combine locally; a virtualized grid renders only the visible rows while every
result remains continuously scrollable. Selecting a card opens the shared modal
with its name, category, all five sizes and a copyable `noryx_ui::icons::{Icon, IconName}` example. The appearance switch retains
the active query, category, scroll position and selection. Sources and license attribution
belong to the shared library; the Lab contains no duplicate artwork or renderer.

The Sidebars route demonstrates the shared flat/grouped Sidebar API, which also
powers the actual Lab navigation. Agent integration guidance ships in
crates/noryx-ui/AGENTS.md and crates/noryx-ui/docs/COMPONENTS.md.

Sidebar refinement: flat/grouped rows use identical 4 px gaps and accent icons
without navigation checkmarks. Real Components, App-specific and Icons navigation
consume this renderer. Icons category counts and demo counts use SidebarItem's
right-aligned shared badge slot. All text uses the central fonts::FontProfile
baseline normalization, including raw GPUI strings and editable/catalog text. Dropdown option gaps are 2 px with 70 ms hover / 90 ms opening fades.

The Badges page demonstrates the complete shared color palette, standard/compact/
full-width badges and a real heading with multiple badges. Sidebars demonstrates
neutral counts, filled blue BETA and multiple right-hand badges. SidebarItem applies
the compact preset automatically; row width remains independent of badge content.
Core component sources are organized under crates/noryx-ui/src/components and
component-specific root modules; callers keep the same Theme convenience methods.
