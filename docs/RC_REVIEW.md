# v0.1.2 final local review

Open dev/noryx-uptime-tools.exe in NORYXUptimeTools. Build with ./build.ps1 -PublicOnly to refresh this fixed path with the exact public EXE. The candidate reports preview_tools=false and diagnostics=false in dev/windows-build.json. Diagnostics is absent from navigation and its collection timer is not started. Component Lab is not part of this candidate.

- Open a new CSIMD-format snapshot from Uptime 0.1.88 and review its mod list. Both CSIMD and older CSIMC remain supported.
- Review selected additions/removals, create a separate variant, and check its title and native game reload. Original snapshots remain untouched, with a verified backup and receipt.
- Check the Savegames live search and normal snapshot navigation.
- Check Sandbox configuration if used; map/EDD/start-line choices are unchanged.

The installed Windows runner hash still matches the previously validated Uptime 0.1.88 build. Existing isolated native evidence covers 20 sandbox combinations and addition/removal/native reload for both save formats. Latest Windows public-only checks and final binary receipts are under the ignored review/0.1.2-final-test-2026-12-04 folder. No user save or GUI is opened by the agent for this handoff.

Await the user's final test before signing/pushing further changes or publishing. Hybrid CI bootstrap/macOS test-fixture fixes remain local and paused; macOS downloads are not yet certified.
