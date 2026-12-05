# NORYX Uptime UI

Application-specific Savegame, Snapshot and Mod card renderers and mod action states. This package depends on the generic `noryx-ui` toolkit; the dependency never points back from the toolkit to game UI.

Tools and the Lab application-specific gallery use the same `UptimeComponents` implementation. Data discovery and save operations remain in Tools. The Lab supplies synthetic `EntryCard` values only. Keep domain cards here and general controls, palettes, typography, scroll, chrome and motion in `noryx-ui`.
