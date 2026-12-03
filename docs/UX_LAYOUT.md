# Window and sidebar layout

## Implemented application changes

- Header mouse-down capture moved to the full root surface, with the same strict header/caption-button bounds. Empty header space therefore participates in double-click and drag handling. Repeated click pairs toggle maximize/restore; Windows releases its own mouse capture before posting the native maximize command. No synchronous native system-command dispatch or parallel hit-test caption handler was added.
- Savegames and Snapshots use one fixed 300 px folder-style sidebar. Initially it shows Savegames; choosing a savegame replaces the list with its snapshots. A Back to savegames action with an animated chevron and the selected savegame name appears above Snapshots. Back preserves the current group, selected snapshot, loaded mods and planned changes; choosing that same savegame returns to its snapshots without reloading or clearing the plan. Choosing a different savegame clears its predecessor's selection as before. Refresh resets navigation to Savegames. Resize grips, collapsed rails and persisted width settings are removed; legacy width keys are ignored.
- A one-shot 160 ms eased fade and 6 px directional slide accompanies route changes. Unrelated asynchronous status updates retain the animation identity rather than restarting it. The sidebar viewport clips the small motion so the mod workspace stays fixed.
- The 308 px brand area keeps the menu aligned with the content beside the single sidebar. Settings follows all tools in the menu; only the update action follows it before window controls.
- Savegames/Snapshots retain a single 8 px inner inset. When vertical content overflows, an 8 px gap separates the content from a dedicated 8 px scrollbar target with a 4 px thumb. There is no overlay on cards and no reserved scrollbar width without overflow. This applies to mod lists and other vertical scrollers too. An after-layout observer requests another frame only when the overflow state changes.
- Windows maximization now sets WM_GETMINMAXINFO maximum position/size from the current monitor work area. A bounds-only subclass forwards first to preserve GPUI minimum tracking sizes, leaves all other input/caption handling with GPUI, and removes itself on destruction. No exclusive fullscreen mode is used.
- EDD tiles are ordered by per-port capacity and then WAN-port count: Residential 1x1G, Business 2x1G, Carrier 2x10G, Aggregation 4x25G, Metro 4x200G for the current native profiles. Only display order changes; native EDD selection, templates and upgrade binding are untouched.
- Settings and Sandbox share the same sidebar-item primitive, header/body island layout, icon position, title/description typography, spacing and selected/idle surfaces. Settings navigation has its own persistent scroll handle.
- The redundant SETTINGS / GENERAL breadcrumb and generic subtitle were removed. The page title is 20 px, with tighter 24 x 16 px content padding.
- Map SVGs were extracted from the user-supplied Wiki page and matched by all vector paths to the MIT free Hugeicons package. Provenance and license are in assets/map-icons-provenance.json and assets/MAP_ICONS_LICENSE.txt; the license is embedded in the app notices.

## Design reference

Use the actual application, its current screenshots and the implemented GPUI components as the visual reference. Future external design files must preserve the application's exact layout, typography, spacing, icons and component states before serving as an implementation source. A tool-hub layout has not yet been accepted or implemented.
## Validation and limits

Full Windows and Linux builds pass strict project Clippy and 52/41 tests. Two existing tests now canonicalize their own fixture root to support the isolated linked build cache; runtime save/package symlink refusal is unchanged. No original save, installed mod or game installation changed.

A pre-change isolated UI check reproduced a double-click on empty header space failing to maximize. Computer Use was then stopped at the user's request to let them work in parallel. The root-capture correction and current sidebar geometry have not been retested through live input; an ordinary Windows maximize/restore/drag check, taskbar clearance, folder navigation and transitions and scrollbars with/without overflow remain manual. Tests cover monitor work-area geometry with a taskbar on each edge, negative monitor coordinates and invalid rectangles; they do not prove live window behavior. Builds do not prove OS interaction. No further desktop automation was performed.

A dedicated isolated application test-command interface is a future option; it has not been added by this change. The release remains unpublished and its prior draft assets have not been replaced by this follow-up.
