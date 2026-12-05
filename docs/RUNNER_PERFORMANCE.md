# Stable-source runner performance measurement

This branch keeps the reviewed 0.1.3 application source and optimization profile. It is an intermediate build investigation, separate from the pending 0.1.4 workspace changes. Its existing workflow filename is manually dispatchable only on dev-mkpwnz/runner-build-performance, has read-only repository permissions and contains no release/tag job or executable upload.

Each existing Windows/Linux/macOS target runs the full public build twice. First means the first run with this profile configuration and available disk state, not a deliberately cold build. Warm is an unchanged repeat on the same runner. Both include formatting, strict Clippy, tests, release compilation, platform packaging and validation. Phase markers and bounded CPU/free-memory samples distinguish compiler work from preparation and packaging. Cargo HTML timings are retained with each successful measurement. The sampling reports whole-runner utilization, not per-process peak RSS or physical-host contention.

Self-hosted environments are persistent: retain target, Cargo registry/git caches, installed Rust toolchains and SDK/system libraries. Source cleanup is restricted to the verified dedicated checkout and excludes target. No remote Rust-cache action prunes or uploads these caches. The Rust action only ensures the pinned toolchain/components; this workflow does not remove or reinstall system packages. Dev/test debug information is disabled only for CI; release optimization remains unchanged.

Both Mac architectures remain distinct jobs on the one existing Intel VM, with Xcode selected explicitly and three Cargo workers as the baseline. Do not add a second runner or increase parallelism until CPU and memory measurements justify it. ARM execution remains unverified; host tests execute on Intel and bundles receive the existing static/signature checks.

Local validation before dispatch: profiler success/failure/fragmented-output tests, PowerShell and Bash parsers, actionlint, and diff checks. The dispatched jobs themselves perform the complete platform builds. Results are test evidence, never release candidates for publication.

A follow-up run changes only a comment in the app entry point to force normal application-crate recompilation. This prevents a fully cached release binary from being mistaken for the cost of a new source revision. It changes no runtime behavior or public version. Compare each run by its exact commit and retained phase report.
