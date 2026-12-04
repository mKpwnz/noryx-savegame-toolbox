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
        let groups =
            library::filter_groups(library::groups(&self.discovery.saves), &self.library_query);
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
                ui.entry_card(
                    SharedString::from(format!("group-{id}")),
                    &run_entry(group),
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.select_group(id.clone(), cx))),
            );
        }
        if groups.is_empty() {
            list = list.child(
                ui.meta(if self.library_query.is_empty() {
                    "No savegames found."
                } else {
                    "No matching savegames."
                })
                .p_3(),
            );
        }
        let refresh = ui
            .refresh_button("refresh-library", !self.is_busy())
            .on_click(cx.listener(|this, _, _, cx| this.refresh(cx)));
        ui.column(layout::SIDEBAR_WIDTH, "groups-panel")
            .child(ui.section_title("Savegames", groups.len(), Some(refresh)))
            .child(
                ui.island()
                    .p_2()
                    .flex_shrink_0()
                    .child(self.library_search.clone()),
            )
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
            let card = noryx_ui::EntryCard {
                kind: noryx_ui::EntryKind::Snapshot,
                corner_badge: Some(format!("Day {}", entry.day.unwrap_or(1)).into()),
                title: save_name(entry).into(),
                subtitle: entry.scenario.clone().into(),
                detail: None,
                balance: money(entry.cash).into(),
                badge: library::snapshot_status(
                    library::snapshot_kind(entry),
                    entry.modded,
                    self.mod_status_pending.contains(&entry.path),
                )
                .into(),
                badge_accent: entry.modded == Some(true),
            };
            list = list.child(
                ui.entry_card(
                    SharedString::from(format!("snapshot-{index}")),
                    &card,
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
            );
        }
        ui.column(layout::SIDEBAR_WIDTH, "snapshots-panel")
            .child(self.snapshot_group_summary())
            .child(self.library_back_button(cx))
            .child(
                self.scroller(scrollbars::Area::Snapshots, list, cx)
                    .p_2()
                    .bg(ui.rgb(BG))
                    .rounded(px(8.)),
            )
    }
}

impl Manager {
    fn snapshot_group_summary(&self) -> Div {
        let ui = self.ui;
        let group = library::groups(&self.discovery.saves)
            .into_iter()
            .find(|group| Some(&group.id) == self.selected_run.as_ref());
        ui.island()
            .flex()
            .flex_col()
            .p_3()
            .flex_shrink_0()
            .child(match group {
                Some(group) => ui.run_summary(&group, false),
                None => ui.meta("Savegame details unavailable."),
            })
    }

    fn library_back_button(&self, cx: &Context<Self>) -> Control {
        let ui = self.ui;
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
        div()
            .id("library-back-to-savegames")
            .h(px(32.))
            .w_full()
            .px_3()
            .flex_shrink_0()
            .rounded(px(4.))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .map(|element| motion::background(element, ui.rgb(SIDEBAR), ui.rgb(SURFACE), 0.))
            .child(arrow)
            .child(ui.label("Back to savegames", MUTED, noryx_ui::FONT_META))
            .on_click(cx.listener(|this, _, _, cx| {
                this.leave_savegame(cx);
            }))
    }
}

fn run_entry(group: &library::RunGroup) -> noryx_ui::EntryCard {
    noryx_ui::EntryCard {
        kind: noryx_ui::EntryKind::Savegame,
        corner_badge: None,
        title: group.name.clone().into(),
        subtitle: group.scenario.clone().into(),
        detail: Some(group.site.clone().into()),
        balance: money(group.cash).into(),
        badge: group.count.to_string().into(),
        badge_accent: false,
    }
}
impl Ui {
    fn run_summary(&self, group: &library::RunGroup, selected: bool) -> Div {
        self.entry_summary(&run_entry(group), selected)
    }
}

impl Manager {
    pub(super) fn leave_savegame(&mut self, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        self.selected_run = None;
        self.selected_save = None;
        self.loaded = None;
        self.installed.clear();
        self.additions.clear();
        self.removals.clear();
        self.removal_blocks.clear();
        self.plan = None;
        self.mod_status_generation = self.mod_status_generation.wrapping_add(1);
        self.mod_status_pending.clear();
        self.library_page = layout::LibraryPage::Savegames;
        self.previous_library = None;
        self.library_started = None;
        self.status = "Choose a savegame to view its snapshots.".into();
        self.error = false;
        cx.notify();
    }
}
