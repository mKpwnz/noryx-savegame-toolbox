use super::*;

mod timing;
pub(super) use timing::{MINIMUM_DISPLAY, present_activity};

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Discover,
    Options,
    Create,
    Read,
    Review,
    Save,
    Update,
}

impl Operation {
    fn steps(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Update => &[
                ("download", "Download the new version"),
                ("verify", "Verify the download"),
                ("install", "Install and restart"),
            ],
            Self::Discover => &[
                ("discover", "Detect Uptime, mod locations and savegames"),
                ("library", "Read snapshots and group the library"),
            ],
            Self::Read => &[
                ("read", "Read the snapshot and saved registrations"),
                ("scan", "Scan installed mods"),
                (
                    "references",
                    "Check equipment references and removal safety",
                ),
            ],
            Self::Review => &[
                ("read", "Read source save and metadata"),
                ("removals", "Check selected removals"),
                ("validate", "Validate package versions and hashes"),
                ("dependencies", "Check dependencies"),
                ("prepare", "Prepare changes and verify preserved save bytes"),
            ],
            Self::Save => &[
                ("integrity", "Check source and destination"),
                ("revalidate", "Revalidate selected packages"),
                ("backup", "Create and verify the original backup"),
                ("write", "Write the new variant"),
                ("metadata", "Write title, metadata and receipt"),
                ("verify", "Verify the original remains unchanged"),
            ],
            Self::Options => &[
                ("catalog", "Read maps and available line upgrades"),
                ("templates", "Read native starting equipment"),
                ("extra", "Read additional native EDD profiles"),
            ],
            Self::Create => &[
                ("create", "Create a fresh native sandbox"),
                ("configure", "Apply map, cash and EDD profile"),
                ("reload", "Reload and verify through the native game engine"),
                ("publish", "Write the new sandbox and metadata"),
                ("register", "Register the new savegame with an index backup"),
            ],
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Discover => "Refreshing library",
            Self::Options => "Reading sandbox options",
            Self::Create => "Creating empty sandbox",
            Self::Read => "Reading snapshot",
            Self::Review => "Reviewing changes",
            Self::Save => "Creating modded variant",
            Self::Update => "Updating Uptime Tools",
        }
    }
}

impl Manager {
    pub(super) fn begin_activity(
        &mut self,
        operation: Operation,
        cx: &mut Context<Self>,
    ) -> async_channel::Sender<String> {
        self.select.open = None;
        self.operation = Some(operation);
        self.activity_id = self.activity_id.wrapping_add(1);
        self.activity = crate::progress::Checklist::new(operation.steps());
        let serial = self.activity_id;
        let (sender, receiver) = async_channel::bounded::<String>(4096);
        cx.spawn(async move |this, cx| {
            for _ in 0..8192 {
                let Ok(message) = receiver.recv().await else {
                    break;
                };
                let result = this.update(cx, |this, cx| {
                    if this.activity_id != serial || this.operation.is_none() {
                        return false;
                    }
                    this.activity.accept(&message);
                    cx.notify();
                    true
                });
                if !matches!(result, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        sender
    }

    pub(super) fn load_avatars(&mut self, cx: &mut Context<Self>) {
        if !self.avatars_enabled {
            return;
        }
        let Some(cache) = crate::avatars::cache_directory() else {
            return;
        };
        let installed = self.installed.clone();
        let task = cx.background_spawn(async move { crate::avatars::resolve(&installed, &cache) });
        cx.spawn(async move |this, cx| {
            if let Ok(avatars) = task.await {
                drop(this.update(cx, |this, cx| {
                    this.avatars.extend(avatars);
                    cx.notify();
                }));
            }
        })
        .detach();
    }

    fn planned_changes(&self) -> Div {
        let ui = self.ui;
        let mut changes = div().bg(ui.rgb(SURFACE)).rounded(px(4.));
        for id in self.additions.iter().take(5) {
            changes = changes.child(
                ui.label(
                    format!("+ {}", pretty_id(id)),
                    0x5BEBA3,
                    noryx_ui::FONT_SMALL,
                )
                .py_1(),
            );
        }
        for id in self.removals.iter().take(5) {
            changes = changes.child(
                ui.label(
                    format!("− {}", pretty_id(id)),
                    0xF59290,
                    noryx_ui::FONT_SMALL,
                )
                .py_1(),
            );
        }
        if self.additions.len() > 5 || self.removals.len() > 5 {
            changes = changes.child(ui.meta(format!(
                "{} additions · {} removals in total",
                self.additions.len(),
                self.removals.len()
            )));
        }
        changes
    }

    fn activity_summary(&self, operation: Operation) -> Div {
        let ui = self.ui;
        let description = match operation {
            Operation::Update => {
                "Download the latest verified executable, replace this app and restart. Your savegames are preserved."
            }
            Operation::Discover => "Find Uptime, installed mod locations and saved snapshots.",
            Operation::Options => "Read maps, native EDD profiles and compatible line upgrades.",
            Operation::Create => {
                "Create an empty native sandbox with your selected map, EDD and starting cash."
            }
            Operation::Read => {
                "Read the selected snapshot and check installed mods and equipment references."
            }
            Operation::Review => "Validate the planned changes before creating a new variant.",
            Operation::Save => "Create a separate variant, verified backup and migration receipt.",
        };
        let mut summary = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(ui.label("SUMMARY", MUTED, noryx_ui::FONT_SMALL))
            .child(ui.label(description, TEXT, noryx_ui::FONT_META));
        if matches!(
            operation,
            Operation::Read | Operation::Review | Operation::Save
        ) && let Some(entry) = self
            .discovery
            .saves
            .iter()
            .find(|entry| Some(&entry.path) == self.selected_save.as_ref())
        {
            summary = summary
                .child(
                    ui.label(save_name(entry), TEXT, noryx_ui::FONT_BODY)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(ui.meta(format!("{} · {}", entry.thread_name, entry.site)));
        }
        if matches!(operation, Operation::Review | Operation::Save) {
            summary = summary
                .child(ui.label(
                    format!(
                        "{} additions · {} removals",
                        self.additions.len(),
                        self.removals.len()
                    ),
                    TEXT,
                    noryx_ui::FONT_META,
                ))
                .child(self.planned_changes());
        }
        if matches!(operation, Operation::Update)
            && let Some(release) = &self.updater.available
        {
            summary = summary.child(ui.label(
                format!(
                    "Version {} → {}",
                    env!("CARGO_PKG_VERSION"),
                    release.version
                ),
                TEXT,
                noryx_ui::FONT_BODY,
            ));
        }
        summary
    }

    pub(super) fn loading_overlay(
        &self,
        operation: Operation,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let ui = self.ui;
        let summary = div()
            .id("activity-summary-scroll")
            .overflow_y_scroll()
            .p_3()
            .child(self.activity_summary(operation));
        let tasks = div()
            .id("activity-tasks-scroll")
            .overflow_y_scroll()
            .p_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb_2()
                    .child(ui.label("TO DO", MUTED, noryx_ui::FONT_SMALL))
                    .child(
                        ui.meta(format!(
                            "{} / {} complete",
                            self.activity.current,
                            self.activity.steps.len()
                        ))
                        .text_size(px(noryx_ui::FONT_SMALL)),
                    ),
            )
            .child(ui.checklist(&self.activity));
        div()
            .id("loading-overlay")
            .absolute()
            .top(px(HEADER_HEIGHT))
            .left_0()
            .right_0()
            .bottom(px(status_bar::HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000A6))
            .occlude()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(px(1120.))
                    .max_w(relative(0.94))
                    .h(px(600.))
                    .max_h(relative(0.9))
                    .p_4()
                    .rounded(px(8.))
                    .bg(ui.rgb(if ui.dark { 0x242429 } else { BG }))
                    .border_1()
                    .border_color(ui.rgb(BORDER))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .flex_shrink_0()
                            .child(ui.spinner())
                            .child(
                                ui.label(operation.title(), TEXT, 16.)
                                    .font_weight(FontWeight::SEMIBOLD),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .gap_3()
                            .child(
                                div()
                                    .w(relative(0.4))
                                    .flex_shrink_0()
                                    .min_w_0()
                                    .flex()
                                    .child(
                                        self.scroller(scrollbars::Area::Summary, summary, cx)
                                            .rounded(px(4.))
                                            .bg(ui.rgb(SURFACE)),
                                    ),
                            )
                            .child(
                                self.scroller(scrollbars::Area::Tasks, tasks, cx)
                                    .rounded(px(4.))
                                    .bg(ui.rgb(SURFACE)),
                            ),
                    )
                    .child(
                        ui.meta(if matches!(operation, Operation::Update) {
                            "Your savegames stay unchanged · Restarts when ready"
                        } else {
                            "Existing saves preserved · Closes automatically when finished"
                        })
                        .text_size(px(noryx_ui::FONT_SMALL))
                        .flex_shrink_0(),
                    ),
            )
    }
}

impl Ui {
    pub(super) fn checklist(&self, plan: &crate::progress::Checklist) -> Div {
        let ui = *self;
        let mut activity = div().flex().flex_col().gap(px(2.));
        for (index, (_, title)) in plan.steps.iter().enumerate().take(12) {
            let current = index == plan.current;
            let done = index < plan.current;
            activity = activity.child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(ui.rgb(if current { ACCENT_BG } else { SURFACE }))
                    .child(
                        ui.label(
                            if done {
                                "✓"
                            } else if current {
                                "›"
                            } else {
                                "○"
                            },
                            if done {
                                0x5BEBA3
                            } else if current {
                                ACCENT_TEXT
                            } else {
                                MUTED
                            },
                            noryx_ui::FONT_META,
                        )
                        .w(px(16.)),
                    )
                    .child(
                        ui.label(
                            *title,
                            if current { TEXT } else { MUTED },
                            noryx_ui::FONT_META,
                        )
                        .flex_1()
                        .min_w_0(),
                    ),
            );
        }
        activity = activity.child(
            div()
                .mt_2()
                .p_2()
                .rounded(px(4.))
                .bg(ui.rgb(BG))
                .child(ui.label("CURRENT ACTIVITY", MUTED, noryx_ui::FONT_SMALL))
                .child(
                    ui.label(plan.detail.clone(), TEXT, noryx_ui::FONT_META)
                        .mt_1(),
                ),
        );
        activity
    }
}
