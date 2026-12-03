# Try the updater without publishing a release

1. Open **Settings → About** in Uptime Tools.
2. Click **Start local test**. A separate window opens with a **LOCAL TEST** badge and an empty save library. The full NORYX / Uptime Tools name and current version remain visible.
3. Choose **Review test update** in the main menu, or click the **Update available** badge by the logo.
4. Review the current version, target version and listed changes. This test deliberately keeps the public version unchanged.
5. Click **Update and restart**. **Not now** cancels without replacing anything.
6. Wait for validation and restart. The test window closes and opens again; the update action disappears after success.

You can close the test window afterward and continue using your normal app. The test replaces only its temporary copy. Your normal executable and save library stay unchanged. No GitHub release or version bump is needed.

The local package exercises validation, backup, replacement and restart without downloading a public release. The public updater continues to check GitHub for newer stable versions and shows the release's changes before asking for confirmation.

To repeat the test, choose **Start local test** again from your normal window. Each run gets a new temporary profile.
