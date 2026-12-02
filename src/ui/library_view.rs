use super::views::{column, meta, section_title};
use super::*;
use crate::library::{self, RunGroup};

impl Manager {
    fn save_pill(&self, entry: &SaveEntry, index: usize, cx: &Context<Self>) -> Stateful<Div> {
        let selected = self.selected_save.as_ref() == Some(&entry.path);
        let path = entry.path.clone();
        div()
            .id(SharedString::from(format!("save-pill-{index}")))
            .mx_3()
            .mb_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(rgb(if selected { ACCENT } else { BORDER }))
            .bg(rgb(if selected { ACCENT_BG } else { SURFACE }))
            .cursor_pointer()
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
                    .child(badge(library::snapshot_kind(entry), selected).text_size(px(8.))),
            )
            .child(meta(entry.scenario.clone()).mt_2().text_size(px(10.)))
            .child(
                div()
                    .mt_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        meta(format!("{} · Day {}", entry.site, entry.day.unwrap_or(1)))
                            .text_size(px(10.)),
                    )
                    .child(label(money(entry.cash), TEXT, 11.).font_weight(FontWeight::MEDIUM)),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx)))
    }

    fn run_heading(&self, group: &RunGroup, cx: &Context<Self>) -> Stateful<Div> {
        let collapsed = self.collapsed_runs.contains(&group.id);
        let id = group.id.clone();
        let latest = group.latest.clone();
        div()
            .id(SharedString::from(format!("run-heading-{id}")))
            .mx_3()
            .mt_2()
            .mb_2()
            .px_2()
            .py_2()
            .rounded_md()
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .hover(|style| style.bg(rgb(SURFACE)))
            .child(
                label(if collapsed { "›" } else { "⌄" }, MUTED, 15.)
                    .w(px(10.))
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(label(group.name.clone(), TEXT, 12.).font_weight(FontWeight::SEMIBOLD))
                    .when(collapsed && group.name != group.scenario, |row| {
                        row.child(meta(group.scenario.clone()).mt_1().text_size(px(10.)))
                    })
                    .when(collapsed, |row| {
                        row.child(
                            meta(format!("{} · {}", group.site, money(group.cash)))
                                .mt_1()
                                .text_size(px(10.)),
                        )
                    }),
            )
            .child(badge(group.count.to_string(), false).text_size(px(9.)))
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.is_busy() {
                    return;
                }
                if this.collapsed_runs.remove(&id) {
                    this.select(latest.clone(), cx);
                } else {
                    this.collapsed_runs.insert(id.clone());
                }
                cx.notify();
            }))
    }

    pub(super) fn save_library(&self, cx: &Context<Self>) -> Stateful<Div> {
        let groups = library::groups(&self.discovery.saves);
        let mut list = div()
            .id("save-library-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py_2();
        for group in &groups {
            list = list.child(self.run_heading(group, cx));
            if self.collapsed_runs.contains(&group.id) {
                continue;
            }
            for (index, entry) in self
                .discovery
                .saves
                .iter()
                .enumerate()
                .take(4096)
                .filter(|(_, entry)| entry.thread_id == group.id)
            {
                list = list.child(self.save_pill(entry, index, cx));
            }
        }
        if groups.is_empty() {
            list = list.child(meta("No Uptime saves found. Refresh or check Settings.").p_4());
        }
        column(300., "save-library")
            .child(section_title("Save library", self.discovery.saves.len()))
            .child(
                meta(format!("{} runs · grouped by thread", groups.len()))
                    .px_4()
                    .py_2()
                    .text_size(px(10.)),
            )
            .child(list)
            .child(
                div()
                    .p_3()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(
                        button("refresh-library", "Refresh library", false, !self.is_busy())
                            .w_full()
                            .h(px(30.))
                            .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                    )
                    .child(
                        meta("Original saves stay untouched")
                            .mt_2()
                            .text_size(px(10.)),
                    ),
            )
    }
}
