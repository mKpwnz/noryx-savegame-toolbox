use super::views::meta;
use super::*;

#[derive(Clone, Copy)]
enum Tone {
    Neutral,
    Primary,
    Success,
    Warning,
    Removal,
}

impl Tone {
    fn colors(self) -> (u32, u32) {
        match self {
            Self::Neutral => (0x2C2C32, MUTED),
            Self::Primary => (ACCENT, 0xFFFFFF),
            Self::Success => (0x06351D, 0x5BEBA3),
            Self::Warning => (0x352700, 0xFFDB7E),
            Self::Removal => (0x400706, 0xF59290),
        }
    }
}

fn action(id: String, text: &str, tone: Tone, enabled: bool) -> Stateful<Div> {
    let (background, foreground) = tone.colors();
    div()
        .id(SharedString::from(id))
        .h(px(28.))
        .px_3()
        .rounded_md()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(background))
        .text_color(color(foreground))
        .child(SharedString::from(text.to_owned()))
        .when(enabled, |button| {
            button.cursor_pointer().hover(|style| style.opacity(0.8))
        })
}

fn fallback() -> Div {
    div()
        .size(px(44.))
        .rounded_md()
        .bg(rgb(0x2C2C32))
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path("mods.svg")
                .size(px(21.))
                .text_color(color(MUTED)),
        )
}

fn panel(title: &str, count: usize, subtitle: &str, list: Stateful<Div>) -> Div {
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
                    label(SharedString::from(title.to_owned()), TEXT, 14.)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(badge(count.to_string(), false)),
        )
        .child(
            meta(SharedString::from(subtitle.to_owned()))
                .px_1()
                .pb_4()
                .text_size(px(11.)),
        )
        .child(list)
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
    fn mod_card(
        &self,
        id: &str,
        version: &str,
        note: String,
        tone: Tone,
        action: Stateful<Div>,
    ) -> Div {
        let (_, foreground) = tone.colors();
        let image = self.avatars_enabled.then(|| self.avatars.get(id)).flatten();
        let avatar = if let Some(path) = image {
            img(path.clone())
                .size(px(44.))
                .object_fit(ObjectFit::Cover)
                .rounded_md()
                .with_fallback(|| fallback().into_any_element())
                .into_any_element()
        } else {
            fallback().into_any_element()
        };
        div()
            .p_3()
            .rounded_lg()
            .bg(rgb(SURFACE))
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
                                label(pretty_id(id), TEXT, 12.).font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(meta(format!("v{version}")).mt_1().text_size(px(10.))),
                    )
                    .child(action),
            )
            .child(
                label(
                    note,
                    if matches!(tone, Tone::Success | Tone::Removal) {
                        foreground
                    } else {
                        MUTED
                    },
                    10.,
                )
                .mt_3(),
            )
    }

    fn installed_card(&self, pack: &Pack, existing: bool, cx: &Context<Self>) -> Div {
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
        let mut button = action(format!("add-{id}"), state, tone, allowed);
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
            list = list.child(meta("No installed mods found. Check Settings.").p_2());
        }
        panel(
            "Installed mods",
            self.installed.len(),
            "Available content on this computer",
            list,
        )
    }

    fn registered_card(&self, pack: &save::ActivePack, cx: &Context<Self>) -> Div {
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
        let mut button = action(format!("remove-{id}"), state, tone, allowed);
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
            let button = action(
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
            list = list.child(meta("No mods in this snapshot yet.").p_2());
        }
        panel(
            "In this save",
            old.len() + self.additions.len() - self.removals.len(),
            "Current registrations and planned changes",
            list,
        )
    }
}
