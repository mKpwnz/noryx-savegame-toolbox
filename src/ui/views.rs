use super::*;
use crate::library;

impl Manager {
    fn snapshot_header(&self) -> Div {
        let ui = self.ui;
        let entry = self
            .selected_save
            .as_ref()
            .and_then(|path| self.discovery.saves.iter().find(|e| &e.path == path));
        let mut header = ui.island().px_5().py_4().flex_shrink_0();
        if let Some(entry) = entry {
            let cash = self
                .loaded
                .as_ref()
                .and_then(|s| s.summary["cash"].as_str())
                .and_then(|value| value.parse::<f64>().ok())
                .map(|value| value / 100_000_000.)
                .or(entry.cash);
            header = header
                .child(
                    ui.meta(format!("MOD MANAGER  /  {}", entry.thread_name))
                        .text_size(px(10.)),
                )
                .child(
                    div()
                        .mt_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            ui.label(save_name(entry), TEXT, 20.)
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(
                            ui.snapshot_badge(
                                library::snapshot_kind(entry),
                                self.loaded
                                    .as_ref()
                                    .and_then(library::modded_marker)
                                    .or(entry.modded),
                                self.mod_status_pending.contains(&entry.path),
                            ),
                        ),
                )
                .child(
                    div()
                        .mt_2()
                        .flex()
                        .gap_4()
                        .items_center()
                        .child(ui.meta(entry.scenario.clone()))
                        .child(ui.meta(format!("Map: {}", entry.site)))
                        .child(ui.meta(format!("Day {}", entry.day.unwrap_or(1))))
                        .child(ui.label(money(cash), TEXT, 12.)),
                );
        } else {
            header = header.child(ui.heading(
                "Mod manager",
                "Choose a run and a save snapshot to manage its mod registrations.",
            ));
        }
        header
    }

    fn changes_footer(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let changed = !self.additions.is_empty() || !self.removals.is_empty();
        ui.island()
            .px_5()
            .py_3()
            .flex_shrink_0()
            .child(
                ui.label(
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
                                ui.label(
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
                                ui.meta("Automatic variant + verified backup")
                                    .mt_1()
                                    .text_size(px(10.)),
                            ),
                    )
                    .child(
                        ui.button(
                            "review-changes",
                            if self.is_busy() {
                                "Working…"
                            } else {
                                "Review changes"
                            },
                            false,
                            !self.is_busy() && changed,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.preview(cx))),
                    )
                    .child(
                        ui.button(
                            "create-variant",
                            "Create modded variant",
                            true,
                            !self.is_busy() && self.plan.is_some(),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.save_variant(cx))),
                    ),
            )
    }
}
impl Manager {
    pub(super) fn top_menu(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut navigation = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1();
        for (page, id, name, icon) in [
            (Page::ModManager, "menu-mods", "Mod manager", "mods.svg"),
            (Page::Settings, "menu-settings", "Settings", "settings.svg"),
            (Page::Sandbox, "menu-sandbox", "New sandbox", "mods.svg"),
            (
                Page::Components,
                "menu-components",
                "Components",
                "mods.svg",
            ),
        ] {
            let selected = self.page == page;
            navigation = navigation.child(
                div()
                    .id(id)
                    .h(px(34.))
                    .px_3()
                    .rounded_lg()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .bg(ui.rgb(if selected { SURFACE } else { SIDEBAR }))
                    .hover(|style| style.bg(ui.rgb(SURFACE)))
                    .child(
                        svg()
                            .path(icon)
                            .size(px(14.))
                            .text_color(ui.color(if selected { ACCENT_TEXT } else { MUTED })),
                    )
                    .child(
                        ui.label(name, if selected { TEXT } else { MUTED }, 12.)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.is_busy() {
                            return;
                        }
                        this.page = page;
                        if page == Page::Sandbox && !this.creator.is_loaded() {
                            this.load_sandbox_options(cx);
                        }
                        cx.notify();
                    })),
            );
        }
        div()
            .h(px(64.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_2()
            .child(ui.brand(self.savegames_width))
            .when(
                self.page == Page::ModManager && self.selected_run.is_some(),
                |bar| bar.child(div().w(px(self.snapshots_width)).flex_shrink_0()),
            )
            .child(navigation)
    }

    fn selection_placeholder(&self) -> Div {
        let ui = self.ui;
        div()
            .rounded_xl()
            .bg(ui.rgb(BG))
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                svg()
                    .path("mods.svg")
                    .size(px(32.))
                    .text_color(ui.color(MUTED)),
            )
            .child(
                ui.label(
                    if self.selected_run.is_some() {
                        "Choose a snapshot"
                    } else {
                        "Choose a savegame"
                    },
                    TEXT,
                    20.,
                )
                .font_weight(FontWeight::SEMIBOLD),
            )
            .child(ui.meta(if self.selected_run.is_some() {
                "Its installed and registered mods will appear here."
            } else {
                "Select a savegame to view its snapshots."
            }))
    }

    pub(super) fn mod_manager_page(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut workspace = div()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.groups_panel(cx))
            .child(self.divider(layout::Sidebar::Savegames, cx));
        if self.selected_run.is_some() {
            workspace = workspace
                .child(self.snapshots_panel(cx))
                .child(self.divider(layout::Sidebar::Snapshots, cx));
        }
        if self.selected_save.is_none() {
            return workspace.child(self.selection_placeholder());
        }
        workspace.child(
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_2()
                .child(self.snapshot_header())
                .child(
                    ui.island()
                        .p_4()
                        .flex()
                        .gap_4()
                        .flex_1()
                        .min_h_0()
                        .child(self.installed_cards(cx))
                        .child(self.registered_cards(cx)),
                )
                .child(self.changes_footer(cx)),
        )
    }
}

impl Ui {
    pub(super) fn heading(
        &self,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Div {
        let ui = *self;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(ui.label(title, TEXT, 20.).font_weight(FontWeight::SEMIBOLD))
            .child(ui.label(subtitle, MUTED, 12.))
    }
    pub(super) fn section_title(
        &self,
        title: &str,
        count: usize,
        action: Option<Stateful<Div>>,
    ) -> Div {
        let ui = *self;
        div()
            .h(px(48.))
            .px_4()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(ui.rgb(BORDER))
            .child(
                ui.label(SharedString::from(title.to_owned()), TEXT, 13.)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(ui.label(count.to_string(), MUTED, 11.))
                    .children(action),
            )
    }
    pub(super) fn meta(&self, text: impl Into<SharedString>) -> Div {
        let ui = *self;
        ui.label(text, MUTED, 12.)
    }
    pub(super) fn column(&self, width: f32, id: &'static str) -> Stateful<Div> {
        let ui = *self;
        div()
            .id(id)
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(ui.rgb(BG))
            .rounded_xl()
            .overflow_hidden()
    }
}
