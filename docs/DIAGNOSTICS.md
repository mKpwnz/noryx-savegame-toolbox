# Read-only diagnostics implementation

**Internal preview:** enabled in the local development client; hidden in public downloads. The `diagnostics` feature controls visibility. See PREVIEW_TOOLS.md.

## Sources and identity

The Windows process inventory selects only the installed native runner with an Uptime.exe ancestor under the detected game installation. Creator/test/probe ancestors are excluded. Each connection is bound to PID, creation FILETIME, canonical executable path and executable SHA-256. A new selection creates a new cancellable service; UI results have a connection generation. No arbitrary PID command is shipped. Access is PROCESS_QUERY_INFORMATION | PROCESS_VM_READ (0x410), never VM_WRITE, VM_OPERATION, debug, injection, suspension or thread access.

The supported RAM profile is Uptime 0.1.87 x64: `sha256:67e8ca339b6707b4228fa36eb89234e1ca6348d02524343246410509c3b213f1`. This inferred Rust allocation layout is not a stable SDK ABI. Unsupported hashes are refused by the service. The adapter does not replace the runner or introduce an IPC intermediary.

## Active rings and consistency

A per-mod VecDeque header is [capacity, buffer pointer, head, length], 32 bytes. This profile requires capacity 256; records are 112 bytes with four capacity/pointer/byte-length strings, sequence and quantum. The SDK keeps at most 512 bytes per message. Sources/levels/IDs/pointers/lengths are validated. Reads compare owner metadata, the entire ring buffer and decoded string bytes across two passes, with at most three retries. Racing records are discarded.

Discovery scans committed readable private memory in 1 MiB chunks with a 32-byte overlap, capped at 512 MiB, 32,768 regions, 128 candidate rings and eight seconds. Incomplete coverage is reported and its candidates are not accepted. No raw memory is exported. Discovery is not repeated on every poll.

A structurally valid owner is initially unconfirmed. Both owner metadata and tail sequence must advance, with the same buffer and monotonic sequence. Exactly one confirmed owner per mod is required. A static copy or ambiguous owner is never selected by maximum sequence. Targeted polls run about every 750 ms after discovery. Lost/reset owners trigger bounded rediscovery with a 30-second cooldown; cursors and epochs reset. Explicit reconnect is available by connecting again, including after scripts are added during a session. The app sends no command to generate logs.

Record identity includes session/epoch, mod ID and sequence. Current 0.1.87 tests observe a shared global sequence but separate 256-row rings per mod; numerical gaps within one mod are not treated as exact loss counts. If the prior cursor is outside a retained ring, the app reports a potential gap. The source ring and bounded local history cannot guarantee recovery of every line produced between polls. Whole-process consistency cannot be made atomic without cooperation from the game; this reader deliberately fails closed on detected races.

## Other adapters

REST uses a no-proxy/no-redirect client, GET only, fixed loopback host, user-selected port, three-second timeout and 8 MiB response limit. It polls approximately once per second and retains meta.age_ms, publish_seq and simulation time. A stale snapshot stays labelled stale. API failure leaves the last payload historical. No claim is made that the entered port belongs to the selected PID; this and the selected save are explicitly separate identities.

The file adapter uses read-only FileShare.ReadWrite | FileShare.Delete, file identity, offset, partial-line buffering and truncation/rotation detection. Initial tail is limited to 256 KiB; each read is at most 64 KiB. Messages are not filtered for English failure words. Stdout buffering can delay output. The file is shared frontend/game evidence, not proof of process identity or a replacement for script ModLog.

Offline analysis reuses the bounded CSIMC reader and generic named saved state. It records file hash, timestamp, identity and used evidence, without native load or mutation. Missing fields remain null/unavailable. Findings cover saved finance, debt/bailout status, loss, infrastructure, down/maintenance hosts, thermal time, attacks and churn. Live analysis covers grouped incident causes, placement/control-plane failures, unresolved requests, IP allocation, real nonzero capacity, cooling/power/network pressure, financial runway, satisfaction/churn, events and service gates. Rules are heuristics rather than a complete health certificate.

All discovery, source I/O, report parsing and periodic snapshot copying run off the GPUI thread. Histories have count and byte limits. Display pause keeps reception running; visible logs show the latest 500 matching records. Local user-triggered JSON exports are create-new only and contain selected diagnostics, not raw process dumps. There is no cloud, upload, entitlement-key lookup or game command feature.

## Functional reference and rights

The developer-provided `uptime-modtool` commands `live` and `report` were inspected as a functional reference. Its workspace declares `license = "UNLICENSED"` and supplies no redistribution license. None of its source is copied into this MIT application or bundled in releases. The new rules and adapters are independently implemented against observed public payloads, current SDK documentation and synthetic evidence. The supplied reference remains separate and untracked; its licensing/ownership is not changed. `check` and `serve` are outside scope.

## Verified scope and remaining manual checks

Owned native children, two synthetic Lua mods, no Developer-log UI: exact structured-field comparison for static discovery, concurrent production/wrap and native save/reload; Developer Mode off and empty rings yield no accepted rows. Separate modeled-reader tests reject stale owner copies and sequence resets. Evidence and timing numbers in VALIDATION.md describe only those fixtures. The game installation, activation files, player worlds and Steam are not modified.

A normal Uptime UI session, actual Windows titlebar dragging/buttons, dropdown placement, filter/follow/scroll interaction, file permissions under another account and long-running performance remain manual checks. No GUI is opened automatically. The RAM feed is experimental, exact-build gated and waits for natural activity; REST and file are independently labelled sources.
