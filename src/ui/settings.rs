use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    General,
    Installation,
    Saves,
    About,
}

impl Section {
    fn name(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Installation => "Game & mods",
            Self::Saves => "Save protection",
            Self::About => "About",
        }
    }
}

impl Manager {
    fn general_settings(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut appearance = div()
            .flex()
            .gap_1()
            .p_1()
            .rounded_lg()
            .bg(ui.rgb(ui.input()));
        for (index, mode, text) in [
            (0, theme::Mode::System, "System"),
            (1, theme::Mode::Light, "Light"),
            (2, theme::Mode::Dark, "Dark"),
        ] {
            let selected = self.preferences.appearance == mode;
            appearance = appearance.child(
                ui.button(
                    SharedString::from(format!("appearance-{index}")),
                    text,
                    selected,
                    !self.is_busy(),
                )
                .h(px(32.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.is_busy() {
                        return;
                    }
                    this.preferences.appearance = mode;
                    this.sync_theme(window, cx);
                    this.remember_preferences();
                    cx.notify();
                })),
            );
        }
        div()
            .child(ui.label("PREFERENCES", MUTED, 11.).mb_3())
            .child(ui.row(
                "Appearance",
                "System follows your Windows light or dark preference.",
                appearance,
            ))
            .child(
                ui.row(
                    "Workshop previews",
                    "Display cached Steam Workshop images beside mods.",
                    ui.button(
                        "toggle-avatars",
                        if self.avatars_enabled { "On" } else { "Off" },
                        self.avatars_enabled,
                        !self.is_busy(),
                    )
                    .h(px(32.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.is_busy() {
                            return;
                        }
                        this.avatars_enabled = !this.avatars_enabled;
                        this.remember_preferences();
                        if this.avatars_enabled {
                            this.load_avatars(cx);
                        }
                        cx.notify();
                    })),
                ),
            )
            .child(
                ui.row(
                    "Savegame columns",
                    "Drag the handles between columns to resize them. Widths are remembered.",
                    ui.button("reset-widths", "Reset widths", false, !self.is_busy())
                        .on_click(cx.listener(|this, _, window, cx| {
                            if this.is_busy() {
                                return;
                            }
                            this.preferences.savegames_width = 300.;
                            this.preferences.snapshots_width = 300.;
                            this.sync_theme(window, cx);
                            this.remember_preferences();
                            cx.notify();
                        })),
                ),
            )
            .child(
                ui.label("INFORMATION · READ ONLY", MUTED, 11.)
                    .mt_6()
                    .mb_3(),
            )
            .child(ui.info_row("Language", "Application language", "English"))
    }

    fn installation_settings(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let game = self
            .discovery
            .game
            .as_ref()
            .map_or_else(|| "Not detected".into(), |path| path.display().to_string());
        let mut content = div().child(
            ui.row(
                "Uptime installation",
                game,
                ui.button("choose-game", "Change", false, !self.is_busy())
                    .h(px(30.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.is_busy() {
                            this.choose_folder(true, cx);
                        }
                    })),
            ),
        );
        for path in self.discovery.mods.iter().take(16) {
            content = content.child(ui.row(
                "Mod search location",
                path.display().to_string(),
                ui.read_only("Detected"),
            ));
        }
        content.child(
            div()
                .mt_3()
                .flex()
                .gap_2()
                .child(
                    ui.button("add-mod-root", "Add mod location", false, !self.is_busy())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.is_busy() {
                                this.choose_folder(false, cx);
                            }
                        })),
                )
                .child(
                    ui.button("redetect-game", "Detect again", false, !self.is_busy())
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                ),
        )
    }

    fn save_settings(&self) -> Div {
        let ui = self.ui;
        div().child(ui.row("Save library", self.discovery.saves_dir.display().to_string(), ui.read_only(format!("{} snapshots", self.discovery.saves.len()))))
            .child(ui.row("Original saves", "Variants are created beside the original. Existing files are never overwritten.", ui.read_only("Protected")))
            .child(ui.row("Verified backups", "Each variant includes a verified source backup, preserved thread metadata and migration receipt.", ui.read_only("Always on")))
            .child(ui.row("Removal checks", "Equipment references, scenario ownership and dependencies block unsafe removal.", ui.read_only("Always on")))
    }

    fn about_settings(&self) -> Div {
        let ui = self.ui;
        div()
            .child(ui.row(
                "NORYX | Uptime Tools",
                format!(
                    "Version {} · Rust + GPUI · Windows x64",
                    env!("CARGO_PKG_VERSION")
                ),
                ui.read_only("Community utility"),
            ))
            .child(ui.row(
                "Local test executable",
                "The same path receives every new release build.",
                ui.meta("target/release/noryx-uptime-tools.exe"),
            ))
            .child(ui.row(
                "Sandbox creator",
                "Create a new empty native world with map, starting cash, seed and automatic EDD/line profiles.",
                ui.read_only("Available"),
            ))
    }

    pub(super) fn settings_page(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut categories = div()
            .w(px(self.savegames_width))
            .h_full()
            .flex_shrink_0()
            .p_4()
            .rounded_xl()
            .bg(ui.rgb(BG))
            .child(
                ui.label("Settings", TEXT, 22.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .mb_2(),
            );
        categories = categories.child(ui.meta("WORKSPACE PREFERENCES").mb_4().text_size(px(10.)));
        for (index, section) in [
            Section::General,
            Section::Installation,
            Section::Saves,
            Section::About,
        ]
        .into_iter()
        .enumerate()
        {
            let selected = self.settings_section == section;
            let (icon, description) = match section {
                Section::General => ("settings.svg", "Theme and previews"),
                Section::Installation => ("mods.svg", "Installation and content"),
                Section::Saves => ("shield.svg", "Backups and safe variants"),
                Section::About => ("info.svg", "Version and credits"),
            };
            categories = categories.child(
                ui.selection(SharedString::from(format!("settings-{index}")), selected)
                    .p_3()
                    .mb_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        svg()
                            .path(icon)
                            .size(px(18.))
                            .text_color(ui.rgb(if selected { ACCENT_TEXT } else { MUTED })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                ui.label(
                                    section.name(),
                                    if selected { ACCENT_TEXT } else { TEXT },
                                    13.,
                                )
                                .font_weight(FontWeight::MEDIUM),
                            )
                            .child(ui.meta(description).text_size(px(11.)).mt_1()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.is_busy() {
                            this.settings_section = section;
                            cx.notify();
                        }
                    })),
            );
        }
        let content = match self.settings_section {
            Section::General => self.general_settings(cx),
            Section::Installation => self.installation_settings(cx),
            Section::Saves => self.save_settings(),
            Section::About => self.about_settings(),
        };
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .gap_2()
            .child(categories)
            .child(
                self.scroller(
                    scrollbars::Area::Settings,
                    div()
                        .id("settings-content")
                        .rounded_xl()
                        .bg(ui.rgb(BG))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .px_8()
                        .py_6()
                        .child(
                            div()
                                .w_full()
                                .max_w(px(980.))
                                .child(
                                    ui.meta(format!(
                                        "SETTINGS / {}",
                                        self.settings_section.name().to_uppercase()
                                    ))
                                    .text_size(px(10.)),
                                )
                                .child(
                                    ui.heading(
                                        self.settings_section.name(),
                                        "Configure your local workspace",
                                    )
                                    .mt_3()
                                    .mb_6(),
                                )
                                .child(content),
                        ),
                    cx,
                )
                .rounded_xl()
                .bg(ui.rgb(BG)),
            )
    }
}

impl Ui {
    pub(super) fn row(
        &self,
        title: &str,
        description: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Div {
        let ui = *self;
        div()
            .p_4()
            .mb_2()
            .rounded_lg()
            .bg(ui.rgb(SURFACE))
            .flex()
            .items_center()
            .gap_6()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        ui.label(SharedString::from(title.to_owned()), TEXT, 13.)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(ui.meta(description).mt_2()),
            )
            .child(control)
    }
}

impl Ui {
    fn read_only(&self, value: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .flex_col()
            .items_end()
            .gap_1()
            .max_w(px(360.))
            .child(self.label(value, TEXT, 13.))
            .child(self.label("Read only", MUTED, 11.))
    }
    pub(super) fn info_row(
        &self,
        title: &str,
        description: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Div {
        self.row(title, description, self.read_only(value))
    }
}
