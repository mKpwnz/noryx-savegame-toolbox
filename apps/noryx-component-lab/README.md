# NORYX Component Lab

Independent demo application for `noryx-ui`, using the Lime accent #A1FB1A. It depends on the shared UI library, not Uptime Tools. It never discovers or opens game installations, mods or savegames.

Use the sidebar to explore colors, typography, buttons, inputs, selects, switches, real entry/mod cards and layout primitives. Settings switches between System/Light/Dark and Exo 2/System UI. Widgets are interactive local examples; changes are not written to Uptime Tools preferences.

Run the current Windows development build at `target/release/noryx-component-lab.exe`, or the Linux build at `target/linux/release/noryx-component-lab`. The repository build scripts refresh these paths along with Uptime Tools. No ZIP extraction or runtime assets are needed.

Style and interaction changes belong in `crates/noryx-ui`. The application supplies example content and callbacks only. Its initial version is 0.1.0; this development companion is not added to public Uptime Tools release assets automatically.

The catalog has 21 flat component routes: colors, typography, buttons, actions, inputs, selects, switches, badges, top navigation, compact/detailed sidebar items, savegames, snapshots, mod cards, selection tiles, islands, settings rows, scrollbars, spinner, branding and window controls. Each route shows supported states and a description; interactive samples use the production control. Static hover states are forced through the actual shared renderer, not recreated styles. Typeface comparison affects only this workbench; Uptime Tools is fixed to Exo 2.

The Windows-only `--ui-layout-check EMPTY_ABSOLUTE_DIRECTORY` renders all component routes with synthetic data, captures only its own window without activation/global input and exits. Run it only with the user's explicit app-test consent. It has no Uptime/save discovery dependency.
