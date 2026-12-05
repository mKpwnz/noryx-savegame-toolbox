# Tools build runners

Windows x64 and Linux x64 remain the primary targets. v0.1.3 additionally prepares **EXPERIMENTAL macOS Apple Silicon (ARM64) and Intel (x64)** packages at the user's request. Compilation, architecture and signature checks do not validate native GUI/game integration.

The release workflow builds only Uptime Tools and its linked dependencies. No Component Lab executable or separate UI library is delivered.

| Output | Runner | Build entry |
| --- | --- | --- |
| Windows x64 EXE | `[self-hosted, windows, mk-runner]` | `./build.ps1 -PublicOnly` |
| Linux x64 AppImage | `[self-hosted, linux, mk-runner]` | `bash ./build.sh --public-only` |
| macOS ARM64 ZIP — **EXPERIMENTAL** | `[self-hosted, macOS, X64, mk-runner]` | `bash ./build-macos.sh arm64` |
| macOS Intel ZIP — **EXPERIMENTAL** | `[self-hosted, macOS, X64, mk-runner]` | `bash ./build-macos.sh x64` |

## Triggers and downloads

Only pushes to `release` / `build-test` and explicit dispatches on those branches build candidates. Choices are `all`, `windows`, `linux`, `macos`, `macos-arm64` and `macos-x64`. The Mac matrix exposes separate jobs with fail-fast disabled and per-architecture caches. There is no pull-request trigger on private runners. `main` remains the development integration branch.

Artifacts are retained for three days and contain only Tools. Mac downloads are a single ZIP containing the app bundle, without a second nested download archive. No job publishes or attaches a GitHub Release automatically. Release publication remains an explicit user action.

## Prerequisites and validation

All jobs activate Rust 1.96.1 with rustfmt/clippy. Windows requires PowerShell 7, full Git for Windows, rustup, Visual Studio C++ Build Tools and Windows SDK. The workflow adds installed Git Bash/compression tools to PATH and preserves installed Rust tools when saving the Cargo cache.

Linux requires Ubuntu 24.04 x64 or an equivalent verified build environment, native GPUI development dependencies and the runtime-library list in `packaging/linux/build-appimage.sh`. See `DEVELOPMENT.md`. Its dedicated checkout cleanup verifies `GITHUB_WORKSPACE` and preserves `target/`. No silent sudo installation occurs.

Mac jobs set `DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer`. They require full Xcode with Metal tools, macOS SDK, matching Rust targets and packaging utilities. Both run on the existing Intel host. Tests execute on the host architecture; the ARM64 executable is not reported as runtime-tested there. Each package checks Mach-O architecture and ad-hoc signature. Read-only Metal enumeration does not open a window or certify an interactive GPU session. macOS 14 is the minimum; notarization and native GUI/game validation remain unavailable.

Windows/Mac jobs are capped at 35 minutes and Linux at 45 minutes. Warm caches are reused. All configured jobs use self-hosted runners, not paid larger hosted runners. Local Windows builds are sufficient during ordinary UI development; cross-platform builds are a release step, not required for every edit.
