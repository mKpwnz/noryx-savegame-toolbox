# Release workflow

1. Developers merge reviewed feature work into `main`.
2. Open a PR from `main` to `release`, select the release PR template and write the release description in its body. The version comes from Cargo.toml, never from the PR title.
3. Merging this PR triggers all four Tools platform packages on the configured self-hosted runners.
4. Only when Windows, Linux, macOS ARM64 and macOS x64 succeed does the final job create the GitHub release draft and attach the four files from that exact workflow run.
5. Review the ready draft and publish manually. The workflow never publishes automatically.

There are no release builds on `main`. `build-test` retains build-only validation; it never creates a release draft. Partial manual platform dispatches also never create drafts. A full dispatch on `release` can retry preparation for its existing merged main→release PR.

## Release description

The merged PR body is the source. It is read as data through the GitHub API, never inserted into executable shell/script text. Formatting and literal text are retained. The renderer replaces only supported placeholders and legacy Mac ZIP filenames with their DMG equivalents. The shared experimental Mac notice is retained/appended.

| Placeholder | Result |
| --- | --- |
| `{{version}}` / `{{tag}}` | Cargo version / version tag |
| `{{windows_file}}` / `{{windows_url}}` | Windows filename / final download link |
| `{{linux_file}}` / `{{linux_url}}` | AppImage filename / final download link |
| `{{macos_arm64_file}}` / `{{macos_arm64_url}}` | Apple Silicon DMG filename / link |
| `{{macos_x64_file}}` / `{{macos_x64_url}}` | Intel DMG filename / link |

Use `.github/PULL_REQUEST_TEMPLATE/release.md`. An empty PR description, unknown placeholder or ambiguous/non-main source stops preparation. The actual merged PR is resolved by its merge commit; later work on main does not change the candidate's source or notes association.

## Platform packages

| Output | Runner | Entry |
| --- | --- | --- |
| Windows x64 EXE | `[self-hosted, windows, mk-runner]` | `./build.ps1 -PublicOnly` |
| Linux x64 AppImage | `[self-hosted, linux, mk-runner]` | `bash ./build.sh --public-only` |
| macOS ARM64 DMG — **EXPERIMENTAL** | `[self-hosted, macOS, X64, mk-runner]` | `bash ./build-macos.sh arm64` |
| macOS Intel DMG — **EXPERIMENTAL** | `[self-hosted, macOS, X64, mk-runner]` | `bash ./build-macos.sh x64` |

The Mac jobs remain separate. Both set DEVELOPER_DIR to `/Applications/Xcode.app/Contents/Developer`, use independent target caches and require full Xcode/Metal tools. Host tests run on Intel; ARM64 execution is not claimed. DMGs contain `NORYXUptimeTools.app` and an Applications shortcut. Packaging verifies the image checksum, mounts it read-only without Finder, and rechecks executable permissions, Mach-O architecture, version and ad-hoc signature. GUI/game integration and notarization remain unverified. macOS 14 and a Metal GPU are required.

All artifact downloads are direct single files, with no ZIP wrapper. The draft job downloads only its current run, requires the exact four file names/formats and compares uploaded SHA-256 digests. No Component Lab or separate UI library is delivered. Failed or skipped platform jobs cannot create a draft. An interrupted asset upload leaves a visibly incomplete draft rather than publishing anything. A same-source rerun verifies existing files and preserves human edits to an already completed draft.

## Versions and retries

Bump the workspace patch version for the next release before merging main→release. Existing published releases/tags are never changed. Another commit under an existing version tag or an unrelated/manual draft causes an explicit error. Retire obsolete unpublished candidates explicitly, or choose the next version; the workflow never silently moves tags or adopts old files.

Only the final draft job receives contents-write permission. Builds retain read-only contents access. PR text and artifact names are not evaluated as commands. Third-party actions are pinned. Drafts remain drafts until the user publishes them.

Rust 1.96.1, rustfmt and strict Clippy are used. Windows needs PowerShell 7, full Git for Windows and the MSVC/Windows SDK toolchain. Linux needs Ubuntu 24.04 or an equivalent verified environment and the library list in packaging/linux/build-appimage.sh. No job silently installs system packages. All runners are self-hosted; no paid larger hosted runner is selected.

Local validation: `node --test build-support/release/release.test.cjs`, actionlint and Bash syntax checks. Ordinary UI development continues to use the Windows build only; full cross-platform builds belong to the release transition.
