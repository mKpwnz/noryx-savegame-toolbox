# Development and command-line usage

NORYX | Uptime Tools uses Rust and GPUI 0.2.2. Windows x64 and Linux x86-64 binaries are built. See PLATFORMS.md for exact game-integration validation scope; macOS is prepared but not released.

## Build

Install stable Rust, Visual Studio C++ Build Tools and the Windows SDK, then run `./build.ps1`. It runs formatting, strict Clippy, tests, optimized compilation and icon/version/license checks, then creates a standalone EXE delivery under `dist/`. No installation or publishing happens during the build.

The fixed development entry is `dev/noryx-uptime-tools.exe` in the primary Git checkout, including when built from a linked worktree. Linux is `dev/linux/noryx-uptime-tools-linux-x64.AppImage`; Component Lab is separated under `dev/component-lab/`. Full builds refresh these files and per-platform version/hash manifests automatically. `dev/` is generated and excluded from Git. Cargo intermediates remain in `target/`. The old `noryx-savegame-toolbox.exe` path remains a byte-identical alias. Obsolete app builds are removed after successful builds; a locked running EXE is retained until it is closed. Cargo's current dependency caches remain in place.

Default features hide Diagnostics and Components. `preview-tools` is an explicit developer-only opt-in. Work on a feature branch and use synthetic save directories for tests.

## Linux build

Run `bash ./build.sh` on Ubuntu 24.04 after installing the build dependencies below. The script runs formatting, strict Clippy, tests, optimized compilation and embedded notices verification. The fixed Linux development download is `dev/linux/noryx-uptime-tools-linux-x64.AppImage` in the primary Git checkout. Upload only the checked Tools AppImage to the release draft. Cargo compilation uses an XDG-cache target directory to avoid slow mounted-drive builds.

GPUI 0.2.2 uses xattr 0.2.3, which requires a libc constant removed in newer releases. The Linux libc dependency is pinned to 0.2.186. Rust 1.100.1 additionally reports an upstream proc-macro-error2 2.0.1 future-compatibility warning; strict project Clippy still passes. Track upstream before changing the compiler/dependency pins.

## CLI

The GUI executable supports automation with redirected output:

```text
--discover
--verify-assets
--licenses
--check-update
--update-test [LOCAL_EXECUTABLE]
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

The local updater test is restricted to a UUID-owned temporary profile and its own executable directory. No normal-target local-source override is accepted. Test receipts record the installer PID, new GUI process PID and hashes. The screenshot export shortcut Ctrl+Shift+F12 is active only when NORYX_CAPTURE_DIR is explicitly set; it captures only this process's app client surface without the OS cursor.


The normal Settings UI contains no local updater-test entry. Full builds additionally compile `tools/update-test.rs` into `target/update-test/noryx-uptime-tools-update-test[.exe]`. This development-only launcher starts the current normal binary with `--update-test` and never enters release downloads. Both test-mode status badges align to the right of the logo header; the product lockup/version remain left. See UPDATER_TESTING.md.


## Commit signatures

New development commits must be signed. This checkout uses the existing GitHub-registered GPG key and verified committer email; unlock the key locally if GPG requests it. Keep commit.gpgsign enabled and never bypass signing. Check the pushed commit verification status on GitHub. Historical commits are preserved without rewriting public history.

## Public delivery boundary

The workspace builds and tests the UI library and Component Lab for development. Public dist folders and GitHub release assets contain only noryx-uptime-tools.exe or noryx-uptime-tools-linux-x64.AppImage. Both local build scripts reject extra files/directories in the platform delivery folder. The application includes the shared UI internally, without a separate library or Lab download.

Linux packaging is defined by packaging/linux/build-appimage.sh and tools.lock. The private namespace cleanroom test never opens a window. Linux update replacement targets the outer AppImage; the raw ELF remains developer-only under target/linux/release.

The Linux AppRun library policy is host-first with bundled fallback. src/platform/launcher.rs restores LD_LIBRARY_PATH and removes bootstrap markers first in main, before application threads, preserving the caller environment for native SDK subprocesses. --verify-assets reports whether restoration succeeded. tools/linux-renderer-probe initializes the same Blade context as GPUI without a display connection/window; it is a separate development helper, never a public payload. The Linux folder chooser is an asynchronous, bounded directory browser with guarded stale completions and shared UI controls.

## Isolated release screenshots

On Windows, `--release-screenshots ABSOLUTE_DEMO_ASSETS EMPTY_OUTPUT_DIRECTORY` renders the actual client with synthetic save data and supplied demo-only cached Workshop images/options. It disables discovery/update timers and never invokes the native SDK. Capture uses only this process's own window, without activation or input injection. Set APPDATA/LOCALAPPDATA only on the child process to an isolated profile. Capture reports identify the version and generated files; the progress shot captures a real synthetic snapshot read. This development CLI is never a separate public payload.

## Local-only validation and releases

GitHub Actions is disabled for this repository at the user's request. There are no CI workflows, automatic remote builds or CI artifact downloads. Every delivery must pass the complete local platform build: formatting, strict Clippy, workspace tests, optimized compilation and platform asset/notices checks. Preserve the checked artifact hashes and attach those exact files to the unpublished GitHub release draft. Verify GitHub's uploaded asset digests before marking the draft ready. Publishing remains a separate explicit user action.

Windows: `./build.ps1`. Linux: `bash ./build.sh`. These scripts refresh the fixed `dev` paths and prepare the Tools-only `dist` folders. Component Lab stays in development output. Sign and push only after local testing/review, then integrate the tested feature branch into main; do not wait for remote CI.

Ubuntu 24.04 build dependencies (for development, not AppImage users):

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config clang cmake libfontconfig1-dev libfreetype-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev libxcb-xinput-dev libxcb-cursor-dev libxcb-xkb-dev libasound2-dev libssl-dev libvulkan-dev
```
