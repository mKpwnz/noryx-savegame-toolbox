use super::*;
use crate::library;

impl Manager {
    fn select_group(&mut self, id: String, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        if self.selected_run.as_ref() == Some(&id) {
            self.browse_library(layout::LibraryPage::Snapshots, cx);
            cx.notify();
            return;
        }
        self.selected_run = Some(id);
        self.browse_library(layout::LibraryPage::Snapshots, cx);
        self.selected_save = None;
        self.loaded = None;
        self.installed.clear();
        self.additions.clear();
        self.removals.clear();
        self.removal_blocks.clear();
        self.plan = None;
        self.status = "Choose a snapshot from this savegame.".into();
        self.error = false;
        self.inspect_snapshot_status(cx);
        cx.notify();
    }

    fn inspect_snapshot_status(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<_> = self
            .discovery
            .saves
            .iter()
            .take(4096)
            .filter(|entry| {
                Some(&entry.thread_id) == self.selected_run.as_ref()
                    && entry.modded.is_none()
                    && !self.mod_status_pending.contains(&entry.path)
            })
            .map(|entry| (entry.path.clone(), entry.modified_secs))
            .collect();
        if paths.is_empty() {
            return;
        }
        self.mod_status_pending
            .extend(paths.iter().map(|(path, _)| path.clone()));
        let generation = self.mod_status_generation;
        let task = cx.background_spawn(async move {
            paths
                .into_iter()
                .map(|(path, modified)| {
                    let status = library::saved_modded(&path);
                    (path, modified, status)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let results = task.await;
            drop(this.update(cx, |this, cx| {
                if this.mod_status_generation != generation {
                    return;
                }
                for (path, modified, status) in results.into_iter().take(4096) {
                    this.mod_status_pending.remove(&path);
                    if let Some(entry) = this
                        .discovery
                        .saves
                        .iter_mut()
                        .find(|entry| entry.path == path && entry.modified_secs == modified)
                    {
                        entry.modded = status;
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }

    pub(super) fn groups_panel(&self, cx: &Context<Self>) -> Stateful<Div> {
        let ui = self.ui;
        let groups = library::groups(&self.discovery.saves);
        let mut list = div()
            .id("groups-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        for group in &groups {
            let id = group.id.clone();
            let selected = self.selected_run.as_ref() == Some(&id);
            list = list.child(
                ui.selection(SharedString::from(format!("group-{id}")), selected)
                    .p_3()
                    .flex_shrink_0()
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
                            .child(ui.badge(group.count.to_string(), false)),
                    )
                    .child(
                        ui.meta(format!("{} · {}", group.scenario, group.site))
                            .mt_2(),
                    )
                    .child(ui.meta(money(group.cash)).mt_1())
                    .on_click(cx.listener(move |this, _, _, cx| this.select_group(id.clone(), cx))),
            );
        }
        if groups.is_empty() {
            list = list.child(ui.meta("No savegames found.").p_3());
        }
        let refresh = ui
            .refresh_button("refresh-library", !self.is_busy())
            .on_click(cx.listener(|this, _, _, cx| this.refresh(cx)));
        ui.column(layout::SIDEBAR_WIDTH, "groups-panel")
            .child(ui.section_title("Savegames", groups.len(), Some(refresh)))
            .child(
                self.scroller(scrollbars::Area::Groups, list, cx)
                    .p_2()
                    .bg(ui.rgb(BG))
                    .rounded(px(8.)),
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
            .flex()
            .flex_col()
            .gap_2();
        for (index, entry) in &entries {
            let selected = self.selected_save.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            list = list.child(
                ui.selection(SharedString::from(format!("snapshot-{index}")), selected)
                    .p_3()
                    .flex_shrink_0()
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
                            .child(ui.snapshot_badge(
                                library::snapshot_kind(entry),
                                entry.modded,
                                self.mod_status_pending.contains(&entry.path),
                            )),
                    )
                    .child(ui.meta(entry.scenario.clone()).mt_2())
                    .child(
                        ui.meta(format!("{} · Day {}", entry.site, entry.day.unwrap_or(1)))
                            .mt_1(),
                    )
                    .child(ui.label(money(entry.cash), TEXT, 12.).mt_2())
                    .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
            );
        }
        ui.column(layout::SIDEBAR_WIDTH, "snapshots-panel")
            .child(self.snapshots_navigation(entries.len(), cx))
            .child(
                self.scroller(scrollbars::Area::Snapshots, list, cx)
                    .p_2()
                    .bg(ui.rgb(BG))
                    .rounded(px(8.)),
            )
    }
}

impl Manager {
    fn snapshots_navigation(&self, count: usize, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let selected = self
            .discovery
            .saves
            .iter()
            .take(4096)
            .find(|entry| Some(&entry.thread_id) == self.selected_run.as_ref())
            .map(|entry| entry.thread_name.clone())
            .unwrap_or_default();
        let arrow = svg()
            .path("chevron-down.svg")
            .size(px(16.))
            .text_color(ui.rgb(MUTED))
            .with_animation(
                SharedString::from(format!("library-back-arrow-{}", self.library_transition)),
                Animation::new(std::time::Duration::from_millis(160)).with_easing(ease_in_out),
                |arrow, phase| {
                    arrow.with_transformation(Transformation::rotate(percentage(
                        0.125 + phase * 0.125,
                    )))
                },
            );
        ui.island()
            .p_2()
            .flex_shrink_0()
            .child(
                div()
                    .id("library-back-to-savegames")
                    .h(px(32.))
                    .w_full()
                    .px_2()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|style| style.bg(ui.rgb(SURFACE)))
                    .child(arrow)
                    .child(ui.label("Back to savegames", MUTED, 12.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.browse_library(layout::LibraryPage::Savegames, cx);
                    })),
            )
            .child(
                div()
                    .px_2()
                    .pt_2()
                    .pb_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                ui.label("Snapshots", TEXT, 13.)
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(ui.label(count.to_string(), MUTED, 11.)),
                    )
                    .child(ui.meta(selected).mt_1().truncate()),
            )
    }
}
