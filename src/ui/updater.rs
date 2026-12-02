use super::*;

pub(super) struct Updater {
    pub available: Option<crate::update::Release>,
    pub status: String,
    checking: bool,
}
impl Default for Updater {
    fn default() -> Self {
        Self {
            available: None,
            status: "Checking for updates…".into(),
            checking: false,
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
                            || "You are up to date".into(),
                            |r| format!("Version {} is available", r.version),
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
    fn download_update(&mut self, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        let Some(release) = self.updater.available.clone() else {
            return;
        };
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
    fn update_button(&self, id: &'static str, header: bool, cx: &Context<Self>) -> Stateful<Div> {
        self.ui
            .button(id, "Download update", true, !self.is_busy())
            .h(px(28.))
            .px_2()
            .text_size(px(11.))
            .flex_shrink_0()
            .on_click(cx.listener(move |this, _, _, cx| {
                if header && this.header_dragged {
                    return;
                }
                this.download_update(cx);
            }))
    }
    pub(super) fn header_brand(&self, cx: &Context<Self>) -> Div {
        let width = self.savegames_width + 8.;
        let available = self.updater.available.is_some();
        self.ui
            .brand(width, available && width < 290.)
            .when(available, |brand| {
                brand.child(div().flex_1()).child(self.update_button(
                    "header-download-update",
                    true,
                    cx,
                ))
            })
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
        self.ui
            .row("App updates", self.updater.status.clone(), control)
    }
}
