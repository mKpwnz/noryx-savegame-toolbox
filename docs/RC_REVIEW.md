# Uptime Tools 0.1.1 — release review

This candidate is prepared for hands-on review. It does not publish a release or change the public version. Uptime Tools retains version 0.1.1; Component Lab remains an independent 0.1.0 workbench.

## Where to run it

The current candidate is pinned under `target/rc/0.1.1-final`; fixed development paths are `dev/noryx-uptime-tools.exe` and `dev/linux/noryx-uptime-tools-linux-x64.AppImage` in the primary Git checkout. Older RC snapshots remain historical. Close an already running instance before opening the candidate. The candidate manifest records hashes so these files can be compared with the checked build.

## Uptime Tools

- Settings > General has Appearance and Workshop previews, with no typeface selector.
- Exo 2 is fixed. An old System UI font preference is ignored without resetting appearance or preview preferences.
- Workshop previews has a subtle 1 px outline matching text inputs. Check both thumb positions, hover and Light/Dark appearance.
- Savegames/Snapshots retain the compact 320 px sidebar, readable titles and day/status layout.

## Component Lab

- Each of 21 components has its own page, description and supported states. The sidebar is flat and uses compact rows without subtitles.
- Buttons, actions, inputs, selects, switches, badges, navigation, sidebar variants, savegames, snapshots, mod cards, tiles, islands, settings rows, scrollbars, spinner, branding and window controls are separate routes.
- Hover state samples use the actual shared renderer. Live input, button, select, switch, selection and scrollbar examples remain interactive.
- Top navigation has neutral surfaces/text; only the active icon uses the Lime accent. It is the same navigation factory as Uptime Tools.
- Typeface comparison in Lab settings affects this workbench only; it cannot change Uptime Tools.

## Validation and limits

Workspace checks cover both consumers and the library, including the actual text-wrap regression, switch border geometry, input editing/selection, neutral navigation, component route uniqueness/rendering and obsolete font preferences. Native Windows audits use explicitly authorized synthetic app instances without global input or desktop locking. They do not load or edit user worlds. Linux builds and in-memory UI tests are checked separately; no native Linux desktop or macOS build certification is claimed.

The user approved Windows behavior and confirmed Linux VM startup. Native Linux game integration remains unverified. Keep the GitHub v0.1.1 release as an unpublished draft until the user presses Publish.
