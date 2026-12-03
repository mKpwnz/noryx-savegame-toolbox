# NORYX | Uptime Tools roadmap

## v0.1.1

- Native Linux x86-64 AppImage and Windows executable, built and checked locally.
- Separate offline updater-test launcher using an isolated temporary app.
- Cursor-free README and Discord screenshots from the actual application.
- Sandbox Maps sidebar, compact mod footer and Tab/Shift+Tab input traversal.

## Platform follow-up

Verify native Linux game/SDK integration on a Linux Uptime installation. macOS has prepared platform definitions but still needs native builds, packaging, update signing and runtime verification before a release.

## Possible extensions

Additional sandbox settings such as starting reputation, optional equipment or difficulty controls require native compatibility checks. Existing player worlds remain outside the sandbox creator's scope.

## After v0.1.1

Restructure the development repository as a conventional Rust monorepo with separate Uptime Tools, shared UI and Component Lab packages. Rename the canonical local project folder to NORYXUptimeTools and keep one clear generated dev directory. This is intentionally deferred until after release; application behavior and public delivery boundaries stay intact.
