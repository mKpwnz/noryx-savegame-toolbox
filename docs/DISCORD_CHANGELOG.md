# 🛠️ NORYX | Uptime Tools — v0.1.1

## ✨ New
- Single Windows EXE and Linux x86-64 AppImage with desktop libraries included.
- In-app update review with the new version and changes, confirmation, automatic replacement and restart.
- Dedicated map sidebar for sandbox setup, with automatic EDD connections/upgrades and Tab / Shift+Tab between inputs.

## 🎨 Improvements
- Compact savegame-to-snapshot navigation, clearer titles, day/status badges and balances.
- Larger Exo 2 text, consistent controls and System / Light / Dark appearance.
- Clearer mod versions and status, Workshop images, colored pending changes and wrapped descriptions.
- Smoother page fades, hover feedback and scrolling, with consistent sidebar/scrollbar spacing.
- Larger progress dialogs with the full checklist, planned changes and live activity. Fast snapshot reads no longer flash the dialog.
- Updated guide, screenshots, included license notices and internal improvements.

## 🔧 Fixes
- Fixed collapsed savegame/snapshot text and a crash while scrolling.
- Linux uses the system graphics stack with bundled library fallback, and an integrated folder chooser.
- Improved window controls, header dragging and double-click maximization while preserving taskbar space.
- Back to savegames clears the active selection and pending changes.
- Fixed unreliable hover feedback, clipping and spacing; EDD choices follow capacity. Linux normal windows have rounded corners.

## ⚠️ Compatibility
Tested with Uptime 0.1.87 on Windows. The Linux build targets Ubuntu 24.04 / glibc 2.39+ with Vulkan; Ubuntu VM startup is confirmed; native Linux game integration is unverified. Existing-save changes support compatible hardware, with in-use packs protected and original saves preserved. Custom worlds/variants stay modded. MMR EDD (16×400G) remains unavailable because of an in-game issue.
