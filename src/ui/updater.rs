use super::*;

pub(super) struct Updater {
    pub available: Option<crate::update::Release>,
    pub status: String,
    checking: bool,
    pub confirmation: Option<crate::update::Release>,
}
impl Default for Updater {
    fn default() -> Self {
        Self {
            available: None,
            status: "Checking for updates…".into(),
            checking: false,
            confirmation: None,
        }
    }
}

impl Manager {
    pub(super) fn schedule_updates(&mut self, cx: &mut Context<Self>) {
        self.check_updates(cx);
        cx.spawn(async move |this, cx| {
            for _ in 0..96 {
                gpui::Timer::after(std::time::Duration::from_secs(1800)).await;
                if this
                    .update(cx, |this, cx| {
                        if !this.is_busy() {
                            this.check_updates(cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
    pub(super) fn check_updates(&mut self, cx: &mut Context<Self>) {
        if self.updater.checking {
            return;
        }
        self.updater.checking = true;
        let task = cx.background_spawn(async { crate::update::check() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            drop(this.update(cx, |this, cx| {
                this.updater.checking = false;
                match result {
                    Ok(release) => {
                        this.updater.status = release.as_ref().map_or_else(
                            || {
                                if crate::update::test_mode::active() {
                                    "Local update test completed".into()
                                } else {
                                    "You are up to date".into()
                                }
                            },
                            |r| {
                                if crate::update::test_mode::active() {
                                    "Local update test ready — isolated app copy".into()
                                } else {
                                    format!("Version {} is available", r.version)
                                }
                            },
                        );
                        this.updater.available = release;
                    }
                    Err(error) => {
                        this.updater.status = format!("Update check unavailable: {error}")
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }
    fn download_update(&mut self, release: crate::update::Release, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        let sender = self.begin_activity(loading::Operation::Update, cx);
        let task = cx.background_spawn(async move {
            let report = |message: &str| {
                drop(sender.try_send(message.to_owned()));
            };
            let prepared = crate::update::download(release, &report)?;
            crate::update::install(prepared, &report)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            drop(this.update(cx, |this, cx| {
                this.operation = None;
                match result {
                    Ok(()) => cx.quit(),
                    Err(error) => {
                        this.updater.available = None;
                        this.updater.status = format!("Update failed: {error:#}");
                        this.fail(error);
                        cx.notify();
                    }
                }
            }));
        })
        .detach();
        cx.notify();
    }
    pub(super) fn request_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        self.updater.confirmation = self.updater.available.clone();
        self.select.open = None;
        self.scroll_to_start(scrollbars::Area::ReleaseNotes);
        self.focus.focus(window);
        cx.notify();
    }
    pub(super) fn confirm_update(&mut self, cx: &mut Context<Self>) {
        if self.operation.is_some() {
            return;
        }
        if let Some(release) = self.updater.confirmation.take() {
            self.download_update(release, cx);
        }
    }
    pub(super) fn cancel_update(&mut self, cx: &mut Context<Self>) {
        self.updater.confirmation = None;
        cx.notify();
    }
    fn update_button(&self, id: &'static str, header: bool, cx: &Context<Self>) -> Stateful<Div> {
        let label = if crate::update::test_mode::active() {
            "Review test update".into()
        } else {
            self.updater.available.as_ref().map_or_else(
                || "Review update".into(),
                |r| format!("Review update · v{}", r.version),
            )
        };
        self.ui
            .selection(id, true)
            .h(px(34.))
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .opacity(if self.is_busy() { 0.5 } else { 1. })
            .child(
                svg()
                    .path("refresh.svg")
                    .size(px(14.))
                    .text_color(self.ui.rgb(ACCENT_TEXT)),
            )
            .child(
                self.ui
                    .label(label, ACCENT_TEXT, 12.)
                    .font_weight(FontWeight::MEDIUM),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                if header && this.header_dragged {
                    return;
                }
                this.request_update(window, cx);
            }))
    }
    pub(super) fn menu_update(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        self.updater
            .available
            .as_ref()
            .map(|_| self.update_button("menu-review-update", true, cx))
    }
    pub(super) fn header_brand(&self, cx: &Context<Self>) -> Div {
        let mut notices = div().flex().items_center().gap_1();
        if crate::update::test_mode::active() {
            notices = notices.child(
                self.ui
                    .badge("LOCAL TEST", false)
                    .text_size(px(8.))
                    .py_0()
                    .px_1(),
            );
        }
        if self.updater.available.is_some() {
            notices = notices.child(
                self.ui
                    .selection("update-available-badge", true)
                    .px_1()
                    .h(px(14.))
                    .flex()
                    .items_center()
                    .child(self.ui.label("Update available", ACCENT_TEXT, 9.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !this.header_dragged {
                            this.request_update(window, cx);
                        }
                    })),
            );
        }
        let show = crate::update::test_mode::active() || self.updater.available.is_some();
        self.ui.brand(
            self.savegames_width + 8.,
            show.then(|| notices.into_any_element()),
        )
    }
    pub(super) fn updates_setting(&self, cx: &Context<Self>) -> Div {
        let control = if self.updater.available.is_some() {
            self.update_button("settings-download-update", false, cx)
        } else {
            self.ui
                .button(
                    "check-updates",
                    if self.updater.checking {
                        "Checking…"
                    } else {
                        "Check for updates"
                    },
                    false,
                    !self.updater.checking && !self.is_busy(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.is_busy() {
                        this.check_updates(cx);
                    }
                }))
        };
        div().child(self.ui.row("App updates", self.updater.status.clone(), control))
            .when(!crate::update::test_mode::active(), |content| content.child(self.ui.row(
                "Test updater locally", "Open an isolated app copy and test replacement/restart without publishing a release.",
                self.ui.button("local-update-test", "Start local test", false, !self.is_busy())
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.is_busy() { return; }
                        match crate::update::test_mode::launch(None) {
                            Ok(_) => this.updater.status = "Opened isolated update test. Use its Review test update action in the main menu.".into(),
                            Err(error) => this.updater.status = format!("Cannot open local test: {error:#}"),
                        }
                        cx.notify();
                    })))))
    }
}
