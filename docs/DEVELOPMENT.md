# Development and command-line usage

NORYX | Uptime Tools uses Rust and GPUI 0.2.2. The current supported desktop build is Windows x64. Linux support requires validation of window integration, discovery, native runner compatibility, packaging and updates; see ROADMAP.md.

## Build

Install stable Rust, Visual Studio C++ Build Tools and the Windows SDK, then run `./build.ps1`. It runs formatting, strict Clippy, tests, optimized compilation and icon/version/license checks, then creates a standalone EXE delivery under `dist/`. No installation or publishing happens during the build.

The fixed development EXE is `target/release/noryx-uptime-tools.exe`. The old `noryx-savegame-toolbox.exe` path remains a byte-identical alias. Obsolete app builds are removed after successful builds; a locked running EXE is retained until it is closed. Cargo's current dependency caches remain in place.

Default features hide Diagnostics and Components. `preview-tools` is an explicit developer-only opt-in. Work on a feature branch and use synthetic save directories for tests.

## CLI

The GUI executable supports automation with redirected output:

```text
--discover
--verify-assets
--licenses
--check-update
--inspect SAVE
--sandbox-options GAME_DIRECTORY CACHE_DIRECTORY
--create-sandbox GAME_DIRECTORY CACHE_DIRECTORY SAVE_DIRECTORY REQUEST.json
--dry-run SAVE MODS_FOLDERS SDK_EXE PACK_ID...
--stage-auto SAVE MODS_FOLDERS SDK_EXE PACK_ID...
--stage SAVE MODS_FOLDERS SDK_EXE NEW_OUTPUT.save PACK_ID...
```

Use absolute paths. Separate mod roots with `;`. Use `--remove=PACK_ID` in place of a package ID for unused hardware removal. GUI-subsystem binaries need redirected output; direct interactive PowerShell output is unsuitable.

## Save handling

The named MessagePack `CSIMC` path was tested with protocol 83/save version 67. Mod changes preserve every byte outside the `mods` value. Unselected registrations and unknown fields are preserved, and historical gameplay-modded flags are never cleared. Original save/metadata files are never overwritten.

Variants receive `.save.source-backup`, `.save.migration.json`, preserved `.meta.json` with a distinct title and `.save.source-backup.meta.json`. Mod management does not edit `threads.json`. Sandbox creation adds a new run entry with an index backup, preserving existing entries and unknown fields.

SDK validation covers package versions, hashes, dependencies and content type. Art/locale multiplayer hashes and caret-compatible version updates follow Uptime's native rules. See the installed SDK's CONTENT_PACKS.md and MULTIPLAYER.md. Game assets, binaries and SDK tools are not redistributed.

The sandbox creator runs the installed `bin/x86_64-pc-windows-gnu/sim-runner.exe` as a private stdio child. Maps, EDD ports and line profiles come from native templates. New worlds are natively reloaded and verified before publishing. MMR EDD is explicitly refused because of the reported game issue.

## Updates and licenses

The updater checks stable releases from the fixed mKpwnz/noryx-uptime-tools repository. Releases must provide exactly one uploaded `noryx-uptime-tools.exe` with a GitHub SHA-256 asset digest. Bounded downloads enforce trusted HTTPS hosts, size, checksum and Windows x64 PE validation. Installation verifies the running target, creates recovery copies, replaces it and starts the new process after the original process identity exits. See VALIDATION.md for tested behavior and remaining limits.

build.ps1 embeds dependency license notices. Release compilation requires its generated notice bundle. Application sources are MIT except the adapted GPUI input component, which retains Apache-2.0 attribution. Original NORYX vector assets and assets/palette.json define the branding.
