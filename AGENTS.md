# Project instructions

- This is NORYX Savegame Toolbox, an independent Rust/GPUI application, not an Uptime mod package. The custom sandbox creator is deferred to step 2.
- Work on a feature branch; use 4 spaces and run the complete `build.ps1` after code changes.
- Keep the UI in English, with a dark theme, a single save library with collapsible thread groups and individual rounded save pills, and installed/in-save mod columns.
- Preserve original NORYX vector geometry and use the user-selected palette in `assets/palette.json`, with primary `#0792f1`. Keep the layout compact. Use the OS-owned native Windows caption for drag, resize, minimize and maximize/restore, with an embedded NORYX icon. Settings is a separate page, never a modal. Use colored mod cards and animated blocking activity dialogs for discovery, reading, review and saving; clear the dialog on success and failure. The fixed local test executable is target/release/noryx-savegame-toolbox.exe.
- Add validated additive hardware packs, including hardware bundles with optional scenarios. Explicitly selected unused hardware packs may be removed after live-reference and dependency checks. Never remove equipment, strip script/customer/event content or edit money, progress, scenarios or customers.
- Preserve every byte outside the save's `mods` value. Preserve registry entries not explicitly removed and all unknown registry fields. Never clear the gameplay-modded marker.
- Never overwrite an existing save. The GUI automatically writes a uniquely named variant beside the original, a verified backup and a receipt. Preserve thread metadata and give the variant its own visible title. Do not require save-file or output-path dialogs.
- Validate selected and required installed packages through the installed Uptime SDK, including versions, actual content hashes and dependencies.
- Reject unsupported formats, non-hardware changes, hardware overrides, missing dependencies, in-use removals and conflicting package copies.
- Use synthetic worlds for tests. Never migrate, activate mods in, or load a real user's world for development tests without explicit authorization.
- Do not commit saves, private paths, game assets, SDK executables or proprietary binaries. Keep public validation summaries sanitized.
- UI automation requires the user's specific consent naming this application and the test scope.
