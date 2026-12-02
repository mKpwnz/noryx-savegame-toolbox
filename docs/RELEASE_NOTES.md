# NORYX Savegame Toolbox 0.2.1

- Reunites run groups and save snapshots in one library, with individual rounded save pills and collapsible thread headings.
- Restores colored mod cards and clear Add / In save / Unavailable / Protected / Undo states. Pending additions are green; removals are red.
- Adds animated activity dialogs while discovering saves, reading snapshots, reviewing changes and writing variants. Dialogs block duplicate input, use an indeterminate spinner and close automatically on success or failure. Work remains on background tasks.
- Retains the dedicated Settings page, native Windows caption, embedded NORYX icons and all existing migration protections.

For local testing, always start `target/release/noryx-savegame-toolbox.exe`; no ZIP extraction is needed.

Validation: full optimized build, strict Clippy and the existing 13 Rust tests, plus EXE resource/version checks. The migration core is unchanged from the natively tested 0.2.0 build. The latest visual and interaction checks remain pending manual review; no GUI was opened automatically. The sandbox creator remains deferred.
