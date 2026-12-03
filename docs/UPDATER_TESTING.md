# Try the updater without publishing a release

The normal app has no local-test controls. Development builds provide a separate launcher under `target/update-test`; it is not included in public release downloads.

1. Run `target/update-test/noryx-uptime-tools-update-test.exe` on Windows, or `target/update-test/noryx-uptime-tools-update-test` on Linux. Keep it in that folder beside the built app directory.
2. A separate window opens with an empty save library and a **LOCAL TEST** badge on the right of the logo header. The full NORYX / Uptime Tools name and current version remain visible.
3. Choose **Review test update** in the main menu, or click the **Update available** badge on the right of that header.
4. Review the current version, target version and listed changes. This test deliberately keeps the public version unchanged.
5. Click **Update and restart**. **Not now** cancels without replacing anything.
6. Wait for validation and restart. The test window closes and opens again; the update action disappears after success.

The launcher uses the current normal app build to create a private temporary copy and profile. It replaces only that copy. Your normal executable and save library stay unchanged. No GitHub release or version bump is needed. Close the test window when finished; run the launcher again for a new isolated test.

The local package exercises validation, backup, replacement and restart without downloading a public release. The public updater continues to check GitHub for newer stable versions and shows the release changes before asking for confirmation.

Build both launchers through `build.ps1` or `build.sh`. If the launcher cannot find or start the current app, it writes an adjacent `.error.txt` file. The command-line alternative remains `noryx-uptime-tools --update-test` for development use.
