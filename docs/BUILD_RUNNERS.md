# Tools build runners

The release workflow builds only NORYX Uptime Tools. noryx-ui is compiled and linked as its required dependency; no standalone UI library, Component Lab application, diagnostics build or updater-test launcher is built/delivered by these jobs.

| Output | Runner | Build entry |
| --- | --- | --- |
| Windows x64 EXE | GitHub-hosted windows-latest | ./build.ps1 -PublicOnly |
| Linux x64 AppImage | [self-hosted, linux, mk-runner] | bash ./build.sh --public-only |
| macOS Apple Silicon app archive | GitHub-hosted macos-latest | bash ./build-macos.sh |

## Triggers and downloads

Push the reviewed workflow/source to build-test for the first native platform build. Pushes to release build release candidates with the same checks. main is the development integration branch and does not trigger these builds. Workflow dispatch supports all platforms or a selected platform, but only on build-test or release. No pull-request trigger executes code on the private runner.

The jobs upload platform artifacts to the Actions run, retained for three days. GitHub wraps Actions artifact downloads in an archive; the Windows payload is still only the EXE, Linux only the AppImage, and each macOS payload is one ZIP containing the Tools .app. Nothing is attached to or published as a GitHub Release automatically. The repo must have Actions enabled; this configuration does not modify repository settings or runner registration.

## Runner prerequisites

The private Linux runner needs x64 Ubuntu 24.04 or an equivalent verified build environment, stable Rust with rustfmt/clippy, the desktop/native libraries listed in DEVELOPMENT.md, and tools used by the existing AppImage packaging. No silent sudo package installation is performed. It must use a dedicated Actions checkout: the workflow removes stale checkout content except target/ after verifying GITHUB_WORKSPACE, preserving the local Cargo cache between runs. This cleanup is never intended for a developer's personal checkout.

Every job installs/activates Rust 1.96.1 with rustfmt/clippy via RUSTUP_TOOLCHAIN, matching the locally tested Windows compiler. Hosted Windows uses the installed MSVC/Windows SDK. Hosted macOS builds Apple Silicon only and uses the native architecture and full Xcode including metal/metallib, plus Rust, jq and Apple's packaging tools. The macOS script refuses non-macOS hosts instead of silently attempting the unsupported stock GPUI Zig cross-build.

## Time and storage

Only release and build-test pushes or explicit dispatches build. New commits cancel superseded jobs on the same branch. Hosted jobs are capped at 35 minutes each and the private Linux job at 45 minutes. Separate Cargo caches are reused for Windows and macOS ARM; the private Linux target cache stays on its runner. The first cold hosted build still compiles GPUI and native dependencies. The latest aliases follow GitHub's supported images. Neither a cold duration nor a cached duration is certified until actual hosted runs are measured. No additional cache quota or billing budget is enabled by this workflow.

The repository was verified public on 4 December 2026. Standard GitHub-hosted runners in public repositories do not consume the private-repository included compute allowance. Self-hosted runners are also free of GitHub compute charges. Artifact/cache storage has separate allowances; the workflow retains only executable artifacts for three days and uses the repository's existing cache limit. A visibility change to private/internal changes the compute billing conditions.

Sources: [runner labels](https://blog.github.com/changelog/2026-02-26-macos-26-is-now-generally-available-for-github-hosted-runners/), [GitHub billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions), [runner selection](https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job).

## macOS validation boundary

The native build/packaging path is prepared, not yet certified by a successful macOS runner. The Apple Silicon job runs strict Clippy and Tools tests, generates complete embedded notices, builds an optimized public executable, validates its metadata, packages vector-derived NORYX icons and a .app, applies/verifies an ad-hoc signature, then checks the bundled executable's CLI. The minimum deployment target is provisionally macOS 14.0; older-system runtime compatibility is not claimed.

Ad-hoc signing is not an Apple Developer ID signature and does not bypass Gatekeeper. Apple notarization and an actual macOS UI/game/SDK test remain separate release requirements. The macOS automatic updater remains deliberately unavailable. A green build alone does not certify those runtime features.
