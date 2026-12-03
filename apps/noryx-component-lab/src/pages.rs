use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Colors,
    Typography,
    Buttons,
    Actions,
    Inputs,
    Selects,
    Switches,
    Badges,
    Navigation,
    SidebarRows,
    SidebarCards,
    Savegames,
    Snapshots,
    ModCards,
    Tiles,
    Islands,
    SettingsRows,
    Scrollbars,
    Progress,
    Branding,
    WindowControls,
    Settings,
}
impl Section {
    pub const ALL: [Self; 21] = [
        Self::Colors,
        Self::Typography,
        Self::Buttons,
        Self::Actions,
        Self::Inputs,
        Self::Selects,
        Self::Switches,
        Self::Badges,
        Self::Navigation,
        Self::SidebarRows,
        Self::SidebarCards,
        Self::Savegames,
        Self::Snapshots,
        Self::ModCards,
        Self::Tiles,
        Self::Islands,
        Self::SettingsRows,
        Self::Scrollbars,
        Self::Progress,
        Self::Branding,
        Self::WindowControls,
    ];
    pub fn data(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Colors => (
                "Colors",
                "Shared surface, accent and semantic color tokens in the current appearance.",
                "info.svg",
            ),
            Self::Typography => (
                "Typography",
                "Exo 2 sizes and weights. Uptime Tools always uses the bundled Exo 2 font.",
                "info.svg",
            ),
            Self::Buttons => (
                "Buttons",
                "Primary and secondary actions: default, hover and disabled. Click the live action to test feedback.",
                "mods.svg",
            ),
            Self::Actions => (
                "Mod actions",
                "All semantic action tones used by mod management, with enabled and disabled states.",
                "mods.svg",
            ),
            Self::Inputs => (
                "Text inputs",
                "Real shared input frames in each visual state, plus an editable input for focus, selection and typing.",
                "settings.svg",
            ),
            Self::Selects => (
                "Selects",
                "Trigger states and selected, unselected, hovered and keyboard-highlighted options. The live example opens a real dropdown.",
                "chevron-down.svg",
            ),
            Self::Switches => (
                "Switches",
                "On, off, hover and disabled variants use the exact production switch, border and thumb transition.",
                "settings.svg",
            ),
            Self::Badges => (
                "Badges",
                "Neutral and accented badges for counts, day markers and save status.",
                "info.svg",
            ),
            Self::Navigation => (
                "Top navigation",
                "Neutral surfaces and text; only the active icon carries the accent color. Shared by both apps.",
                "mods.svg",
            ),
            Self::SidebarRows => (
                "Sidebar rows",
                "Compact navigation without descriptions: default, hover and selected.",
                "mods.svg",
            ),
            Self::SidebarCards => (
                "Sidebar cards",
                "Detailed navigation with readable metadata, as used by maps and settings.",
                "map-campus.svg",
            ),
            Self::Savegames => (
                "Savegame cards",
                "Full-width names with map, money and snapshot count. Scenario details stay in the selected summary.",
                "mods.svg",
            ),
            Self::Snapshots => (
                "Snapshot cards",
                "Day at top right, status at bottom left and cash at bottom right. Long names and unknown status remain readable.",
                "mods.svg",
            ),
            Self::ModCards => (
                "Mod cards",
                "Unused, protected, pending addition, pending removal and unavailable content.",
                "mods.svg",
            ),
            Self::Tiles => (
                "Selection tiles",
                "Default, hover and selected content choices, with a live selection example.",
                "map-campus.svg",
            ),
            Self::Islands => (
                "Islands",
                "Workspace surfaces and separated headers/footers use the same corner radius and padding.",
                "map-campus.svg",
            ),
            Self::SettingsRows => (
                "Settings rows",
                "Editable controls and clearly marked read-only information, including long wrapping descriptions.",
                "settings.svg",
            ),
            Self::Scrollbars => (
                "Scrollbars",
                "A scrollbar appears only when content overflows. Wheel easing and direct thumb dragging use the production implementation.",
                "mods.svg",
            ),
            Self::Progress => (
                "Spinner",
                "The production activity indicator, shown at rest and during an operation.",
                "refresh.svg",
            ),
            Self::Branding => (
                "Branding",
                "Original NORYX vectors, product subtitle and compact version badge.",
                "info.svg",
            ),
            Self::WindowControls => (
                "Window controls",
                "Native-style caption glyphs and hover feedback. These samples do not operate the window.",
                "maximize.svg",
            ),
            Self::Settings => (
                "Lab settings",
                "Appearance and typeface comparison apply only to this component workbench.",
                "settings.svg",
            ),
        }
    }
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}
fn grid() -> Div {
    div().flex().flex_wrap().items_start().gap_4()
}
fn sample(ui: Theme, title: &str, content: impl IntoElement) -> Div {
    ui.island()
        .p_4()
        .flex_1()
        .flex_shrink_0()
        .min_w(px(210.))
        .child(ui.meta(title.to_owned()).mb_3())
        .child(content)
}
fn entry(
    kind: noryx_ui::EntryKind,
    title: &str,
    status: &str,
    selected: bool,
) -> noryx_ui::EntryCard {
    noryx_ui::EntryCard {
        kind,
        corner_badge: (kind == noryx_ui::EntryKind::Snapshot).then(|| "Day 114".into()),
        title: title.to_owned().into(),
        subtitle: "Sandbox".into(),
        detail: (kind == noryx_ui::EntryKind::Savegame).then(|| "Campus".into()),
        balance: "$1,000,000,000".into(),
        badge: status.to_owned().into(),
        badge_accent: selected,
    }
}
impl Lab {
    pub(super) fn body(&self, ui: Theme, cx: &Context<Self>) -> Div {
        match self.section {
            Section::Colors => colors(ui),
            Section::Typography => typography(ui),
            Section::Buttons => self.buttons(ui, cx),
            Section::Actions => actions(ui),
            Section::Inputs => self.inputs(ui),
            Section::Selects => self.selects(ui, cx),
            Section::Switches => self.switches(ui, cx),
            Section::Badges => badges(ui),
            Section::Navigation => navigation(ui),
            Section::SidebarRows => sidebar_rows(ui),
            Section::SidebarCards => sidebar_cards(ui),
            Section::Savegames => entries(ui, false),
            Section::Snapshots => entries(ui, true),
            Section::ModCards => mod_cards(ui),
            Section::Tiles => self.tiles(ui, cx),
            Section::Islands => islands(ui),
            Section::SettingsRows => settings_rows(ui),
            Section::Scrollbars => self.scrollbars(ui),
            Section::Progress => progress(ui),
            Section::Branding => branding(ui),
            Section::WindowControls => caption(ui),
            Section::Settings => self.settings(ui, cx),
        }
    }
    fn buttons(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let mut result = grid();
        for (primary, name) in [(true, "Primary"), (false, "Secondary")] {
            let id = name.to_lowercase();
            result = result.child(sample(
                ui,
                name,
                stack()
                    .child(ui.button(
                        SharedString::from(format!("{id}-default")),
                        "Default",
                        primary,
                        true,
                    ))
                    .child(
                        ui.button(
                            SharedString::from(format!("{id}-hover")),
                            "Hover",
                            primary,
                            true,
                        )
                        .preview_hover(),
                    )
                    .child(ui.button(
                        SharedString::from(format!("{id}-disabled")),
                        "Disabled",
                        primary,
                        false,
                    )),
            ));
        }
        stack().child(result).child(
            ui.row(
                "Live action",
                format!("Clicked {} times", self.clicks),
                ui.button("live-action", "Click to test", true, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks = this.clicks.saturating_add(1);
                        cx.notify();
                    })),
            ),
        )
    }
    fn inputs(&self, ui: Theme) -> Div {
        let mut result = stack();
        for (index, label, text, focused, enabled, hovered) in [
            (0, "Empty", "", false, true, false),
            (1, "Filled", "My sandbox", false, true, false),
            (2, "Hover", "Border hover", false, true, true),
            (3, "Focused", "Focused border", true, true, false),
            (4, "Disabled", "Not editable", false, false, false),
        ] {
            let frame = ui.input_frame(
                div()
                    .id(SharedString::from(format!("input-state-{index}")))
                    .child(ui.input_contents(ui.label(text, TEXT, FONT_BODY).line_height(px(20.)))),
                focused,
                enabled,
            );
            let frame = if hovered {
                frame.preview_hover()
            } else {
                frame
            };
            result = result.child(sample(ui, label, frame));
        }
        result.child(sample(
            ui,
            "Live input — click to focus and type",
            self.input.clone(),
        ))
    }
    fn selects(&self, ui: Theme, cx: &Context<Self>) -> Div {
        stack()
            .child(
                grid()
                    .child(sample(
                        ui,
                        "Default",
                        ui.select_trigger("select-default", "Select an option", false),
                    ))
                    .child(sample(
                        ui,
                        "Hover",
                        ui.select_trigger("select-hover", "Hover", false)
                            .preview_hover(),
                    ))
                    .child(sample(
                        ui,
                        "Focused / open",
                        ui.select_trigger("select-focused", "Focused", true),
                    ))
                    .child(sample(
                        ui,
                        "Disabled",
                        ui.select_trigger_state("select-disabled", "Unavailable", false, false),
                    )),
            )
            .child(sample(
                ui,
                "Option states",
                stack()
                    .child(ui.select_option("option-idle", "Unselected", false, false))
                    .child(
                        ui.select_option("option-hover", "Hover", false, false)
                            .preview_hover(),
                    )
                    .child(ui.select_option("option-keyboard", "Keyboard highlight", false, true))
                    .child(ui.select_option("option-selected", "Selected", true, false)),
            ))
            .child(sample(
                ui,
                "Live dropdown",
                self.select(ui, Menu::Example, cx),
            ))
    }
    fn switches(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let mut result = grid();
        for (index, name, on, enabled, hover) in [
            (0, "Off", false, true, false),
            (1, "On", true, true, false),
            (2, "Off · hover", false, true, true),
            (3, "On · hover", true, true, true),
            (4, "Disabled · off", false, false, false),
            (5, "Disabled · on", true, false, false),
        ] {
            let control = ui.switch(SharedString::from(format!("switch-{index}")), on, enabled);
            result = result.child(sample(
                ui,
                name,
                if hover {
                    control.preview_hover()
                } else {
                    control
                },
            ));
        }
        stack().child(result).child(
            ui.row(
                "Live switch",
                "Toggle to test thumb movement and the input-style border.",
                ui.switch("lab-switch", self.on, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.on = !this.on;
                        cx.notify();
                    })),
            ),
        )
    }
    fn tiles(&self, ui: Theme, cx: &Context<Self>) -> Div {
        grid()
            .child(sample(
                ui,
                "Default",
                ui.choice(
                    "tile-default".into(),
                    "Campus".into(),
                    "Map option".into(),
                    false,
                ),
            ))
            .child(sample(
                ui,
                "Hover",
                ui.choice(
                    "tile-hover".into(),
                    "Campus".into(),
                    "Map option".into(),
                    false,
                )
                .preview_hover(),
            ))
            .child(sample(
                ui,
                "Selected",
                ui.choice(
                    "tile-selected".into(),
                    "Campus".into(),
                    "Map option".into(),
                    true,
                ),
            ))
            .child(sample(
                ui,
                "Live selection",
                ui.choice(
                    "tile-live".into(),
                    "Toggle selection".into(),
                    "Click to switch state".into(),
                    self.choice,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.choice = !this.choice;
                    cx.notify();
                })),
            ))
    }
    fn scrollbars(&self, ui: Theme) -> Div {
        let mut overflowing = div()
            .id("scroll-overflow")
            .flex()
            .flex_col()
            .gap_2()
            .overflow_y_scroll();
        for index in 0..24 {
            overflowing =
                overflowing.child(ui.meta(format!("Row {}", index + 1)).py_2().flex_shrink_0());
        }
        stack()
            .child(sample(
                ui,
                "Overflow · wheel and thumb dragging",
                div().h(px(240.)).flex().child(self.sample_scroll[0].view(
                    ui,
                    Area::Tasks,
                    overflowing,
                )),
            ))
            .child(sample(
                ui,
                "No overflow · no scrollbar",
                div().h(px(120.)).flex().child(
                    self.sample_scroll[1].view(
                        ui,
                        Area::Summary,
                        div()
                            .id("scroll-short")
                            .overflow_y_scroll()
                            .child(ui.meta("Short content")),
                    ),
                ),
            ))
    }
    fn settings(&self, ui: Theme, cx: &Context<Self>) -> Div {
        stack()
            .child(
                ui.row(
                    "Appearance",
                    "System follows your device preference.",
                    self.select(ui, Menu::Appearance, cx),
                )
                .mb_0(),
            )
            .child(
                ui.row(
                    "Typeface comparison",
                    "Workbench only; Uptime Tools always uses Exo 2.",
                    self.select(ui, Menu::Typeface, cx),
                )
                .mb_0(),
            )
            .child(
                ui.info_row(
                    "Primary accent",
                    "The same library with its Lime accent.",
                    "#A1FB1A",
                )
                .mb_0(),
            )
    }
}
fn colors(ui: Theme) -> Div {
    let mut result = grid();
    for (name, token) in [
        ("Canvas", SIDEBAR),
        ("Island", BG),
        ("Surface", SURFACE),
        ("Border", BORDER),
        ("Primary", ACCENT),
        ("Selected", ACCENT_BG),
    ] {
        result = result.child(sample(
            ui,
            name,
            div()
                .child(div().h(px(72.)).rounded(px(4.)).bg(ui.rgb(token)))
                .child(ui.meta(format!("#{:06X}", ui.resolve(token))).mt_2()),
        ));
    }
    result
}
fn typography(ui: Theme) -> Div {
    let mut result = stack();
    for (name, size) in [
        ("Page heading", FONT_HEADING),
        ("Section", FONT_SECTION),
        ("Mod title", FONT_TITLE),
        ("Body", FONT_BODY),
        ("Metadata", FONT_META),
        ("Compact", FONT_SMALL),
    ] {
        result = result.child(sample(
            ui,
            &format!("{name} · {size:.0} px"),
            stack()
                .child(ui.label("NORYX — The quick brown fox. 0123456789", TEXT, size))
                .child(
                    ui.label("Semibold — The quick brown fox. 0123456789", TEXT, size)
                        .font_weight(FontWeight::SEMIBOLD),
                ),
        ));
    }
    result
}
fn actions(ui: Theme) -> Div {
    let mut result = grid();
    for (index, text, tone) in [
        (0, "+ Add", Tone::Primary),
        (1, "In save / Undo", Tone::Success),
        (2, "Remove", Tone::Removal),
        (3, "Protected", Tone::Warning),
        (4, "Unavailable", Tone::Neutral),
    ] {
        result = result.child(sample(
            ui,
            text,
            stack()
                .child(ui.action(format!("action-{index}"), text, tone, true))
                .child(
                    ui.action(format!("action-hover-{index}"), "Hover", tone, true)
                        .preview_hover(),
                )
                .child(ui.action(format!("action-disabled-{index}"), "Disabled", tone, false)),
        ));
    }
    result
}
fn badges(ui: Theme) -> Div {
    grid()
        .child(sample(ui, "Neutral", ui.badge("Day 114", false)))
        .child(sample(ui, "Count", ui.badge("15", false)))
        .child(sample(ui, "Accented", ui.badge("MANUAL · MODDED", true)))
        .child(sample(
            ui,
            "Unknown",
            ui.badge("AUTO · STATUS UNKNOWN", false),
        ))
}
fn navigation(ui: Theme) -> Div {
    grid()
        .child(sample(
            ui,
            "Default",
            ui.navigation_item("nav-normal", "Mod manager", "mods.svg", false),
        ))
        .child(sample(
            ui,
            "Hover",
            ui.navigation_item("nav-hover", "Mod manager", "mods.svg", false)
                .preview_hover(),
        ))
        .child(sample(
            ui,
            "Selected",
            ui.navigation_item("nav-selected", "Mod manager", "mods.svg", true),
        ))
}
fn sidebar_rows(ui: Theme) -> Div {
    stack()
        .child(sample(
            ui,
            "Default",
            ui.compact_sidebar_item("sidebar-default", "Buttons", "mods.svg", false),
        ))
        .child(sample(
            ui,
            "Hover",
            ui.compact_sidebar_item("sidebar-hover", "Buttons", "mods.svg", false)
                .preview_hover(),
        ))
        .child(sample(
            ui,
            "Selected",
            ui.compact_sidebar_item("sidebar-selected", "Buttons", "mods.svg", true),
        ))
}
fn sidebar_cards(ui: Theme) -> Div {
    stack()
        .child(sample(
            ui,
            "Default",
            ui.sidebar_item(
                "sidebar-card-default",
                "Campus",
                "Default: Metro EDD",
                "map-campus.svg",
                false,
            ),
        ))
        .child(sample(
            ui,
            "Hover",
            ui.sidebar_item(
                "sidebar-card-hover",
                "Campus",
                "Default: Metro EDD",
                "map-campus.svg",
                false,
            )
            .preview_hover(),
        ))
        .child(sample(
            ui,
            "Selected",
            ui.sidebar_item(
                "sidebar-card-selected",
                "Campus",
                "Default: Metro EDD",
                "map-campus.svg",
                true,
            ),
        ))
}
fn entries(ui: Theme, snapshots: bool) -> Div {
    let mut result = grid();
    let variants: &[(&str, &str, bool)] = if snapshots {
        &[
            ("Manual", "MANUAL · UNMODDED", false),
            ("Selected", "AUTO · MODDED", true),
            ("Variant", "VARIANT · MODDED", true),
            ("Unknown", "MANUAL · STATUS UNKNOWN", false),
        ]
    } else {
        &[
            ("Default", "15", false),
            ("Selected", "3", true),
            ("Single snapshot", "1", false),
        ]
    };
    for (index, (name, status, selected)) in variants.iter().enumerate() {
        let data = entry(
            if snapshots {
                noryx_ui::EntryKind::Snapshot
            } else {
                noryx_ui::EntryKind::Savegame
            },
            "NORYX Game Hosting — Campus Sandbox",
            status,
            *selected,
        );
        result = result.child(sample(
            ui,
            name,
            div().w(px(SIDEBAR_WIDTH - 32.)).child(ui.entry_card(
                SharedString::from(format!("entry-{index}")),
                &data,
                *selected,
            )),
        ));
    }
    result
}
fn mod_cards(ui: Theme) -> Div {
    let mut result = stack();
    for (index, name, tone, note, enabled) in [
        (
            0,
            "Unused",
            Tone::Neutral,
            "Unused hardware · Eligible for removal",
            true,
        ),
        (
            1,
            "Protected",
            Tone::Warning,
            "In use · Remove equipment in Uptime first",
            false,
        ),
        (
            2,
            "Pending addition",
            Tone::Success,
            "Added to the planned variant",
            true,
        ),
        (
            3,
            "Pending removal",
            Tone::Removal,
            "Removed from the planned variant",
            true,
        ),
        (
            4,
            "Unavailable",
            Tone::Warning,
            "No hardware to add. Scenario-only content requires a new run.",
            false,
        ),
    ] {
        result = result.child(sample(
            ui,
            name,
            ui.mod_card(
                "NORYX Example Pack".into(),
                "0.1.0",
                note.into(),
                tone,
                ui.action(
                    format!("mod-action-{index}"),
                    if enabled { "Undo" } else { "Protected" },
                    tone,
                    enabled,
                ),
                ui.fallback().into_any_element(),
            ),
        ));
    }
    result
}
fn islands(ui: Theme) -> Div {
    stack()
        .child(
            ui.island()
                .p_4()
                .child(ui.heading("Header island", "Separate from the content and footer.")),
        )
        .child(
            ui.island()
                .p_5()
                .child(ui.meta("Content island · shared 8 px radius")),
        )
        .child(
            ui.island()
                .p_4()
                .child(ui.meta("Footer island · consistent canvas gaps")),
        )
}
fn settings_rows(ui: Theme) -> Div {
    stack().child(ui.row("Editable value","Actions are clearly separate from read-only information.",ui.button("row-change","Change",false,true)).mb_0())
        .child(ui.info_row("Read-only value","Detected information cannot be edited in this row.","Detected").mb_0())
        .child(ui.info_row("Long content","Long descriptions wrap without hiding the associated value or action. The production renderer uses the same spacing and type scale.","Read only").mb_0())
}
fn progress(ui: Theme) -> Div {
    grid()
        .child(sample(ui, "Idle", ui.meta("No operation is running.")))
        .child(sample(
            ui,
            "Active",
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(ui.spinner())
                .child(ui.meta("Checking selected packages…")),
        ))
}
fn branding(ui: Theme) -> Div {
    stack()
        .child(sample(
            ui,
            "Normal",
            div().h(px(64.)).child(ui.brand(
                SIDEBAR_WIDTH + 8.,
                None,
                "Component Library",
                "0.1.0",
            )),
        ))
        .child(sample(
            ui,
            "Compact",
            div()
                .h(px(64.))
                .child(ui.brand(240., None, "Component Library", "0.1.0")),
        ))
}
fn caption(ui: Theme) -> Div {
    let mut result = grid();
    for (id, hover_id, icon, title, close) in [
        (
            "sample-min",
            "sample-min-hover",
            "minimize.svg",
            "Minimize",
            false,
        ),
        (
            "sample-max",
            "sample-max-hover",
            "maximize.svg",
            "Maximize",
            false,
        ),
        (
            "sample-restore",
            "sample-restore-hover",
            "restore.svg",
            "Restore",
            false,
        ),
        (
            "sample-close",
            "sample-close-hover",
            "close.svg",
            "Close",
            true,
        ),
    ] {
        result = result.child(sample(
            ui,
            title,
            stack()
                .child(ui.meta("Default"))
                .child(ui.caption_button(id, icon, close))
                .child(ui.meta("Hover"))
                .child(ui.caption_button_state(hover_id, icon, close, true)),
        ));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::Section;
    #[test]
    fn every_component_has_one_distinct_page_and_description() {
        let mut titles = std::collections::BTreeSet::new();
        for page in Section::ALL {
            let (title, description, icon) = page.data();
            assert!(!title.is_empty() && !description.is_empty() && !icon.is_empty());
            assert!(titles.insert(title), "Duplicate component page: {title}");
            assert!(page != Section::Settings);
        }
        assert_eq!(titles.len(), 21);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod render_regression {
    use super::{FONT_HEADING, Lab, Section};
    use gpui::{TestAppContext, point, prelude::*, px, size};
    #[gpui::test]
    fn every_page_renders_its_own_heading_and_readable_text(cx: &mut TestAppContext) {
        cx.update(noryx_ui::text::TextAudit::enable);
        let (view, cx) = cx.add_window_view(Lab::new);
        cx.simulate_resize(size(px(1440.), px(860.)));
        for page in Section::ALL {
            view.update(cx, |this, cx| {
                this.section = page;
                cx.notify();
            });
            cx.update(|_, cx| noryx_ui::text::TextAudit::clear(cx));
            cx.draw(point(px(0.), px(0.)), size(px(1440.), px(860.)), |_, _| {
                view.clone().into_any_element()
            });
            if page == Section::Inputs {
                assert!(
                    view.read_with(cx, |this, _| this.scroll.has_vertical_overflow()),
                    "Long input page must scroll instead of clipping under the footer"
                );
            }
            let row = cx
                .debug_bounds("noryx-compact-sidebar-row")
                .expect("Sidebar row layout");
            assert_eq!(
                row.size.height,
                px(super::CONTROL_HEIGHT),
                "Sidebar rows must retain their fixed compact height"
            );
            let records = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
            assert!(
                records
                    .iter()
                    .any(|text| text.text == page.data().0 && text.font_size == FONT_HEADING),
                "Missing component page heading: {}",
                page.data().0
            );
            for text in records.iter().filter(|text| text.text.len() > 24) {
                assert!(
                    text.width > 0. && text.wrapped.lines().count() < 16,
                    "Unreadable component text on {}: {}",
                    page.data().0,
                    text.text
                );
            }
        }
    }
}
