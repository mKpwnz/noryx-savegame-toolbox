# Rust workspace

```text
NORYXUptimeTools/
    apps/
        noryx-uptime-tools/       # game integration, saves, domain presentation
        noryx-component-lab/      # standalone demo consuming the toolkit
    crates/
        noryx-ui/                 # the only reusable component and asset implementation
    build-support/                # common build/resource/export helpers
    packaging/                    # platform delivery definitions
    tools/                        # independent developer helpers
    docs/                         # guides and sanitized validation summaries
    dev/                          # current local executables, generated and ignored
    dist/                         # public Tools-only payloads, generated and ignored
    target/                       # build cache and intermediate outputs, local directory
    review/                       # isolated fixtures and private receipts, ignored
    Cargo.toml                    # virtual workspace and shared package metadata
    Cargo.lock
    build.ps1
    build.sh
```

Applications depend on noryx-ui; the toolkit never imports game discovery, saved-world state, native SDK or migration code. The Lab never depends on the Tools app. Tools presentation adapts save/game state to shared controls; it cannot be replaced by a generic component toolkit. New applications become sibling workspace packages.

All workspace packages inherit version 0.1.2. Release downloads contain only Uptime Tools. Local development enables Diagnostics in the Tools client; the independent Lab remains under dev/component-lab. Source/build/test work belongs inside this single Rust project directory. Uptime Mods is a separate, multi-folder project and its layout is unaffected.
