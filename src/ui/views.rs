use super::*;
use crate::library;

pub(super) fn heading(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(label(title, TEXT, 20.).font_weight(FontWeight::SEMIBOLD))
        .child(label(subtitle, MUTED, 12.))
}

pub(super) fn section_title(title: &str, count: usize) -> Div {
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

pub(super) fn meta(text: impl Into<SharedString>) -> Div {
    label(text, MUTED, 11.)
}

pub(super) fn column(width: f32, id: &'static str) -> Stateful<Div> {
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

impl Manager {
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
                        button(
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
        let mut menu = div()
            .h(px(48.))
            .w_full()
            .flex_shrink_0()
            .px_4()
            .flex()
            .items_center()
            .gap_1()
            .border_b_1()
            .border_color(rgb(BORDER))
            .bg(rgb(BG));
        for (page, id, name, icon) in [
            (Page::ModManager, "menu-mods", "Mod manager", "mods.svg"),
            (Page::Settings, "menu-settings", "Settings", "settings.svg"),
            (Page::Sandbox, "menu-sandbox", "New sandbox", "mods.svg"),
        ] {
            let selected = self.page == page;
            menu = menu.child(
                div()
                    .id(id)
                    .h(px(32.))
                    .px_3()
                    .rounded_md()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .bg(rgb(if selected { SURFACE } else { BG }))
                    .hover(|style| style.bg(rgb(SURFACE)))
                    .child(
                        svg()
                            .path(icon)
                            .size(px(14.))
                            .text_color(color(if selected { ACCENT_TEXT } else { MUTED })),
                    )
                    .child(
                        label(name, if selected { TEXT } else { MUTED }, 12.)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.is_busy() {
                            this.page = page;
                            if page == Page::Sandbox && !this.creator.is_loaded() {
                                this.load_sandbox_options(cx);
                            }
                            cx.notify();
                        }
                    })),
            );
        }
        menu.child(div().flex_1()).child(
            meta(format!(
                "Local workspace  ·  v{}",
                env!("CARGO_PKG_VERSION")
            ))
            .text_size(px(10.)),
        )
    }

    fn selection_placeholder(&self) -> Div {
        div()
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
                    .text_color(color(MUTED)),
            )
            .child(
                label(
                    if self.selected_run.is_some() {
                        "Choose a snapshot"
                    } else {
                        "Choose a saved group"
                    },
                    TEXT,
                    20.,
                )
                .font_weight(FontWeight::SEMIBOLD),
            )
            .child(meta(if self.selected_run.is_some() {
                "Its installed and registered mods will appear here."
            } else {
                "Select a group to view its saved snapshots."
            }))
    }

    pub(super) fn mod_manager_page(&self, cx: &Context<Self>) -> Div {
        let mut workspace = div()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.groups_panel(cx));
        if self.selected_run.is_some() {
            workspace = workspace.child(self.snapshots_panel(cx));
        }
        if self.selected_save.is_none() {
            return workspace.child(self.selection_placeholder());
        }
        workspace.child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .h_full()
                .child(self.snapshot_header())
                .child(
                    div()
                        .p_5()
                        .flex()
                        .gap_5()
                        .flex_1()
                        .min_h_0()
                        .child(self.installed_cards(cx))
                        .child(self.registered_cards(cx)),
                )
                .child(self.changes_footer(cx)),
        )
    }
}
