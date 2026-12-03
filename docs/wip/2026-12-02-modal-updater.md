# Local v0.1.1 implementation status

Complete Windows and Linux release builds pass strict project Clippy and 49/40 tests. Includes isolated offline updater testing, GitHub release-note confirmation from the main menu or Update available badge, full test-mode branding, larger progress dialogs, MMR exclusion, map sidebar, explicit input focus traversal, compact mod footer, obsolete-build cleanup and player-oriented documentation. macOS platform definitions are prepared; no Mac build is advertised.

The actual isolated GUI updater replaced bytes and restarted successfully before the latest menu/modal change. Native Windows sandbox and synthetic save regressions passed. See VALIDATION.md for evidence scope. Latest confirmation interactions and corrected Tab/Shift+Tab require renewed UI review after physical Escape stopped Computer Use. One cursor-free sandbox screenshot is in README; three cursor-bearing gallery images still require replacements before final v0.1.1 delivery. Linux GUI/native game integration is untested.

The user approved pushing this branch and preparing a PR, not merging or publishing. Preserve published v0.1.0 and all player data. Linux and cursor-free media are requirements for v0.1.1, not deferred future-only items.

Latest follow-up: local testing has been removed from the normal Settings UI. A separate development-only launcher is built under target/update-test. Test/update badges now occupy a right-aligned column in the logo header, with compact branding at narrow sidebar widths. Practical UI review remains pending.
