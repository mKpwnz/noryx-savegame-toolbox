# Linux graphics context probe

Development-only Rust helper using the exact Blade version and context options used by GPUI 0.2.2. It initializes a Vulkan context with presentation capability but never connects to a desktop, creates a surface/window, or accesses game/save data. It shares the actual application launcher-environment restoration module.

```sh
cargo clippy --manifest-path tools/linux-renderer-probe/Cargo.toml --locked -- -D warnings
cargo build --manifest-path tools/linux-renderer-probe/Cargo.toml --release --locked
```

Run the resulting probe to collect adapter acceptance/rejection diagnostics. It is not a GUI screenshot/presentation test and cannot certify a user's VM graphics configuration. This helper is excluded from public release payloads.
