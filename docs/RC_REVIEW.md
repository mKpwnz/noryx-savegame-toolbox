# v0.1.2 local review

Open dev/noryx-uptime-tools.exe from the canonical NORYXUptimeTools checkout. Linux development builds are under dev/linux; Component Lab remains separate under dev/component-lab. No signing, push or release publication before the user reviews this combined change.

- In Mod manager, the Savegames header is followed by a live search input, then the list. Search name, map or scenario with mixed case/multiple terms; clear to restore all entries.
- Selecting and leaving a savegame retains the existing no-mutation behavior. Filtering alone must not select or edit a snapshot.
- Local navigation includes Diagnostics before Settings. Settings remains the last normal menu entry.
- Public dist binaries report preview_tools=false. Local dev binaries report true.
- Diagnostics memory support remains exact-build gated to the known 0.1.87 profile. Do not treat 0.1.88 as supported RAM telemetry merely because its normal save/sandbox workflows pass.
- Shared Exo 2 controls and the independent Lab consume one toolkit implementation. There is no embedded Components demo or duplicate root asset tree.

Full local Windows/Linux builds and synthetic native checks are summarized in VALIDATION.md. No real player saves or installed mods are inputs to tests. New GUI operation/capture requires fresh, specific permission; the v0.1.1 screenshot consent does not extend to this change.
