use super::views::meta;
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
        self.activity_log.clear();
        self.activity_log.push_back("Starting…".into());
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
                    if this.activity_log.len() >= 6 {
                        this.activity_log.pop_front();
                    }
                    this.activity_log
                        .push_back(message.chars().take(280).collect());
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
        let mut changes = div().mt_4().p_3().bg(rgb(BG)).rounded_lg();
        for id in self.additions.iter().take(128) {
            changes = changes.child(label(format!("+ {}", pretty_id(id)), 0x5BEBA3, 11.).py_1());
        }
        for id in self.removals.iter().take(128) {
            changes = changes.child(label(format!("− {}", pretty_id(id)), 0xF59290, 11.).py_1());
        }
        changes
    }

    pub(super) fn loading_overlay(&self, operation: Operation) -> Stateful<Div> {
        let spinner = svg()
            .path("spinner.svg")
            .size(px(24.))
            .text_color(rgb(ACCENT))
            .with_animation(
                "loading-spinner",
                Animation::new(Duration::from_secs(1)).repeat(),
                |icon, phase| icon.with_transformation(Transformation::rotate(percentage(phase))),
            );
        let mut activity = div().mt_4().flex().flex_col().gap_2();
        for (index, line) in self.activity_log.iter().enumerate().take(6) {
            activity = activity.child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        label(
                            if index + 1 == self.activity_log.len() {
                                "›"
                            } else {
                                "✓"
                            },
                            ACCENT_TEXT,
                            12.,
                        )
                        .w(px(12.)),
                    )
                    .child(
                        label(
                            line.clone(),
                            if index + 1 == self.activity_log.len() {
                                TEXT
                            } else {
                                MUTED
                            },
                            11.,
                        )
                        .flex_1()
                        .min_w_0(),
                    ),
            );
        }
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
                    .w(px(620.))
                    .max_w_full()
                    .max_h(relative(0.9))
                    .p_6()
                    .rounded_xl()
                    .bg(rgb(SIDEBAR))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .child(div().flex().items_center().gap_3().child(spinner).child(
                        label(operation.title(), TEXT, 19.).font_weight(FontWeight::SEMIBOLD),
                    ))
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
                    .child(meta("LIVE ACTIVITY").mt_5().text_size(px(9.)))
                    .child(activity)
                    .child(
                        meta("Original save preserved · This closes automatically")
                            .mt_5()
                            .text_size(px(10.)),
                    ),
            )
    }
}
