# Layout follow-up and design proposal

## Implemented application changes

- Header mouse-down capture moved to the full root surface, with the same strict header/caption-button bounds. Empty header space therefore participates in double-click and drag handling. Repeated click pairs toggle maximize/restore; Windows releases its own mouse capture before posting the native maximize command. No synchronous native system-command dispatch or parallel hit-test caption handler was added.
- Savegames/Snapshots have one 8 px inner inset rather than nested padding. Vertical scrollbars overlay the existing 8 px gutter and no longer reserve a permanent 12 px column, including when there is no overflow. A 4 px thumb stays within its 8 px pointer target; sidebar tracks respect the vertical inset.
- Settings and Sandbox share the same sidebar-item primitive, header/body island layout, icon position, title/description typography, spacing and selected/idle surfaces. Settings navigation has its own persistent scroll handle.
- The redundant SETTINGS / GENERAL breadcrumb and generic subtitle were removed. The page title is 20 px, with tighter 24 x 16 px content padding.
- Map SVGs were extracted from the user-supplied Wiki page and matched by all vector paths to the MIT free Hugeicons package. Provenance and license are in assets/map-icons-provenance.json and assets/MAP_ICONS_LICENSE.txt; the license is embedded in the app notices.

## Proposed design, not implemented in the app

The native design/NORYX-Uptime-Tools.figcraft file contains a tool hub, contextual tool navigation, eight Dark/Light screens, reusable component/variant sets, text styles and color variables. Native prototype links connect the hub to each tool and back. The file is the reviewable design source for the future navigation redesign. The application still opens its existing Mod manager page.

## Validation and limits

Full Windows and Linux builds pass strict project Clippy and 49/40 tests. Two existing tests now canonicalize their own fixture root to support the isolated linked build cache; runtime save/package symlink refusal is unchanged. No original save, installed mod or game installation changed.

A pre-change isolated UI check reproduced a double-click on empty header space failing to maximize. Computer Use was then stopped at the user's request to let them work in parallel. The root-capture correction and current sidebar geometry have not been retested through live input; an ordinary Windows maximize/restore/drag check remains manual. Builds do not prove OS interaction. No further desktop automation was performed.

FigCraft CLI creation, native reopen, native-to-JSON-to-native round-trip and CPU exports passed. The native document and representative Dark/Light/component renders were inspected. No FigCraft UI or user design document was controlled. A dedicated isolated application test-command interface is a future option; it has not been added by this change. The release remains unpublished and its prior draft assets have not been replaced by this follow-up.
