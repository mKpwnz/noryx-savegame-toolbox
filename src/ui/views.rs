use super::*;
use crate::library;

fn heading(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(label(title, TEXT, 20.).font_weight(FontWeight::SEMIBOLD))
        .child(label(subtitle, MUTED, 12.))
}

fn section_title(title: &str, count: usize) -> Div {
    div()
        .h(px(48.))
        .px_4()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            label(SharedString::from(title.to_owned()), TEXT, 13.)
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(label(count.to_string(), MUTED, 11.))
}

fn meta(text: impl Into<SharedString>) -> Div {
    label(text, MUTED, 11.)
}

fn column(width: f32, id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(rgb(SIDEBAR))
        .border_r_1()
        .border_color(rgb(BORDER))
}

fn setting_section(title: &str, description: &str, content: Div) -> Div {
    div()
        .py_6()
        .border_b_1()
        .border_color(rgb(BORDER))
        .flex()
        .gap_8()
        .child(
            div()
                .w(px(224.))
                .flex_shrink_0()
                .child(
                    label(SharedString::from(title.to_owned()), TEXT, 14.)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(meta(SharedString::from(description.to_owned())).mt_2()),
        )
        .child(content.flex_1().min_w_0())
}

impl Manager {
    pub(super) fn navigation(&self, cx: &Context<Self>) -> Div {
        let mut navigation = div()
            .w(px(164.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(div().h(px(88.)).px_4().flex().items_center().child(logo()))
            .child(
                label("WORKSPACE", MUTED, 9.)
                    .px_4()
                    .mb_2()
                    .font_weight(FontWeight::SEMIBOLD),
            );
        for (page, id, name, glyph) in [
            (Page::ModManager, "nav-mods", "Mod manager", "mods.svg"),
            (Page::Settings, "nav-settings", "Settings", "settings.svg"),
        ] {
            let selected = self.page == page;
            navigation = navigation.child(
                div()
                    .id(id)
                    .mx_2()
                    .mb_1()
                    .h(px(38.))
                    .px_3()
                    .rounded_md()
                    .flex()
                    .items_center()
                    .gap_3()
                    .cursor_pointer()
                    .bg(rgb(if selected { ACCENT_BG } else { SIDEBAR }))
                    .hover(|style| style.bg(rgb(if selected { ACCENT_BG } else { SURFACE })))
                    .child(
                        svg()
                            .path(glyph)
                            .size(px(16.))
                            .text_color(color(if selected { ACCENT_TEXT } else { MUTED })),
                    )
                    .child(
                        label(name, if selected { TEXT } else { MUTED }, 12.)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    })),
            );
        }
        navigation.child(div().flex_1()).child(
            div()
                .px_4()
                .py_4()
                .border_t_1()
                .border_color(rgb(BORDER))
                .child(meta("SAVEGAME TOOLBOX").text_size(px(9.)))
                .child(
                    div()
                        .mt_1()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(meta(format!("Version {}", env!("CARGO_PKG_VERSION"))))
                        .child(div().size(px(5.)).rounded_full().bg(rgb(ACCENT))),
                ),
        )
    }

    fn runs_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
        let groups = library::groups(&self.discovery.saves);
        let mut list = div().id("runs-list").flex_1().min_h_0().overflow_y_scroll();
        for group in &groups {
            let selected = self.selected_run.as_ref() == Some(&group.id);
            let id = group.id.clone();
            let path = group.latest.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("run-{id}")))
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .border_l_2()
                    .border_color(rgb(if selected { ACCENT } else { BORDER }))
                    .bg(rgb(if selected { ACCENT_BG } else { SIDEBAR }))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(if selected { ACCENT_BG } else { SURFACE })))
                    .child(label(group.name.clone(), TEXT, 12.).font_weight(FontWeight::SEMIBOLD))
                    .child(meta(group.scenario.clone()).mt_1())
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .gap_2()
                            .mt_2()
                            .child(meta(group.site.clone()))
                            .child(meta(format!("{} saves", group.count))),
                    )
                    .child(
                        label(
                            money(group.cash),
                            if selected { ACCENT_TEXT } else { MUTED },
                            11.,
                        )
                        .mt_1(),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
            );
        }
        if groups.is_empty() {
            list = list.child(meta("No Uptime saves found.").p_4());
        }
        column(208., "runs-panel")
            .child(section_title("Runs", groups.len()))
            .child(list)
            .child(
                div().p_3().border_t_1().border_color(rgb(BORDER)).child(
                    button(
                        "refresh-library",
                        if self.busy {
                            "Refreshing…"
                        } else {
                            "Refresh library"
                        },
                        false,
                        !self.busy,
                    )
                    .w_full()
                    .h(px(30.))
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                ),
            )
    }

    fn snapshots_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
        let entries: Vec<_> = self
            .discovery
            .saves
            .iter()
            .filter(|entry| self.selected_run.as_ref() == Some(&entry.thread_id))
            .take(4096)
            .collect();
        let mut list = div()
            .id("snapshots-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        for (index, entry) in entries.iter().enumerate() {
            let selected = self.selected_save.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("snapshot-{index}")))
                    .p_3()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(if selected { ACCENT_BG } else { SIDEBAR }))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(if selected { ACCENT_BG } else { SURFACE })))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .gap_2()
                            .items_center()
                            .child(
                                label(
                                    save_name(entry),
                                    if selected { ACCENT_TEXT } else { TEXT },
                                    12.,
                                )
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0(),
                            )
                            .child(badge(library::snapshot_kind(entry), false).text_size(px(8.))),
                    )
                    .child(
                        meta(format!("{}  ·  Day {}", entry.site, entry.day.unwrap_or(1))).mt_2(),
                    )
                    .child(label(money(entry.cash), TEXT, 12.).mt_1())
                    .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
            );
        }
        if entries.is_empty() {
            list = list.child(meta("Select a run to view its saves.").p_4());
        }
        column(228., "snapshots-panel")
            .child(section_title("Save snapshots", entries.len()))
            .child(list)
            .child(
                div()
                    .p_3()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(meta("Originals are preserved.").text_size(px(10.))),
            )
    }

    fn snapshot_header(&self) -> Div {
        let entry = self
            .selected_save
            .as_ref()
            .and_then(|path| self.discovery.saves.iter().find(|e| &e.path == path));
        let mut header = div()
            .px_5()
            .py_4()
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(BORDER));
        if let Some(entry) = entry {
            let cash = self
                .loaded
                .as_ref()
                .and_then(|s| s.summary["cash"].as_str())
                .and_then(|value| value.parse::<f64>().ok())
                .map(|value| value / 100_000_000.)
                .or(entry.cash);
            header = header
                .child(meta(format!("MOD MANAGER  /  {}", entry.thread_name)).text_size(px(10.)))
                .child(
                    div()
                        .mt_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(label(save_name(entry), TEXT, 20.).font_weight(FontWeight::SEMIBOLD))
                        .child(badge(library::snapshot_kind(entry), false)),
                )
                .child(
                    div()
                        .mt_2()
                        .flex()
                        .gap_4()
                        .items_center()
                        .child(meta(entry.scenario.clone()))
                        .child(meta(format!("Map: {}", entry.site)))
                        .child(meta(format!("Day {}", entry.day.unwrap_or(1))))
                        .child(label(money(cash), TEXT, 12.)),
                );
        } else {
            header = header.child(heading(
                "Mod manager",
                "Choose a run and a save snapshot to manage its mod registrations.",
            ));
        }
        header
    }

    fn installed_table(&self, cx: &Context<Self>) -> Div {
        let mut list = div()
            .id("installed-mod-table")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        let old: BTreeSet<_> = self
            .loaded
            .as_ref()
            .map(|save| save.active.iter().map(|p| p.id.as_str()).collect())
            .unwrap_or_default();
        for pack in self.installed.iter().take(1024) {
            let id = pack.manifest.id.clone();
            let existing = old.contains(id.as_str());
            let queued = self.additions.contains(&id);
            let enabled = !self.busy && !existing && pack.blocked.is_none();
            let state = if existing {
                "In save"
            } else if queued {
                "Undo"
            } else {
                "Add"
            };
            let mut action = button(
                SharedString::from(format!("add-{id}")),
                state,
                queued,
                enabled,
            )
            .h(px(27.))
            .px_3()
            .text_size(px(11.));
            if enabled {
                action =
                    action.on_click(cx.listener(move |this, _, _, cx| this.toggle(id.clone(), cx)));
            }
            let note = if let Some(reason) = &pack.blocked {
                reason.clone()
            } else if queued {
                "Pending addition".into()
            } else if pack.manifest.content.iter().any(|c| c == "scenarios") {
                "Hardware only; current scenario unchanged".into()
            } else {
                "Hardware content".into()
            };
            list = list.child(
                div()
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(if queued { ACCENT_BG } else { BG }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        label(pretty_id(&pack.manifest.id), TEXT, 12.)
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        meta(format!(
                                            "{}  ·  {}",
                                            pack.manifest.id, pack.manifest.version
                                        ))
                                        .text_size(px(10.))
                                        .mt_1(),
                                    ),
                            )
                            .child(action),
                    )
                    .child(label(note, if queued { ACCENT_TEXT } else { MUTED }, 10.).mt_2()),
            );
        }
        if self.installed.is_empty() {
            list = list.child(
                meta(if self.busy {
                    "Reading installed mods…"
                } else {
                    "No mods found. Check Settings."
                })
                .p_4(),
            );
        }
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_md()
            .overflow_hidden()
            .child(section_title("Installed mods", self.installed.len()))
            .child(
                meta("Select content to add to this snapshot.")
                    .px_4()
                    .py_2()
                    .text_size(px(10.))
                    .border_b_1()
                    .border_color(rgb(BORDER)),
            )
            .child(list)
    }

    fn registered_table(&self, cx: &Context<Self>) -> Div {
        let old = self
            .loaded
            .as_ref()
            .map(|s| s.active.as_slice())
            .unwrap_or_default();
        let mut list = div()
            .id("registered-mod-table")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        for pack in old.iter().take(256) {
            let removing = self.removals.contains(&pack.id);
            let id = pack.id.clone();
            let reason = self.removal_blocks.get(&pack.id);
            let allowed = !self.busy
                && reason.is_none()
                && self.installed.iter().any(|p| p.manifest.id == pack.id);
            let mut action = button(
                SharedString::from(format!("remove-{id}")),
                if removing { "Undo" } else { "Remove" },
                false,
                allowed,
            )
            .h(px(27.))
            .px_3()
            .text_size(px(11.));
            if allowed {
                action = action.on_click(
                    cx.listener(move |this, _, _, cx| this.toggle_remove(id.clone(), cx)),
                );
            }
            let note = if removing {
                "Pending removal"
            } else if reason.is_some_and(|s| s.contains("still in use")) {
                "Hardware in use — remove equipment in Uptime first"
            } else if reason.is_some() {
                "Required or unsupported content; registration preserved"
            } else {
                "Unused hardware pack — eligible for removal"
            };
            list = list.child(
                div()
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(if removing { 0x290404 } else { BG }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        label(pretty_id(&pack.id), TEXT, 12.)
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        meta(format!("{}  ·  {}", pack.id, pack.version))
                                            .text_size(px(10.))
                                            .mt_1(),
                                    ),
                            )
                            .child(action),
                    )
                    .child(label(note, if removing { 0xF59290 } else { MUTED }, 10.).mt_2()),
            );
        }
        for id in self.additions.iter().take(128) {
            let id = id.clone();
            list = list.child(
                div()
                    .px_4()
                    .py_3()
                    .bg(rgb(ACCENT_BG))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                label(pretty_id(&id), TEXT, 12.).font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                button(
                                    SharedString::from(format!("cancel-add-{id}")),
                                    "Undo",
                                    false,
                                    !self.busy,
                                )
                                .h(px(27.))
                                .px_3()
                                .text_size(px(11.))
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.toggle(id.clone(), cx)),
                                ),
                            ),
                    )
                    .child(label("Pending addition", ACCENT_TEXT, 10.).mt_2()),
            );
        }
        if old.is_empty() && self.additions.is_empty() {
            list = list.child(meta("No mod registrations in this snapshot.").p_4());
        }
        let count = old.len() + self.additions.len() - self.removals.len();
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_md()
            .overflow_hidden()
            .child(section_title("In this save", count))
            .child(
                meta("Changes apply to a new variant only.")
                    .px_4()
                    .py_2()
                    .text_size(px(10.))
                    .border_b_1()
                    .border_color(rgb(BORDER)),
            )
            .child(list)
    }

    fn changes_footer(&self, cx: &Context<Self>) -> Div {
        let changed = !self.additions.is_empty() || !self.removals.is_empty();
        div()
            .px_5()
            .py_3()
            .flex_shrink_0()
            .border_t_1()
            .border_color(rgb(BORDER))
            .bg(rgb(SIDEBAR))
            .child(
                label(
                    self.status.clone(),
                    if self.error {
                        0xF59290
                    } else if self.plan.is_some() {
                        0x5BEBA3
                    } else {
                        MUTED
                    },
                    11.,
                )
                .max_h(px(48.))
                .overflow_hidden(),
            )
            .child(
                div()
                    .mt_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                label(
                                    format!(
                                        "{} additions  ·  {} removals",
                                        self.additions.len(),
                                        self.removals.len()
                                    ),
                                    TEXT,
                                    12.,
                                )
                                .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                meta("Automatic variant + verified backup")
                                    .mt_1()
                                    .text_size(px(10.)),
                            ),
                    )
                    .child(
                        button(
                            "review-changes",
                            if self.busy {
                                "Working…"
                            } else {
                                "Review changes"
                            },
                            false,
                            !self.busy && changed,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.preview(cx))),
                    )
                    .child(
                        button(
                            "create-variant",
                            "Create modded variant",
                            true,
                            !self.busy && self.plan.is_some(),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.save_variant(cx))),
                    ),
            )
    }

    pub(super) fn mod_manager_page(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.runs_panel(cx))
            .child(self.snapshots_panel(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .h_full()
                    .child(self.snapshot_header())
                    .child(
                        div()
                            .p_4()
                            .flex()
                            .gap_4()
                            .flex_1()
                            .min_h_0()
                            .child(self.installed_table(cx))
                            .child(self.registered_table(cx)),
                    )
                    .child(self.changes_footer(cx)),
            )
    }

    pub(super) fn settings_page(&self, cx: &Context<Self>) -> Div {
        let game = self
            .discovery
            .game
            .as_ref()
            .map_or_else(|| "Not detected".into(), |p| p.display().to_string());
        let mut locations = div().flex().flex_col().gap_2();
        for (index, path) in self.discovery.mods.iter().enumerate().take(16) {
            let path = path.clone();
            locations = locations.child(
                div()
                    .p_3()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .rounded_md()
                    .child(label(path.display().to_string(), TEXT, 12.).font_family("Consolas"))
                    .child(
                        button(
                            SharedString::from(format!("use-root-{index}")),
                            "Use this location only",
                            false,
                            !self.busy,
                        )
                        .mt_3()
                        .h(px(29.))
                        .text_size(px(11.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.busy {
                                return;
                            }
                            this.discovery.mods = vec![path.clone()];
                            if let Some(path) = this.selected_save.clone() {
                                this.select(path, cx);
                            }
                            cx.notify();
                        })),
                    ),
            );
        }
        let folder = self.discovery.saves_dir.display().to_string();
        let content = div().w_full().max_w(px(1060.)).px_8().py_6()
            .child(setting_section("Uptime installation", "The bundled SDK validates selected packages before a variant can be created.",
                div().child(label(game, TEXT, 12.).font_family("Consolas"))
                    .child(button("browse-game", "Choose Uptime installation", false, !self.busy).mt_3()
                        .on_click(cx.listener(|this, _, _, cx| { if !this.busy { this.choose_folder(true, cx); } })))))
            .child(setting_section("Mod search locations", "Local packages and Steam Workshop downloads are discovered automatically.",
                div().child(locations).child(button("browse-mods", "Add search location", false, !self.busy).mt_3()
                    .on_click(cx.listener(|this, _, _, cx| { if !this.busy { this.choose_folder(false, cx); } })))))
            .child(setting_section("Save library", "Runs and snapshot titles are read from Uptime metadata. No file selection is required.",
                div().child(label(folder, TEXT, 12.).font_family("Consolas"))
                    .child(meta(format!("{} snapshots discovered", self.discovery.saves.len())).mt_2())
                    .child(button("detect-settings", "Refresh automatic detection", false, !self.busy).mt_3()
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))))))
            .child(setting_section("Output and protection", "Original saves and global mod activation are never overwritten.",
                div().child(label("New variants are saved beside the selected original.", TEXT, 12.))
                    .child(meta("Every write includes a source backup and receipt. Used content and dependencies block unsafe removal.").mt_2())))
            .child(setting_section("Application", "NORYX Savegame Toolbox", div()
                .child(label(format!("Version {} · Windows x64 · GPUI", env!("CARGO_PKG_VERSION")), TEXT, 12.))
                .child(meta("Native Windows caption and embedded NORYX icon.").mt_2())));
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_8()
                    .py_6()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(meta("WORKSPACE / SETTINGS").text_size(px(10.)))
                    .child(
                        heading(
                            "Settings",
                            "Manage detection, package locations and output behavior.",
                        )
                        .mt_3(),
                    ),
            )
            .child(
                div()
                    .id("settings-page-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(content),
            )
    }
}
