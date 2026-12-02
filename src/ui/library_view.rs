use super::views::{column, meta, section_title};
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
        self.status = "Choose a snapshot from this group.".into();
        self.error = false;
        cx.notify();
    }

    pub(super) fn groups_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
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
                    .bg(rgb(if selected { SURFACE } else { BG }))
                    .hover(|style| style.bg(rgb(SURFACE)))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                label(
                                    group.name.clone(),
                                    if selected { ACCENT_TEXT } else { TEXT },
                                    12.,
                                )
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0(),
                            )
                            .child(meta(group.count.to_string())),
                    )
                    .child(
                        meta(format!("{} · {}", group.scenario, group.site))
                            .mt_2()
                            .text_size(px(10.)),
                    )
                    .child(meta(money(group.cash)).mt_1().text_size(px(10.)))
                    .on_click(cx.listener(move |this, _, _, cx| this.select_group(id.clone(), cx))),
            );
        }
        if groups.is_empty() {
            list = list.child(meta("No saved groups found.").p_3());
        }
        column(228., "groups-panel")
            .bg(rgb(BG))
            .child(section_title("Groups", groups.len()))
            .child(list)
            .child(
                div().p_3().border_t_1().border_color(rgb(BORDER)).child(
                    button("refresh-library", "Refresh", false, !self.is_busy())
                        .w_full()
                        .h(px(30.))
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                ),
            )
    }

    pub(super) fn snapshots_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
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
                    .bg(rgb(if selected { ACCENT_BG } else { SURFACE }))
                    .hover(|style| style.bg(rgb(if selected { ACCENT_BG } else { 0x26272F })))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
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
                            .child(
                                badge(library::snapshot_kind(entry), selected).text_size(px(8.)),
                            ),
                    )
                    .child(meta(entry.scenario.clone()).mt_2().text_size(px(10.)))
                    .child(
                        meta(format!("{} · Day {}", entry.site, entry.day.unwrap_or(1)))
                            .mt_1()
                            .text_size(px(10.)),
                    )
                    .child(label(money(entry.cash), TEXT, 12.).mt_2())
                    .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
            );
        }
        column(232., "snapshots-panel")
            .bg(rgb(BG))
            .child(section_title("Snapshots", entries.len()))
            .child(list)
            .child(
                meta("Select a snapshot to manage its mods")
                    .p_3()
                    .text_size(px(10.)),
            )
    }
}
