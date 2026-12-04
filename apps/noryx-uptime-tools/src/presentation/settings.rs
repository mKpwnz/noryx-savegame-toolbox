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
        let appearance = self.select_button(select::Target::Appearance, cx);
        div()
            .child(ui.label("PREFERENCES", MUTED, noryx_ui::FONT_SMALL).mb_3())
            .child(ui.row(
                "Appearance",
                "System follows the light or dark preference of your device.",
                appearance,
            ))
            .child(
                ui.row(
                    "Workshop previews",
                    "Display cached Steam Workshop images beside mods.",
                    ui.switch("toggle-avatars", self.avatars_enabled, !self.is_busy())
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
                ui.label("INFORMATION · READ ONLY", MUTED, noryx_ui::FONT_SMALL)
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
        let mut content = div().flex().flex_col().gap_2().child(
            ui.row(
                "Uptime installation",
                game,
                ui.button("choose-game", "Change", false, !self.is_busy())
                    .h(px(30.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !this.is_busy() {
                            this.choose_folder(true, window, cx);
                        }
                    })),
            )
            .mb_0(),
        );
        for path in self.discovery.mods.iter().take(16) {
            content = content.child(
                ui.row(
                    "Mod search location",
                    path.display().to_string(),
                    ui.read_only("Detected"),
                )
                .mb_0(),
            );
        }
        content = content.when(self.error, |content| {
            content.child(ui.label(self.status.clone(), 0xF59290, noryx_ui::FONT_META))
        });
        content.child(
            div()
                .mt_3()
                .flex()
                .gap_2()
                .child(
                    ui.button("add-mod-root", "Add mod location", false, !self.is_busy())
                        .on_click(cx.listener(|this, _, window, cx| {
                            if !this.is_busy() {
                                this.choose_folder(false, window, cx);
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

    fn about_settings(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        div()
            .child(ui.row(
                "NORYX | Uptime Tools",
                format!(
                    "Version {} · {}",
                    env!("CARGO_PKG_VERSION"), crate::platform::platform_label()
                ),
                ui.read_only("Community utility"),
            ))
            .child(self.updates_settings(cx))
            .child(ui.row("Open-source licenses", "Complete license texts are included in this executable.", ui.button("export-licenses", "Export licenses", false, true).on_click(cx.listener(|this, _, _, cx| {
                match crate::licensing::export() { Ok(path) => this.updater.status = format!("Licenses saved to {}", path.display()), Err(error) => this.updater.status = format!("Could not export licenses: {error:#}") }
                cx.notify();
            }))))

            .child(ui.row(
                "Sandbox creator",
                "Create a new empty native world with map, starting cash, seed and automatic EDD/line profiles.",
                ui.read_only("Available"),
            ))
    }

    pub(super) fn settings_page(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut categories = div()
            .id("settings-nav-scroll")
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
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
                ui.sidebar_item(
                    SharedString::from(format!("settings-{index}")),
                    section.name(),
                    description,
                    icon,
                    selected,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !this.is_busy() && this.settings_section != section {
                        this.previous_settings = Some(this.settings_section);
                        this.settings_started = Some(std::time::Instant::now());
                        this.focus.focus(window);
                        this.settings_section = section;
                        cx.notify();
                    }
                })),
            );
        }
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .gap_2()
            .child(
                ui.column(layout::SIDEBAR_WIDTH, "settings-navigation")
                    .child(ui.section_title("Settings", 4, None))
                    .child(
                        self.scroller(scrollbars::Area::SettingsNav, categories, cx)
                            .p_2()
                            .rounded(px(8.))
                            .bg(ui.rgb(BG)),
                    ),
            )
            .child(
                self.scroller(
                    scrollbars::Area::Settings,
                    div()
                        .id("settings-content")
                        .rounded(px(8.))
                        .bg(ui.rgb(BG))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .px_6()
                        .py_4()
                        .child(
                            div().w_full().max_w(px(980.)).child(motion::crossfade(
                                self.previous_settings
                                    .filter(|_| motion::active(self.settings_started))
                                    .map(|section| {
                                        self.settings_content(section, cx).into_any_element()
                                    }),
                                self.settings_content(self.settings_section, cx)
                                    .into_any_element(),
                                self.settings_started,
                                ui.rgb(BG),
                                false,
                            )),
                        ),
                    cx,
                )
                .rounded(px(8.))
                .bg(ui.rgb(BG)),
            )
    }
}

impl Manager {
    fn settings_content(&self, section: Section, cx: &Context<Self>) -> Div {
        let content = match section {
            Section::General => self.general_settings(cx),
            Section::Installation => self.installation_settings(cx),
            Section::Saves => self.save_settings(),
            Section::About => self.about_settings(cx),
        };
        div()
            .w_full()
            .child(
                self.ui
                    .label(section.name(), TEXT, 20.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .mb_4(),
            )
            .child(content)
    }
}
