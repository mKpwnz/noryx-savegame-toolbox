use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Icons,
    Colors,
    Typography,
    Buttons,
    Actions,
    Inputs,
    Selects,
    Switches,
    Badges,
    Navigation,
    Sidebars,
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
    StatusBar,
    Resizable,
    Advanced(noryx_ui::catalog::Kind),
}
impl Section {
    pub const ALL: [Self; 58] = [
        Self::Icons,
        Self::StatusBar,
        Self::Resizable,
        Self::Colors,
        Self::Typography,
        Self::Buttons,
        Self::Actions,
        Self::Inputs,
        Self::Selects,
        Self::Switches,
        Self::Badges,
        Self::Navigation,
        Self::Sidebars,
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
        Self::Advanced(noryx_ui::catalog::Kind::Checkboxes),
        Self::Advanced(noryx_ui::catalog::Kind::Radio),
        Self::Advanced(noryx_ui::catalog::Kind::Slider),
        Self::Advanced(noryx_ui::catalog::Kind::RangeSlider),
        Self::Advanced(noryx_ui::catalog::Kind::NumberInput),
        Self::Advanced(noryx_ui::catalog::Kind::TextArea),
        Self::Advanced(noryx_ui::catalog::Kind::Password),
        Self::Advanced(noryx_ui::catalog::Kind::Combobox),
        Self::Advanced(noryx_ui::catalog::Kind::Calendar),
        Self::Advanced(noryx_ui::catalog::Kind::DatePicker),
        Self::Advanced(noryx_ui::catalog::Kind::DateRange),
        Self::Advanced(noryx_ui::catalog::Kind::ColorPicker),
        Self::Advanced(noryx_ui::catalog::Kind::Tabs),
        Self::Advanced(noryx_ui::catalog::Kind::Accordion),
        Self::Advanced(noryx_ui::catalog::Kind::Collapsible),
        Self::Advanced(noryx_ui::catalog::Kind::Breadcrumbs),
        Self::Advanced(noryx_ui::catalog::Kind::Avatars),
        Self::Advanced(noryx_ui::catalog::Kind::Alerts),
        Self::Advanced(noryx_ui::catalog::Kind::ProgressBar),
        Self::Advanced(noryx_ui::catalog::Kind::Skeletons),
        Self::Advanced(noryx_ui::catalog::Kind::Tooltips),
        Self::Advanced(noryx_ui::catalog::Kind::Popover),
        Self::Advanced(noryx_ui::catalog::Kind::Dialog),
        Self::Advanced(noryx_ui::catalog::Kind::Sheet),
        Self::Advanced(noryx_ui::catalog::Kind::Notifications),
        Self::Advanced(noryx_ui::catalog::Kind::ContextMenu),
        Self::Advanced(noryx_ui::catalog::Kind::DropdownMenu),
        Self::Advanced(noryx_ui::catalog::Kind::Table),
        Self::Advanced(noryx_ui::catalog::Kind::Tree),
        Self::Advanced(noryx_ui::catalog::Kind::Descriptions),
        Self::Advanced(noryx_ui::catalog::Kind::Keyboard),
        Self::Advanced(noryx_ui::catalog::Kind::Tags),
        Self::Advanced(noryx_ui::catalog::Kind::Dividers),
    ];
    pub fn app_specific(self) -> bool {
        matches!(
            self,
            Self::Savegames | Self::Snapshots | Self::ModCards | Self::Actions
        )
    }
    pub fn data(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::StatusBar => (
                "Status bar",
                "Neutral and semantic status islands with flexible empty space.",
                "info.svg",
            ),
            Self::Resizable => (
                "Resizable containers",
                "Drag the handle between bounded panels to resize the content.",
                "mods.svg",
            ),
            Self::Icons => (
                "Icons",
                "Offline icon catalogue, categories and reusable SVG component.",
                "mods.svg",
            ),
            Self::Advanced(kind) => kind.data(),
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
            Self::Sidebars => (
                "Sidebars",
                "Flat navigation and labeled groups share one sidebar renderer.",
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
                "Compact, rounded caption controls with consistent spacing and hover feedback.",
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
    div().flex().flex_col().flex_shrink_0().gap_2()
}
fn grid() -> Div {
    div().flex().flex_wrap().items_start().gap_2()
}
pub(super) fn sample(ui: Theme, title: &str, content: impl IntoElement) -> Div {
    ui.island()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .flex_auto()
        .flex_shrink_0()
        .min_w(px(220.))
        .max_w_full()
        .child(
            ui.label(title.to_owned(), TEXT, FONT_META)
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(content)
}

fn entry(
    kind: noryx_uptime_ui::EntryKind,
    title: &str,
    status: &str,
    selected: bool,
) -> noryx_uptime_ui::EntryCard {
    noryx_uptime_ui::EntryCard {
        kind,
        corner_badge: (kind == noryx_uptime_ui::EntryKind::Snapshot).then(|| "Day 114".into()),
        title: title.to_owned().into(),
        subtitle: "Sandbox".into(),
        detail: (kind == noryx_uptime_ui::EntryKind::Savegame).then(|| "Campus".into()),
        balance: "$1,000,000,000".into(),
        badge: status.to_owned().into(),
        badge_accent: selected,
    }
}
impl Lab {
    pub(super) fn body(&self, ui: Theme, cx: &Context<Self>) -> Div {
        match self.section {
            Section::Icons => div().child(self.icons.clone()),
            Section::StatusBar => status_bars(ui),
            Section::Resizable => resizable(ui),
            Section::Advanced(kind)
                if catalog::supports_sizes(kind) && !self.size_catalogs.is_empty() =>
            {
                stack().children(self.size_catalogs.iter().cloned())
            }
            Section::Advanced(_) => div().child(self.catalog.clone()),
            Section::Colors => colors(ui),
            Section::Typography => typography(ui),
            Section::Buttons => self.buttons(ui, cx),
            Section::Actions => actions(ui),
            Section::Inputs => self.inputs(ui),
            Section::Selects => self.selects(ui, cx),
            Section::Switches => self.switches(ui, cx),
            Section::Badges => badges(ui),
            Section::Navigation => self.live_navigation(ui, cx),
            Section::Sidebars => self.sidebars(ui, cx),
            Section::SidebarRows => self.live_sidebar(ui, cx, false),
            Section::SidebarCards => self.live_sidebar(ui, cx, true),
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
        let mut content = stack();
        for entry in noryx_ui::PALETTE {
            let mut variants = grid();
            for size in noryx_ui::ControlSize::ALL {
                let id = format!("button-{}-{}", entry.name, size.name());
                variants = variants.child(
                    sample(
                        ui,
                        size.name(),
                        stack()
                            .child(
                                ui.button_variant(
                                    SharedString::from(format!("{id}-live")),
                                    entry.name,
                                    entry.variant,
                                    size,
                                    true,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                ui.button_variant(
                                    SharedString::from(format!("{id}-hover")),
                                    "Hover",
                                    entry.variant,
                                    size,
                                    true,
                                )
                                .preview_hover(),
                            )
                            .child(ui.button_variant(
                                SharedString::from(format!("{id}-disabled")),
                                "Disabled",
                                entry.variant,
                                size,
                                false,
                            )),
                    )
                    .min_w(px(160.)),
                );
            }
            content = content.child(
                ui.island()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(ui.label(entry.name, TEXT, FONT_TITLE))
                    .child(variants),
            );
        }
        content.child(ui.meta(format!("Live demo: {} clicks", self.clicks)))
    }

    fn inputs(&self, ui: Theme) -> Div {
        let mut sizes = div().flex().flex_col().gap_3();
        for (index, (size, input)) in noryx_ui::ControlSize::ALL
            .into_iter()
            .zip(&self.text_sizes)
            .enumerate()
        {
            sizes = sizes.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .debug_selector(move || format!("input-size-row-{index}"))
                    .child(
                        ui.label(
                            format!("{} · {:.0} px", size.name(), size.height()),
                            MUTED,
                            FONT_META,
                        )
                        .w(px(118.))
                        .flex_shrink_0(),
                    )
                    .child(div().flex_1().min_w(px(180.)).child(input.clone()))
                    .child(
                        ui.button_variant(
                            SharedString::from(format!("input-size-action-{index}")),
                            "Action",
                            noryx_ui::ButtonVariant::Secondary,
                            size,
                            true,
                        )
                        .w(px(92.)),
                    ),
            );
        }
        let mut states = grid();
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
                    .child(
                        ui.input_contents(
                            ui.label(text, TEXT, noryx_ui::ControlSize::Default.font())
                                .line_height(px(20.)),
                        ),
                    ),
                focused,
                enabled,
            );
            states = states.child(sample(
                ui,
                label,
                if hovered {
                    frame.preview_hover()
                } else {
                    frame
                },
            ));
        }
        stack()
            .child(sample(
                ui,
                "Sizes · real editable inputs with matching buttons",
                sizes,
            ))
            .child(states)
            .child(sample(ui, "Live input", self.input.clone()))
    }
    fn selects(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let mut sizes = div().flex().flex_wrap().gap_2();
        for size in noryx_ui::ControlSize::ALL {
            sizes = sizes.child(ui.select_trigger_sized(
                SharedString::from(format!("select-size-{}", size.name())),
                size.name(),
                false,
                true,
                size,
            ));
        }
        stack()
            .child(sample(ui, "Small / Default / Large", sizes))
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
        for size in noryx_ui::ControlSize::ALL {
            result = result.child(sample(
                ui,
                size.name(),
                ui.switch_sized(
                    SharedString::from(format!("switch-size-{}", size.name())),
                    true,
                    true,
                    size,
                ),
            ));
        }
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
            .p_2()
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
                    "The same blue accent as Uptime Tools.",
                    "#0792F1",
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
    for entry in noryx_ui::PALETTE {
        let color = if ui.dark { entry.dark } else { entry.light };
        result = result.child(
            sample(
                ui,
                entry.name,
                div().w_full().h(px(48.)).rounded(px(4.)).bg(rgb(color)),
            )
            .child(ui.meta(format!("#{color:06X}"))),
        );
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
        result = result.child(
            sample(
                ui,
                &format!("{name} · {size:.0} px"),
                stack()
                    .child(ui.label("NORYX — The quick brown fox. 0123456789", TEXT, size))
                    .child(
                        ui.label("Semibold — The quick brown fox. 0123456789", TEXT, size)
                            .debug_selector(move || format!("type-semib-{size}"))
                            .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .debug_selector(move || format!("type-panel-{size}")),
        );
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
    let mut variants = div().flex().flex_wrap().items_center().gap_2();
    for variant in noryx_ui::BadgeVariant::ALL {
        variants = variants.child(ui.badge(variant.name(), false).variant(variant));
    }
    stack()
        .child(sample(
            ui,
            "Title with badges",
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    ui.label("Kubernetes", TEXT, FONT_HEADING)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    ui.badge("BETA", false)
                        .variant(noryx_ui::BadgeVariant::Primary),
                )
                .child(ui.badge("3", false)),
        ))
        .child(sample(ui, "Shared color palette", variants))
        .child(
            grid()
                .child(sample(
                    ui,
                    "Content-fit in a column",
                    ui.badge("Day 114", false),
                ))
                .child(sample(ui, "Compact", ui.compact_badge("15", false)))
                .child(sample(
                    ui,
                    "Full width · explicit opt-in",
                    ui.badge_stretched("STRETCHED", false),
                )),
        )
}

fn navigation_states(ui: Theme) -> Div {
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
fn sidebar_rows_states(ui: Theme) -> Div {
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
fn sidebar_cards_states(ui: Theme) -> Div {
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
                noryx_uptime_ui::EntryKind::Snapshot
            } else {
                noryx_uptime_ui::EntryKind::Savegame
            },
            "NORYX Game Hosting — Campus Sandbox",
            status,
            *selected,
        );
        result = result.child(
            sample(
                ui,
                name,
                div().w(px(288.)).max_w_full().child(ui.entry_card(
                    SharedString::from(format!("entry-{index}")),
                    &data,
                    *selected,
                )),
            )
            .min_w(px(340.)),
        );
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

fn status_bars(ui: Theme) -> Div {
    let mut result = stack();
    for (name, tone) in [
        ("READY", None),
        ("CONNECTED", Some(noryx_ui::StatusTone::Green)),
        ("WARNING", Some(noryx_ui::StatusTone::Yellow)),
        ("ERROR", Some(noryx_ui::StatusTone::Red)),
        ("WORKING", Some(noryx_ui::StatusTone::Blue)),
    ] {
        result = result.child(
            ui.island().p_3().child(
                ui.status_bar()
                    .child(ui.status_badge(name, tone))
                    .child(ui.status_spacer())
                    .child(ui.status_badge("LAB", None)),
            ),
        );
    }
    result
}
fn resizable(ui: Theme) -> Div {
    use noryx_ui::catalog::controls::resizable::{h_resizable, resizable_panel};
    ui.island().p_4().h(px(280.)).child(
        h_resizable("demo-panels")
            .child(
                resizable_panel()
                    .size(px(180.))
                    .child(
                        ui.island()
                            .p_4()
                            .child(ui.label("Left panel", TEXT, FONT_BODY)),
                    ),
            )
            .child(
                resizable_panel().child(ui.island().p_4().flex_shrink_0().child(ui.label(
                    "Right panel",
                    TEXT,
                    FONT_BODY,
                ))),
            ),
    )
}

impl Lab {
    fn live_navigation(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let labels = ["Overview", "Activity", "Reports", "Settings"];
        let mut bar = div().flex().flex_wrap().gap_2().items_center();
        for (index, label) in labels.into_iter().enumerate() {
            bar = bar.child(
                ui.navigation_item(
                    SharedString::from(format!("live-nav-{index}")),
                    label,
                    "mods.svg",
                    self.demo_navigation == index,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.demo_navigation = index;
                    cx.notify();
                })),
            );
        }
        stack().child(navigation_states(ui)).child(
            ui.island()
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(ui.label("Live navigation", TEXT, FONT_TITLE))
                .child(bar)
                .child(ui.label(
                    format!("{} content", labels[self.demo_navigation]),
                    TEXT,
                    FONT_SECTION,
                )),
        )
    }
    fn live_sidebar(&self, ui: Theme, cx: &Context<Self>, detailed: bool) -> Div {
        let labels = ["General", "Appearance", "Notifications"];
        let mut nav = div()
            .w(px(200.))
            .max_w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_1();
        for (index, label) in labels.into_iter().enumerate() {
            let control = if detailed {
                ui.sidebar_item(
                    SharedString::from(format!("live-side-{index}")),
                    label,
                    "Supporting information",
                    "settings.svg",
                    self.demo_sidebar == index,
                )
            } else {
                ui.compact_sidebar_item(
                    SharedString::from(format!("live-side-{index}")),
                    label,
                    "settings.svg",
                    self.demo_sidebar == index,
                )
            };
            nav = nav.child(control.on_click(cx.listener(move |this, _, _, cx| {
                this.demo_sidebar = index;
                cx.notify();
            })));
        }
        stack()
            .child(if detailed {
                sidebar_cards_states(ui)
            } else {
                sidebar_rows_states(ui)
            })
            .child(
                ui.island()
                    .p_3()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .child(nav)
                    .child(ui.island().p_3().flex_1().min_w(px(140.)).child(ui.heading(
                        labels[self.demo_sidebar],
                        "Live content changes with the selection.",
                    ))),
            )
    }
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
        assert_eq!(titles.len(), 25 + noryx_ui::catalog::Kind::ALL.len());
    }
}

#[cfg(all(test, target_os = "linux"))]
mod render_regression {
    use super::{FONT_HEADING, Lab, Section};
    use gpui::{TestAppContext, point, prelude::*, px, size};
    #[gpui::test]
    fn every_page_renders_its_own_heading_and_readable_text(cx: &mut TestAppContext) {
        cx.update(|cx| {
            noryx_ui::catalog::init(cx);
            noryx_ui::text::TextAudit::enable(cx);
        });
        let (root, cx) = cx.add_window_view(|window, cx| {
            let lab = cx.new(|cx| Lab::new(window, cx));
            noryx_ui::catalog::Root::new(lab, window, cx)
        });
        let view = root.read_with(cx, |root, _| {
            root.view().clone().downcast::<Lab>().expect("Lab view")
        });
        cx.simulate_resize(size(px(1440.), px(860.)));
        for page in Section::ALL {
            view.update(cx, |this, cx| {
                this.app_specific = page.app_specific();
                this.show_section(page, cx);
                if let Section::Advanced(kind) = page {
                    this.catalog.update(cx, |catalog, cx| {
                        catalog.kind = kind;
                        cx.notify();
                    });
                }
                cx.notify();
            });
            cx.update(|_, cx| noryx_ui::text::TextAudit::clear(cx));
            cx.draw(point(px(0.), px(0.)), size(px(1440.), px(860.)), |_, _| {
                root.clone().into_any_element()
            });
            if page == Section::Typography {
                let panel = cx.debug_bounds("type-panel-22").expect("Heading panel");
                let text = cx
                    .debug_bounds("type-semib-22")
                    .expect("Large semibold sample");
                assert!(
                    text.bottom() + px(16.) <= panel.bottom(),
                    "Heading must retain its bottom padding"
                );
            }
            if page == Section::Inputs {
                for (name, height) in [
                    ("noryx-text-input-XS", 24.),
                    ("noryx-text-input-SM", 28.),
                    ("noryx-text-input-Normal", 32.),
                    ("noryx-text-input-LG", 36.),
                    ("noryx-text-input-XL", 40.),
                ] {
                    let bounds = cx.debug_bounds(name).expect("Actual input");
                    assert_eq!(bounds.size.height, px(height), "Input size {name}");
                }
            }
            let row = cx
                .debug_bounds(if page == Section::Icons {
                    "sidebar-row-All Icons"
                } else if page.app_specific() {
                    "sidebar-row-Mod actions"
                } else {
                    "sidebar-row-Accordions"
                })
                .expect("Sidebar row layout");
            assert_eq!(
                row.size.height,
                px(super::CONTROL_HEIGHT),
                "Sidebar rows must retain their fixed compact height"
            );
            let records = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
            if let Section::Advanced(kind) = page
                && super::catalog::supports_sizes(kind)
            {
                for size in noryx_ui::ControlSize::ALL {
                    let caption = format!("{} · {:.0} px", size.name(), size.height());
                    assert!(
                        records.iter().any(|text| text.text == caption),
                        "Missing simultaneous size: {caption}"
                    );
                }
            }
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

#[cfg(all(test, target_os = "linux"))]
mod appearance_regression {
    use super::{Lab, Section};
    use gpui::{AppContext, IntoElement, Modifiers, TestAppContext, point, px, size};
    #[gpui::test]
    fn direct_theme_toggle_preserves_the_component_and_edited_value(cx: &mut TestAppContext) {
        cx.update(noryx_ui::catalog::init);
        let (root, cx) = cx.add_window_view(|window, cx| {
            let lab = cx.new(|cx| Lab::new(window, cx));
            noryx_ui::catalog::Root::new(lab, window, cx)
        });
        let lab = root.read_with(cx, |root, _| root.view().clone().downcast::<Lab>().unwrap());
        lab.update(cx, |lab, cx| {
            lab.appearance = 2;
            lab.show_section(Section::Inputs, cx);
        });
        let input = lab.read_with(cx, |lab, _| lab.text_sizes[1].clone());
        input.update(cx, |input, cx| input.set_value("Keep this value", cx));
        for expected in [1, 2] {
            cx.draw(point(px(0.), px(0.)), size(px(1440.), px(860.)), |_, _| {
                root.clone().into_any_element()
            });
            let toggle = cx
                .debug_bounds("lab-appearance-toggle")
                .expect("Direct mode toggle");
            cx.simulate_click(toggle.center(), Modifiers::default());
            assert_eq!(lab.read_with(cx, |lab, _| lab.appearance), expected);
            assert!(lab.read_with(cx, |lab, _| lab.section == Section::Inputs));
            assert_eq!(
                input.read_with(cx, |input, _| input.value().to_string()),
                "Keep this value"
            );
        }
    }
}

impl Section {
    pub(super) fn first(app_specific: bool) -> Self {
        Self::ALL
            .into_iter()
            .filter(|section| section.app_specific() == app_specific)
            .min_by_key(|section| section.data().0.to_lowercase())
            .expect("Each area has component routes")
    }
}

#[cfg(test)]
mod navigation_order_tests {
    use super::Section;
    #[test]
    fn menu_areas_start_at_the_alphabetically_first_sidebar_entry() {
        assert!(Section::first(false) == Section::Advanced(noryx_ui::catalog::Kind::Accordion));
        assert!(Section::first(true) == Section::Actions);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod area_reset_regression {
    use super::{Lab, Section};
    use gpui::TestAppContext;
    #[gpui::test]
    fn top_menu_resets_to_first_item_and_clears_the_previous_search(cx: &mut TestAppContext) {
        cx.update(noryx_ui::catalog::init);
        let (lab, cx) = cx.add_window_view(Lab::new);
        lab.update(cx, |lab, cx| {
            lab.search
                .update(cx, |search, cx| search.set_value("Buttons", cx));
            lab.open_area(Section::Buttons, cx);
            assert!(lab.section == Section::first(false));
            assert!(lab.search.read(cx).value().is_empty());
            lab.open_area(Section::Savegames, cx);
            assert!(lab.section == Section::first(true));
            assert!(lab.app_specific);
        });
    }
}
