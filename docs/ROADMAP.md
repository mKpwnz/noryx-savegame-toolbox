# NORYX | Uptime Tools roadmap

## v0.1.2 local review

- Compatibility with Uptime 0.1.88 named CSIMD saves; retain CSIMC support.
- Conventional Rust workspace with separate Tools, toolkit and Lab packages.
- One canonical Rust project folder, with internal test/build/review output.
- Live Savegames search and locally enabled read-only diagnosis boards.

## Follow-up

Verify a new RAM diagnostic profile separately before supporting the updated runner. Native Linux game integration and macOS packaging/runtime checks remain outstanding. Future applications become sibling workspace packages. CI remains disabled; builds and tests are local.
