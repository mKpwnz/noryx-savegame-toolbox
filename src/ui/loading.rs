use super::*;
use std::time::Duration;

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Discover,
    Options,
    Create,
    Read,
    Review,
    Save,
}

impl Operation {
    fn steps(self) -> &'static [(&'static str, &'static str)] {
        match self {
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
        }
    }
}

impl Manager {
    pub(super) fn begin_activity(
        &mut self,
        operation: Operation,
        cx: &mut Context<Self>,
    ) -> async_channel::Sender<String> {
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
        let mut changes = div().mt_4().p_3().bg(ui.rgb(BG)).rounded_lg();
        for id in self.additions.iter().take(5) {
            changes = changes.child(
                ui.label(format!("+ {}", pretty_id(id)), 0x5BEBA3, 11.)
                    .py_1(),
            );
        }
        for id in self.removals.iter().take(5) {
            changes = changes.child(
                ui.label(format!("− {}", pretty_id(id)), 0xF59290, 11.)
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

    pub(super) fn loading_overlay(&self, operation: Operation) -> Stateful<Div> {
        let ui = self.ui;
        let spinner = ui.spinner();
        let activity = ui.checklist(&self.activity);
        div()
            .id("loading-overlay")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000A6))
            .occlude()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .id("activity-dialog-scroll")
                    .overflow_y_scroll()
                    .w(px(620.))
                    .max_w_full()
                    .max_h(relative(0.9))
                    .p_6()
                    .rounded_xl()
                    .bg(ui.rgb(SIDEBAR))
                    .shadow_lg()
                    .child(
                        div().flex().items_center().gap_3().child(spinner).child(
                            ui.label(operation.title(), TEXT, 19.)
                                .font_weight(FontWeight::SEMIBOLD),
                        ),
                    )
                    .when(
                        matches!(operation, Operation::Review | Operation::Save),
                        |dialog| {
                            dialog.child(
                                div()
                                    .id("planned-changes-scroll")
                                    .max_h(px(150.))
                                    .overflow_y_scroll()
                                    .child(self.planned_changes()),
                            )
                        },
                    )
                    .child(ui.meta("OPERATION CHECKLIST").mt_5().text_size(px(9.)))
                    .child(activity)
                    .child(
                        ui.meta("Existing saves preserved · This closes automatically")
                            .mt_5()
                            .text_size(px(10.)),
                    ),
            )
    }
}

impl Ui {
    pub(super) fn spinner(&self) -> Div {
        let ui = *self;
        let spinner = svg()
            .path("spinner.svg")
            .size(px(24.))
            .text_color(ui.rgb(ACCENT))
            .with_animation(
                "loading-spinner",
                Animation::new(Duration::from_secs(1)).repeat(),
                |icon, phase| icon.with_transformation(Transformation::rotate(percentage(phase))),
            );
        div().size(px(24.)).child(spinner)
    }
    pub(super) fn checklist(&self, plan: &crate::progress::Checklist) -> Div {
        let ui = *self;
        let mut activity = div().mt_4().flex().flex_col().gap_2();
        for (index, (_, title)) in plan.steps.iter().enumerate().take(12) {
            let current = index == plan.current;
            let done = index < plan.current;
            activity = activity.child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .p_2()
                    .rounded_md()
                    .bg(ui.rgb(if current { ACCENT_BG } else { SIDEBAR }))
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
                            14.,
                        )
                        .w(px(16.)),
                    )
                    .child(
                        ui.label(*title, if current { TEXT } else { MUTED }, 13.)
                            .flex_1()
                            .min_w_0(),
                    ),
            );
        }
        activity = activity.child(
            div()
                .mt_2()
                .p_3()
                .rounded_lg()
                .bg(ui.rgb(BG))
                .child(ui.label("CURRENT ACTIVITY", MUTED, 10.))
                .child(ui.label(plan.detail.clone(), TEXT, 12.).mt_2()),
        );
        activity
    }
}
