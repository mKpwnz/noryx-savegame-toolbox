# NORYX | Uptime Tools - FigCraft design source

Open **NORYX-Uptime-Tools.figcraft** in FigCraft. This is a native editable document, not a screenshot or a renamed import. Built and reopened with FigCraft CLI 0.19.0 without driving the desktop.

## Pages

- **01 Foundations**: shared colors, typography and spacing guidance.
- **02 Components**: buttons, inputs, sidebar items, mod states, tool cards, selects, badges, toggles, island headers/footers, activity dialog and interchangeable vector map icons.
- **03 Tool hub proposal**: linked 1440 x 900 Home, Mod manager, Sandbox and Settings screens in Dark mode.
- **04 Light preview**: the same screens and component instances with the Light variable mode.

The document contains 628 nodes, four text styles and eleven color variables with Dark/Light values. Components expose text properties, states use native variant sets, and sidebar icons are instance-swap properties. The hub cards navigate to their tool; All tools returns to the hub. These are native prototype links.

## Proposed navigation

The hub is the scalable entry point. Global navigation is limited to returning to the tool collection and shared app concerns. The selected tool owns its context in the top bar and its internal sidebar/content. New tools become cards instead of permanently extending one global menu. This is a proposal for review; the hub has not been added to the application yet.

## Edit and maintain

Treat the reviewed `.figcraft` file as the editable design source. Change a main component to update its instances, use the exposed Title/Description/Label properties, and switch the Theme collection between Dark and Light. Map icons keep the exact Wiki geometry and their MIT notice in ../assets/MAP_ICONS_LICENSE.txt.

The Rust generator under ../tools/design and blueprint.commands.json reproduce the initial proposal. After manual edits, keep those edits in the native file; regenerate into a new output file rather than replacing your reviewed document. Design edits do not automatically change the GPUI implementation. Current spacing and token mappings are recorded in docs/UX_LAYOUT.md.

## Rebuild the initial proposal

From the repository root:

```powershell
cargo build --manifest-path tools/design/Cargo.toml --release --target-dir target/design-generator
./target/design-generator/release/noryx-design-blueprint.exe design/blueprint.commands.json
& 'C:/Program Files/FigCraft/figcraft-cli.exe' run design/blueprint.commands.json --out design/Proposal-new.figcraft --strict --no-system-fonts --automation-read-root . --automation-write-root design
```

Previews are native FigCraft exports under previews/dark and previews/light. They are design mockups, not application screenshots. No live FigCraft window or existing user design document was changed.
