# NORYX | Uptime Tools 0.5.2

The separate system titlebar is removed. A compact 48 px row contains the NORYX lockup and version badge, navigation aligned with the Snapshots column, and minimize/maximize/restore/close controls at the far right. GPUI's Windows backend handles explicit native window-control hit regions; no overlapping whole-bar drag region or duplicate click handlers are used. Logo and unused menu-row space provide drag regions. Native resize/system-menu styles and embedded EXE/taskbar icons remain. Controls remain accessible during operation dialogs.

Operation dialogs use a brighter floating surface with two columns: summary/planned changes on the left and a compact prefilled task checklist with live detail on the right. Checklist gaps are 2 px with 4 px vertical row padding. Both panes have independent scrollbars when needed. Planned work is still shown before processing; events remain real and monotonic.

All scroll viewports now have persistent handles and visible scrollbars when content overflows: Savegames, Snapshots, both mod lists, Settings, New sandbox, Components, both dialog columns and the horizontal EDD selector. The thumb reflects content ratio and scroll offset and supports dragging and clicking the track. Content reserves a gutter so the bar does not cover it.

Settings categories use inset tiles with icons, descriptions and selected-state styling. **Starting EDD** is renamed **EDD**; all choices stay in one compact horizontal row, scrolling horizontally if necessary. Duplicate pending-addition text on mod cards is removed.

Validation: full optimized build, strict Clippy and 28 Rust tests. Added geometry checks cover proportional thumbs, endpoints, bounds, tiny tracks and non-overflow/invalid cases. The native window-style test verifies required controls with WS_CAPTION removed. Embedded icon/product checks and isolated synthetic save-status/variant checks pass. Migration and native sandbox source modules are unchanged. No live GUI or player saves were used in development tests. Native hit testing, drag, maximize/restore, scrollbar interaction and visual layout require manual review; the release remains a draft.

Latest test EXE: `target/release/noryx-uptime-tools.exe`. The previous `target/release/noryx-savegame-toolbox.exe` path remains a build-refreshed alias.
