# NORYX UI

Shared Rust/GPUI component library consumed by Uptime Tools and the independent Component Lab application. It has no dependency on Uptime Tools and contains no game/save discovery or migration code.

## Ownership

- `theme.rs`, `tokens.rs`: System-compatible light/dark palettes, Blue/Lime accent roles and shared 12/14/15/16/18/22 px typography tokens.
- `widgets.rs`, `cards.rs`, `switch.rs`: actual buttons, selects, input fields, switches, selection/entry/mod cards, settings rows, islands and branding.
- `input.rs`: reusable text input and keyboard/clipboard behavior.
- `motion/`, `scroll/`: actual hover, crossfade, smooth-wheel and draggable-scrollbar behavior.
- `header.rs`, `window_*`: shared header gestures and native window operations.
- `assets/`: canonical UI SVGs and bundled Exo 2 with its OFL license/provenance.

Both applications depend on this package by path. Update components here rather than copying styling into a consumer. Uptime-specific controllers convert their data to these shared renderers; Component Lab uses synthetic examples of those same renderers.

```rust
use noryx_ui::{Accent, Theme};
let ui = Theme::new(true, Accent::Lime);
let action = ui.button("example", "Primary action", true, true);
let switch = ui.switch("previews", true, true);
```

Install bundled fonts through `noryx_ui::install_fonts(cx)`, register `Assets` with GPUI, and place the current Theme in GPUI globals. Consumers may select `Typography::Exo2` or `Typography::System`; no system font installation is required.

## Verification

The full repository build checks every workspace package and builds both applications. Linux-only in-memory GPUI tests cover layout, hover, event dispatch and crossfade input ownership without opening desktop windows. Native window appearance remains a separate manual check.

Exo 2 is distributed under SIL OFL 1.1; see `assets/fonts/OFL.txt` and `provenance.json`. Its upstream source is [Google Fonts](https://github.com/google/fonts/tree/main/ofl/exo2). Input behavior retains its Apache-2.0 attribution to GPUI examples. Library code is MIT; included icon/font notices retain their own licenses.

Unselected select options use a transparent resting surface. The selected option uses an accent surface and checkmark. Neutral fill indicates mouse hover or keyboard focus on other options; use `select_option` rather than `selection` in dropdowns. Both applications consume this renderer.

Labels are flex columns all the way to the actual text leaf. Optional `text::TextAudit` records bounded in-memory evidence of text bounds, font sizes and soft wraps when explicitly enabled; it performs no recording in a normal app session and has no filesystem or capture access. Native window framing is shared by both consumers.
