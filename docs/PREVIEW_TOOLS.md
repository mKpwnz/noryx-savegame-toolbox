# Internal preview tools

Diagnostics and Components are intentionally hidden from the default public v0.1.0 interface. Default builds contain only Mod manager, Settings and New sandbox navigation. The diagnostics polling task is not started in the public configuration.

Developers can build the opt-in `preview-tools` Cargo feature to expose these two pages. It is not enabled by build.ps1 or the public release package. These pages remain unfinished preview features with the limits in DIAGNOSTICS.md. Their implementation and historical synthetic evidence are preserved; they are not advertised as public launch functionality.

The Components page exercises the same shared controls used by public pages. The Diagnostics page is described below for internal builds only.

## Live Save Diagnostics (internal preview)

Open **Diagnostics** → **Find game sessions**, then **Connect** beside the intended Uptime process. Toolbox sandbox/test runners are excluded. Enter the game's read-only API port (default 9875) before connecting. The app does not enable Developer Mode or change the game's settings. Enable Developer Mode in Uptime if you need script ModLogs.

- **Overview:** separate source states, REST freshness/publish sequence, current findings with evidence, engine log tail and reconnect/gap notices.
- **Mod logs:** structured mod ID, host/guest source, level, sequence, quantum and text. Search and level/source filters stay above the scrolling list. Repeated messages are retained by their record identity, including Info/Debug. **Follow latest** and **Pause display** affect the viewer only; reception and the game continue.
- **Game log:** follows the shared frontend/game log with file rotation/truncation handling. Buffered stdout can arrive later. This is separate from script ModLogs.
- **Mods:** installed metadata and manifest hash, activation-file selection, selected-save registration and historical runtime log observation are shown separately. A log observation does not prove a script is still running; content mods need no script logs.
- **Save diagnostics:** select a snapshot in Mod manager, then analyze its saved state here. The world is never opened in the game. Missing fields are unavailable, not zero or healthy.

**RAM support is experimental and limited to the exact Uptime 0.1.87 runner SHA-256 profile** documented in [DIAGNOSTICS.md](docs/DIAGNOSTICS.md). A ring must advance naturally before ownership is confirmed. A silent or static ring remains **Waiting for new logs**; unsupported builds leave REST/file sources available. No developer log page or extra IPC client is needed. This has been tested with owned synthetic native children, not attached to a player's ordinary game session.

The REST port and shared logfile are not automatically proven to belong to the selected PID or snapshot. The UI labels that uncertainty explicitly. A backwards REST simulation clock is a possible session change, not proof of a match to the selected save.

History is bounded to 10,000 rows and an 8 MiB text/overhead budget; the visible log page renders the latest 500 matching rows. Evictions and potential ring gaps are reported. Export explicitly saves the selected tab's retained source history or diagnostic report as a unique local JSON file under `%LOCALAPPDATA%/NORYX/SavegameToolbox/diagnostics-exports`. It contains no process dump and performs no upload. Exporting mod/game logs includes that source's retained rows, including rows hidden by filters. During display pause, export uses the frozen displayed snapshot.

Headless, redirected verification is also available: `--diagnose-save SAVE` and `--diagnose-api PORT`. The latter performs one bounded GET to `127.0.0.1` and reports the raw payload plus findings.
