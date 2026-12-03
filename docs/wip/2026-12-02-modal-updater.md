# v0.1.1 release preparation

Full Windows/Linux builds passed49/40 tests and strict project Clippy. Current isolated Windows GUI review/save, Maps/EDD, Tab/Shift+Tab and separate-launcher confirmation/cancel/install/restart passed. All four cursor-free release screenshots are complete and embedded/listed in README/SCREENSHOTS.md. No player data changed. New development commits are GPG signed and GitHub verified.

The previous Windows CI Clippy issue is corrected. Wait for the exact final PR-head Windows/Linux jobs before merge. Linux GUI/native Linux game integration remains explicitly untested; macOS is prepared only. Prepare v0.1.1 as a draft release with only the Windows EXE and Linux executable; release publication remains a separate final action.
