# NORYX | Uptime Tools 0.5.1

The workspace now reserves a uniform 8 px outer margin, including below the footer. Snapshot management has three separate rounded islands: snapshot header, mod content and action footer. New sandbox uses the same header/content/footer pattern. Settings shares the same outer spacing. Content and footers are separated by an 8 px canvas gap.

A large NORYX Uptime Tools lockup uses the original NORYX vector lettering and symbol. Version information sits below the lockup. Navigation begins above the content, aligning with visible library columns; the previous workspace/version text on the right is removed. Native Windows caption colors continue to match the canvas, retaining OS-owned controls.

The dark appearance is darker. Savegame rows remain visible as separate selection tiles before selection. Refresh is an icon button in the Savegames header, and the snapshot helper footer is removed. Inputs have 2 px borders, matching inset surfaces and rounded corners, plus hover/focus feedback.

Snapshot badges combine AUTO/MANUAL/VARIANT with MODDED/UNMODDED. The gameplay-modded marker is read from the actual save in a background task when its savegame group is selected. Checking and unknown states are explicit; filenames and installed mods never decide whether a world is modded. A historically modded world remains marked modded after all active mods have been removed. The CLI inspection report also exposes the saved marker.

The new **Components** page displays the same reusable islands, actions, icon buttons, inputs, selection tiles, badges, mod cards, settings rows, spinner and checklist used by live pages. Its editable previews do not write saves.

Validation: full optimized build, strict Clippy and 26 Rust tests, including both-mode contrast and persisted/unknown modded-state cases. The native migration and sandbox implementation is unchanged. Synthetic regression checks are documented in VALIDATION.md. No live GUI or player saves were operated for development tests; visual and interaction review remains manual.

Latest test EXE: `target/release/noryx-uptime-tools.exe`. The previous `target/release/noryx-savegame-toolbox.exe` remains a build-refreshed alias. Existing draft releases and historical packages are preserved.
