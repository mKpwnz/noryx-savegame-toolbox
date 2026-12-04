# Tools build runners

The release workflow builds only NORYX Uptime Tools. noryx-ui is compiled and linked as its required dependency; no standalone UI library, Component Lab application, diagnostics build or updater-test launcher is built/delivered by these jobs.

| Output | Runner | Build entry |
| --- | --- | --- |
| Windows x64 EXE | [self-hosted, windows, mk-runner] | ./build.ps1 -PublicOnly |
| Linux x64 AppImage | [self-hosted, linux, mk-runner] | bash ./build.sh --public-only |
| macOS Apple Silicon app archive | [self-hosted, macOS, X64, mk-runner] | bash ./build-macos.sh arm64 |
| macOS Intel app archive | [self-hosted, macOS, X64, mk-runner] | bash ./build-macos.sh x64 |

## Triggers and downloads

Push the reviewed workflow/source to build-test for the first native platform build. Pushes to release build release candidates with the same checks. main is the development integration branch and does not trigger these builds. Workflow dispatch supports all platforms, Windows, Linux, both Mac architectures, or macos-arm64/macos-x64 individually, but only on build-test or release. The Mac matrix creates independent architecture jobs with fail-fast disabled, following a short native graphics-capability job. Both still use the existing X64 Mac runner; a single registered runner executes them sequentially. No pull-request trigger executes code on the private runner.

The jobs upload platform artifacts to the Actions run, retained for three days. Windows/Linux still use the standard Actions artifact archive containing only the EXE/AppImage. Mac uploads use pinned upload-artifact v7 with archive: false, serving the already prepared app ZIP directly with no outer archive. Each Mac ZIP contains the Tools .app with executable permissions and signature resources preserved. A .app is a directory bundle and is distributed inside this single ZIP. Nothing is attached to or published as a GitHub Release automatically. The repo must have Actions enabled; this configuration does not modify repository settings or runner registration.

## Runner prerequisites

The private Linux runner needs x64 Ubuntu 24.04 or an equivalent verified build environment, stable Rust with rustfmt/clippy, the native GPUI development dependencies and the explicit runtime-library list in packaging/linux/build-appimage.sh, and tools used by the existing AppImage packaging. The pinned Rust setup action bootstraps rustup if absent on every platform; native dependencies must be provided by the runner image. No silent sudo package installation is performed. It must use a dedicated Actions checkout: the workflow removes stale checkout content except target/ after verifying GITHUB_WORKSPACE, preserving the local Cargo cache between runs. This cleanup is never intended for a developer's personal checkout.

Every job installs/activates Rust 1.96.1 with rustfmt/clippy via RUSTUP_TOOLCHAIN, matching the locally tested Windows compiler. The private Windows x64 runner requires PowerShell 7 (pwsh), Git, rustup, Visual Studio C++ Build Tools and the Windows SDK installed by the runner owner. The workflow exposes the installed full Git for Windows bin/usr-bin tools to provide Bash and gzip, bootstraps/activates the pinned Rust compiler, and does not install MSVC or change the runner registration. Rust caches use cache-bin: false so cleanup preserves installed Rust tools on persistent runners. The private macOS runner is an Intel/x64 VM with macOS 14+ and full Xcode, including the macOS SDK, clang, Metal/metallib, iconutil, codesign, ditto, plutil, lipo and otool, plus jq and rustup. The workflow installs aarch64-apple-darwin for the pinned Rust compiler. The script accepts Intel or Apple Silicon macOS hosts and an explicit arm64 or x64 argument (default arm64). It creates separate ARM64 and Intel archives, each containing one app; no Universal binary is produced. Architecture jobs use separate target/cargo-macos-arm64 and target/cargo-macos-x64 Cargo caches to avoid mixing their artifacts and to retain newly compiled dependencies for each architecture. DEVELOPER_DIR selects /Applications/Xcode.app/Contents/Developer for the complete Mac job. The macOS script refuses non-macOS hosts instead of silently attempting the unsupported stock GPUI Zig cross-build.

## Time and storage

Only release and build-test pushes or explicit dispatches build. New runs cancel superseded runs only within the same branch and selected-platform group; individual platform dispatches can run independently. Windows and macOS jobs are capped at 35 minutes each and the private Linux job at 45 minutes. Trusted-branch dependency caches are saved even on failed builds to support efficient retries. Separate Cargo caches are reused for self-hosted Windows and macOS dual-architecture builds; the private Linux target cache stays on its runner. The first cold build still compiles GPUI and native dependencies. All three jobs use the explicitly registered private runner labels. Neither a cold duration nor a cached duration is certified until actual hosted runs are measured. No additional cache quota or billing budget is enabled by this workflow.

The repository was verified public on 4 December 2026. Standard GitHub-hosted runners in public repositories do not consume the private-repository included compute allowance. Self-hosted runners are also free of GitHub compute charges. Artifact/cache storage has separate allowances; the workflow retains only executable artifacts for three days and uses the repository's existing cache limit. A visibility change to private/internal changes the compute billing conditions.

Sources: [runner labels](https://blog.github.com/changelog/2026-02-26-macos-26-is-now-generally-available-for-github-hosted-runners/), [GitHub billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions), [runner selection](https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job).

## macOS validation boundary

The Apple Silicon packaging path passed on the Intel runner on 4 December 2026: 49 host tests, strict Clippy, optimized ARM64 compilation, architecture checks and ad-hoc signature verification. The separate Intel package also passed complete runner verification in run 47321579053: 49 host tests, strict target Clippy, optimized native compilation, binary and app-bundle --verify-assets, architecture checks and verified ad-hoc signing. The separate ARM64/Intel jobs each run target Clippy, host unit tests and optimized target compilation, then upload one app ZIP. A failure in either architecture does not cancel the other. The notices helper runs on the host while collecting target dependencies. The script checks the produced and bundled Mach-O with lipo, records linked libraries/load commands, packages vector-derived NORYX icons and a .app, and applies/verifies its ad-hoc signature. On an Intel host it does not execute the ARM64 app; it writes cross-verification.json with runtime_verified=false. Native --verify-assets checks run whenever the delivery target matches the host, including Intel binary and app-bundle checks on the X64 runner. Host test execution does not certify ARM64 execution. The minimum deployment target is provisionally macOS 14.0; older-system runtime compatibility is not claimed.

Ad-hoc signing is not an Apple Developer ID signature and does not bypass Gatekeeper. Apple notarization and an actual macOS UI/game/SDK test remain separate release requirements. The macOS automatic updater remains deliberately unavailable. A green build alone does not certify those runtime features.

## First real runner findings

The first Apple Silicon runner compiled the macOS application and ran all 42 applicable tests: 40 passed; two updater fixture tests failed because their temporary roots retained macOS symlink aliases. Their created fixture roots now canonicalize before strict path checks; production symlink checks remain intact. The first private Linux runner lacked rustup and stopped before compiling; the pinned Linux setup action now bootstraps it. These findings do not constitute a completed macOS release build.

## Intel macOS runner to Apple Silicon target

The configured labels select the host: `[self-hosted, macOS, X64, mk-runner]`. The Cargo delivery target is selected explicitly: `aarch64-apple-darwin` for arm64, or `x86_64-apple-darwin` for x64. SDKROOT and the target linker come from the selected full Xcode installation; the Metal toolchain must be present. The old native-ARM-only host gate has been removed. The separate outputs are `noryx-uptime-tools-macos-arm64.zip` and `noryx-uptime-tools-macos-x64.zip`, each containing only the Tools app.

The ARM64 path passed a complete build on the private Intel Mac runner (job 144982957656). The dual-architecture job passed in [run 47321579053](https://github.com/mKpwnz/noryx-uptime-tools/actions/runs/47321579053), including native Intel release and bundle asset checks. ARM64 and x64 are separate archives with macOS 14.0 minimum. ARM64 startup, rendering and game/SDK integration need an Apple Silicon test. No cross-build on an Intel VM can substitute for those runtime checks. Changing runner labels does not itself run or publish a build.

Primary references: [Rust Apple targets and SDKROOT](https://doc.rust-lang.org/rustc/platform-support/apple-darwin.html), [Apple cross-architecture builds](https://developer.apple.com/documentation/apple-silicon/building-a-universal-macos-binary).

## Graphics and SSH startup diagnostics

A Metal compiler installation allows shader compilation; GUI startup additionally requires a Metal graphics device visible to the app session. GPUI 0.2.2 exits directly when its Metal device list is empty. The read-only macOS graphics job queries MTLCopyAllDevices with CoreGraphics linked and reports the device count/names without opening a window. No devices is a warning about GUI execution, not a package-build failure. Unit tests and --verify-assets do not initialize the renderer and must not be presented as GUI validation. SSH execution does not certify an interactive desktop session. User-side terminal output or a native graphics report is required before attributing an observed exit to a missing GPU. Do not remove executable permissions or bypass Gatekeeper/quarantine to diagnose it.

Mac archive upload behavior: [pinned upload-artifact v7](https://github.com/actions/upload-artifact/blob/cf430e030ddbb5b0abf93d22962f4752f3646cd9/README.md). A raw .app directory upload would lose file permissions under standard artifact archiving; preserve the prepared app ZIP instead.
