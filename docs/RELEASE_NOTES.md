# NORYX | Uptime Tools 0.6.1

Fixes the window controls reported during manual testing of 0.6.0. Minimize, Maximize/Restore and Close now post explicit Windows system commands rather than relying on GPUI's caption hit-area fallback. The full header, including logo and empty space, uses the same native threshold-based move path as menu items. Double-clicking the header toggles maximize. The actual caption buttons remain separate click targets at the top-right edge.

The 64 px header surrounds 34 px menu buttons with exactly 15 px above and below. The previous extra gap below the header is removed. Loading overlays start below the full header, leaving window controls available.

Validation: full build, strict Clippy and 39 tests, including native action mapping and drag-region boundaries. Actual window interaction remains for manual review; the app is not opened automatically. The live diagnostics implementation and compatibility limits below are retained.

# NORYX | Uptime Tools 0.6.0

The library now has inset scroll areas and separate header islands. Inputs use 1 px borders, match 36 px buttons and share 4 px control corners; islands/flyouts use 8 px. Appearance has a reusable keyboard-aware Select, also shown in Components. Windows-style 46 × 32 caption controls are contiguous at the top-right edge. Logo/free space use native drag areas; menu-item drags cross a threshold before posting native SC_MOVE. Menu clicks remain navigation.

Diagnostics adds native Overview, Mod logs, Game log, Mods and Save diagnostics pages. It reads a hash-gated 0.1.87 Developer ModLog profile, loopback REST, the shared game logfile and selected saved state. Filters, follow, display pause, source states, real freshness, findings/evidence and local scoped exports are included. Installation, activation selection, save references and runtime observations remain distinct. All expensive operations run in background workers; histories and response sizes are bounded.

The RAM adapter is experimental: it requires Developer Mode and naturally advancing, uniquely confirmed ring ownership. Unsupported, static or ambiguous rings do not become current logs. No game updates, commands, runner replacement, IPC interception, RAM writes or cloud service are introduced. Developer reference source is unlicensed and is not redistributed; the diagnostic rules were independently implemented.

Validation uses owned synthetic native children only. Existing native/migration core modules are unchanged. GUI/titlebar interaction and attachment to an ordinary user game session remain pending manual review. See VALIDATION.md and DIAGNOSTICS.md for exact evidence and limits.
