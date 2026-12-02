use super::views::{heading, meta};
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

fn row(title: &str, description: impl Into<SharedString>, control: impl IntoElement) -> Div {
    div()
        .p_4()
        .mb_2()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .flex()
        .items_center()
        .gap_6()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    label(SharedString::from(title.to_owned()), TEXT, 13.)
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(meta(description).mt_2().text_size(px(11.))),
        )
        .child(control)
}

impl Manager {
    fn general_settings(&self, cx: &Context<Self>) -> Div {
        let enabled = self.avatars_enabled;
        div().child(row("Appearance", "The workspace uses the NORYX dark palette.", badge("Dark", false)))
            .child(row("Language", "Application language", badge("English", false)))
            .child(row("Workshop previews", "Display Steam Workshop avatars. Images are cached locally; unavailable previews use a neutral icon.",
                button("toggle-avatars", if enabled { "On" } else { "Off" }, enabled, !self.is_busy()).h(px(30.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.is_busy() { return; }
                        this.avatars_enabled = !this.avatars_enabled;
                        if this.avatars_enabled { this.load_avatars(cx); }
                        cx.notify();
                    }))))
    }

    fn installation_settings(&self, cx: &Context<Self>) -> Div {
        let game = self
            .discovery
            .game
            .as_ref()
            .map_or_else(|| "Not detected".into(), |path| path.display().to_string());
        let mut content = div().child(row(
            "Uptime installation",
            game,
            button("choose-game", "Change", false, !self.is_busy())
                .h(px(30.))
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.is_busy() {
                        this.choose_folder(true, cx);
                    }
                })),
        ));
        for path in self.discovery.mods.iter().take(16) {
            content = content.child(row(
                "Mod search location",
                path.display().to_string(),
                badge("Detected", false),
            ));
        }
        content.child(
            div()
                .mt_3()
                .flex()
                .gap_2()
                .child(
                    button("add-mod-root", "Add mod location", false, !self.is_busy()).on_click(
                        cx.listener(|this, _, _, cx| {
                            if !this.is_busy() {
                                this.choose_folder(false, cx);
                            }
                        }),
                    ),
                )
                .child(
                    button("redetect-game", "Detect again", false, !self.is_busy())
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                ),
        )
    }

    fn save_settings(&self) -> Div {
        div().child(row("Save library", self.discovery.saves_dir.display().to_string(), badge(format!("{} snapshots", self.discovery.saves.len()), false)))
            .child(row("Original saves", "Variants are created beside the original. Existing files are never overwritten.", badge("Protected", true)))
            .child(row("Verified backups", "Each variant includes a verified source backup, preserved thread metadata and migration receipt.", badge("Always on", true)))
            .child(row("Removal checks", "Equipment references, scenario ownership and dependencies block unsafe removal.", badge("Always on", true)))
    }

    fn about_settings(&self) -> Div {
        div()
            .child(row(
                "NORYX Savegame Toolbox",
                format!(
                    "Version {} · Rust + GPUI · Windows x64",
                    env!("CARGO_PKG_VERSION")
                ),
                badge("Community utility", false),
            ))
            .child(row(
                "Local test executable",
                "The same path receives every new release build.",
                meta("target/release/noryx-savegame-toolbox.exe"),
            ))
            .child(row(
                "Sandbox creator",
                "Create a new empty native world with map, starting cash, seed and automatic EDD/line profiles.",
                badge("Available", true),
            ))
    }

    pub(super) fn settings_page(&self, cx: &Context<Self>) -> Div {
        let mut categories = div().w(px(228.)).h_full().flex_shrink_0().p_4().child(
            label("Settings", TEXT, 22.)
                .font_weight(FontWeight::SEMIBOLD)
                .mb_6(),
        );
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
            categories = categories.child(
                div()
                    .id(SharedString::from(format!("settings-{index}")))
                    .px_3()
                    .py_3()
                    .mb_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected { SURFACE } else { BG }))
                    .hover(|style| style.bg(rgb(SURFACE)))
                    .child(label(
                        section.name(),
                        if selected { ACCENT_TEXT } else { MUTED },
                        13.,
                    ))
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
            .child(categories)
            .child(
                div()
                    .id("settings-content")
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
                                meta(format!(
                                    "SETTINGS / {}",
                                    self.settings_section.name().to_uppercase()
                                ))
                                .text_size(px(10.)),
                            )
                            .child(
                                heading(
                                    self.settings_section.name(),
                                    "Configure your local workspace",
                                )
                                .mt_3()
                                .mb_6(),
                            )
                            .child(content),
                    ),
            )
    }
}
