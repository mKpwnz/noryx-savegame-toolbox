use super::*;
use crate::library;

impl Manager {
    fn select_group(&mut self, id: String, cx: &mut Context<Self>) {
        if self.is_busy() || self.selected_run.as_ref() == Some(&id) {
            return;
        }
        self.selected_run = Some(id);
        self.selected_save = None;
        self.loaded = None;
        self.installed.clear();
        self.additions.clear();
        self.removals.clear();
        self.removal_blocks.clear();
        self.plan = None;
        self.status = "Choose a snapshot from this savegame.".into();
        self.error = false;
        cx.notify();
    }

    pub(super) fn groups_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
        let ui = self.ui;
        let groups = library::groups(&self.discovery.saves);
        let mut list = div()
            .id("groups-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_2();
        for group in &groups {
            let id = group.id.clone();
            let selected = self.selected_run.as_ref() == Some(&id);
            list = list.child(
                div()
                    .id(SharedString::from(format!("group-{id}")))
                    .p_3()
                    .mb_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(ui.rgb(if selected { ACCENT_BG } else { BG }))
                    .hover(|style| style.bg(ui.rgb(SURFACE)))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                ui.label(
                                    group.name.clone(),
                                    if selected { ACCENT_TEXT } else { TEXT },
                                    12.,
                                )
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0(),
                            )
                            .child(ui.meta(group.count.to_string())),
                    )
                    .child(
                        ui.meta(format!("{} · {}", group.scenario, group.site))
                            .mt_2()
                            .text_size(px(12.)),
                    )
                    .child(ui.meta(money(group.cash)).mt_1().text_size(px(12.)))
                    .on_click(cx.listener(move |this, _, _, cx| this.select_group(id.clone(), cx))),
            );
        }
        if groups.is_empty() {
            list = list.child(ui.meta("No savegames found.").p_3());
        }
        ui.column(self.savegames_width, "groups-panel")
            .bg(ui.rgb(BG))
            .child(ui.section_title("Savegames", groups.len()))
            .child(list)
            .child(
                div().p_3().border_t_1().border_color(ui.rgb(BORDER)).child(
                    ui.button("refresh-library", "Refresh", false, !self.is_busy())
                        .w_full()
                        .h(px(30.))
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                ),
            )
    }

    pub(super) fn snapshots_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
        let ui = self.ui;
        let entries: Vec<_> = self
            .discovery
            .saves
            .iter()
            .enumerate()
            .take(4096)
            .filter(|(_, entry)| self.selected_run.as_ref() == Some(&entry.thread_id))
            .collect();
        let mut list = div()
            .id("snapshots-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_2();
        for (index, entry) in &entries {
            let selected = self.selected_save.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("snapshot-{index}")))
                    .p_3()
                    .mb_2()
                    .rounded_lg()
                    .cursor_pointer()
                    .bg(ui.rgb(if selected { ACCENT_BG } else { SURFACE }))
                    .hover(|style| style.bg(ui.rgb(if selected { ACCENT_BG } else { 0x26272F })))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                ui.label(
                                    save_name(entry),
                                    if selected { ACCENT_TEXT } else { TEXT },
                                    12.,
                                )
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0(),
                            )
                            .child(
                                ui.badge(library::snapshot_kind(entry), selected)
                                    .text_size(px(10.)),
                            ),
                    )
                    .child(ui.meta(entry.scenario.clone()).mt_2().text_size(px(12.)))
                    .child(
                        ui.meta(format!("{} · Day {}", entry.site, entry.day.unwrap_or(1)))
                            .mt_1()
                            .text_size(px(12.)),
                    )
                    .child(ui.label(money(entry.cash), TEXT, 12.).mt_2())
                    .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
            );
        }
        ui.column(self.snapshots_width, "snapshots-panel")
            .bg(ui.rgb(BG))
            .child(ui.section_title("Snapshots", entries.len()))
            .child(list)
            .child(
                ui.meta("Select a snapshot to manage its mods")
                    .p_3()
                    .text_size(px(12.)),
            )
    }
}
