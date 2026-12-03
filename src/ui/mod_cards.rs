use super::*;

#[derive(Clone, Copy)]
pub(super) enum Tone {
    Neutral,
    Primary,
    Success,
    Warning,
    Removal,
}

impl Tone {
    pub(super) fn colors(self) -> (u32, u32) {
        match self {
            Self::Neutral => (0x2C2C32, MUTED),
            Self::Primary => (ACCENT, 0xFFFFFF),
            Self::Success => (0x06351D, 0x5BEBA3),
            Self::Warning => (0x352700, 0xFFDB7E),
            Self::Removal => (0x400706, 0xF59290),
        }
    }
}

fn list(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
}

impl Manager {
    pub(super) fn mod_card(
        &self,
        id: &str,
        version: &str,
        note: String,
        tone: Tone,
        action: Control,
    ) -> Div {
        let ui = self.ui;
        let (_, foreground) = tone.colors();
        let image = self.avatars_enabled.then(|| self.avatars.get(id)).flatten();
        let avatar = if let Some(path) = image {
            img(path.clone())
                .size(px(44.))
                .object_fit(ObjectFit::Cover)
                .rounded(px(4.))
                .with_fallback(move || ui.fallback().into_any_element())
                .into_any_element()
        } else {
            ui.fallback().into_any_element()
        };
        div()
            .w_full()
            .min_w_0()
            .p_3()
            .rounded(px(4.))
            .bg(ui.rgb(match tone {
                Tone::Success => 0x042113,
                Tone::Removal => 0x290404,
                _ => SURFACE,
            }))
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().size(px(44.)).flex_shrink_0().child(avatar))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                ui.label(pretty_id(id), TEXT, 14.)
                                    .w_full()
                                    .whitespace_normal()
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(ui.label(format!("Version {version}"), MUTED, 12.).mt_1()),
                    )
                    .child(action.flex_shrink_0()),
            )
            .child({
                let (state, explanation, status_tone) =
                    if let Some(text) = note.strip_prefix("In use · ") {
                        ("In use", text, Tone::Warning)
                    } else if let Some(text) = note.strip_prefix("Unused hardware · ") {
                        ("Unused hardware", text, Tone::Neutral)
                    } else if matches!(tone, Tone::Success) {
                        ("Pending addition", note.as_str(), Tone::Success)
                    } else if matches!(tone, Tone::Removal) {
                        ("Pending removal", note.as_str(), Tone::Removal)
                    } else {
                        ("", note.as_str(), Tone::Neutral)
                    };
                let (background, text) = status_tone.colors();
                div()
                    .w_full()
                    .min_w_0()
                    .mt_3()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_2()
                    .when(!state.is_empty(), |row| {
                        row.child(
                            div()
                                .px_2()
                                .h(px(24.))
                                .line_height(px(24.))
                                .flex_shrink_0()
                                .rounded(px(4.))
                                .bg(ui.rgb(background))
                                .child(ui.label(state, text, 12.).font_weight(FontWeight::MEDIUM)),
                        )
                    })
                    .when(explanation != state, |row| {
                        row.child(
                            ui.label(
                                explanation.to_owned(),
                                if matches!(tone, Tone::Success | Tone::Removal) {
                                    foreground
                                } else {
                                    MUTED
                                },
                                12.,
                            )
                            .line_height(px(24.))
                            .flex_1()
                            .min_w(px(140.))
                            .max_w_full()
                            .whitespace_normal(),
                        )
                    })
            })
    }

    fn installed_card(&self, pack: &Pack, existing: bool, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let id = pack.manifest.id.clone();
        let queued = self.additions.contains(&id);
        let allowed = !self.is_busy() && !existing && pack.blocked.is_none();
        let (state, tone) = if existing {
            ("In save", Tone::Success)
        } else if queued {
            ("Undo", Tone::Success)
        } else if pack.blocked.is_some() {
            ("Unavailable", Tone::Warning)
        } else {
            ("+ Add", Tone::Primary)
        };
        let mut button = ui.action(format!("add-{id}"), state, tone, allowed);
        if allowed {
            button =
                button.on_click(cx.listener(move |this, _, _, cx| this.toggle(id.clone(), cx)));
        }
        let note = if existing {
            "Registered in this snapshot".into()
        } else if let Some(reason) = &pack.blocked {
            reason.clone()
        } else if queued {
            "Added to the planned variant".into()
        } else if pack.manifest.content.iter().any(|c| c == "scenarios") {
            "Hardware only · Current scenario preserved".into()
        } else {
            pack.manifest.id.clone()
        };
        self.mod_card(
            &pack.manifest.id,
            &pack.manifest.version,
            note,
            if queued { Tone::Success } else { Tone::Neutral },
            button,
        )
    }

    pub(super) fn installed_cards(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut list = list("installed-mod-cards");
        let old: BTreeSet<_> = self
            .loaded
            .as_ref()
            .map(|save| save.active.iter().map(|p| p.id.as_str()).collect())
            .unwrap_or_default();
        for pack in self.installed.iter().take(1024) {
            list =
                list.child(self.installed_card(pack, old.contains(pack.manifest.id.as_str()), cx));
        }
        if self.installed.is_empty() {
            list = list.child(ui.meta("No installed mods found. Check Settings.").p_2());
        }
        ui.panel(
            "Installed mods",
            self.installed.len(),
            "Available content on this computer",
            self.scroller(scrollbars::Area::Installed, list, cx),
        )
    }

    fn registered_card(&self, pack: &save::ActivePack, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let id = pack.id.clone();
        let removing = self.removals.contains(&id);
        let reason = self.removal_blocks.get(&id);
        let allowed = !self.is_busy()
            && reason.is_none()
            && self.installed.iter().any(|p| p.manifest.id == id);
        let (state, tone) = if removing {
            ("Undo", Tone::Removal)
        } else if reason.is_some() {
            ("Protected", Tone::Warning)
        } else {
            ("Remove", Tone::Removal)
        };
        let mut button = ui.action(format!("remove-{id}"), state, tone, allowed);
        if allowed {
            button = button
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_remove(id.clone(), cx)));
        }
        let note = if removing {
            "Removed from the planned variant".into()
        } else if reason.is_some_and(|reason| reason.contains("still in use")) {
            "In use · Remove equipment in Uptime first".into()
        } else if let Some(reason) = reason {
            reason.clone()
        } else {
            "Unused hardware · Eligible for removal".into()
        };
        self.mod_card(
            &pack.id,
            &pack.version,
            note,
            if removing {
                Tone::Removal
            } else {
                Tone::Neutral
            },
            button,
        )
    }

    pub(super) fn registered_cards(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let old = self
            .loaded
            .as_ref()
            .map(|save| save.active.as_slice())
            .unwrap_or_default();
        let mut list = list("registered-mod-cards");
        for pack in old.iter().take(256) {
            list = list.child(self.registered_card(pack, cx));
        }
        for id in self.additions.iter().take(128) {
            let selected = id.clone();
            let version = self
                .installed
                .iter()
                .find(|pack| pack.manifest.id == *id)
                .map_or("?", |pack| pack.manifest.version.as_str());
            let button = ui
                .action(
                    format!("undo-add-{id}"),
                    "Undo",
                    Tone::Success,
                    !self.is_busy(),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.toggle(selected.clone(), cx)));
            list = list.child(self.mod_card(
                id,
                version,
                "Pending addition".into(),
                Tone::Success,
                button,
            ));
        }
        if old.is_empty() && self.additions.is_empty() {
            list = list.child(ui.meta("No mods in this snapshot yet.").p_2());
        }
        ui.panel(
            "In this save",
            old.len() + self.additions.len() - self.removals.len(),
            "Current registrations and planned changes",
            self.scroller(scrollbars::Area::Registered, list, cx),
        )
    }
}

impl Ui {
    pub(super) fn action(&self, id: String, text: &str, tone: Tone, enabled: bool) -> Control {
        let ui = *self;
        let (background, foreground) = tone.colors();
        div()
            .id(SharedString::from(id))
            .h(px(CONTROL_HEIGHT))
            .px_3()
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(ui.rgb(background))
            .text_color(ui.color(if matches!(tone, Tone::Primary) && ui.dark {
                SIDEBAR
            } else {
                foreground
            }))
            .when(enabled, |button| button.cursor_pointer())
            .map(|element| {
                let base = ui.rgb(background);
                motion::background(
                    element,
                    base,
                    if enabled {
                        base.blend(ui.rgb(TEXT).opacity(0.08))
                    } else {
                        base
                    },
                    0.,
                )
            })
            .child(SharedString::from(text.to_owned()))
    }
    pub(super) fn fallback(&self) -> Div {
        let ui = *self;
        div()
            .size(px(44.))
            .rounded(px(4.))
            .bg(ui.rgb(0x2C2C32))
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("mods.svg")
                    .size(px(21.))
                    .text_color(ui.color(MUTED)),
            )
    }
    pub(super) fn panel(&self, title: &str, count: usize, subtitle: &str, list: Div) -> Div {
        let ui = *self;
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_1()
                    .pb_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        ui.label(SharedString::from(title.to_owned()), TEXT, 14.)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui.badge(count.to_string(), false)),
            )
            .child(
                ui.meta(SharedString::from(subtitle.to_owned()))
                    .px_1()
                    .pb_4()
                    .text_size(px(12.)),
            )
            .child(list)
    }
}
