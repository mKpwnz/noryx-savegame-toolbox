use super::views::{meta, section_title};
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
    fn colors(self) -> (u32, u32, u32) {
        match self {
            Self::Neutral => (SURFACE, BORDER, MUTED),
            Self::Primary => (ACCENT_BG, 0x034572, ACCENT_TEXT),
            Self::Success => (0x042113, 0x0B5B33, 0x5BEBA3),
            Self::Warning => (0x352700, 0x543D00, 0xFFDB7E),
            Self::Removal => (0x290404, 0x6F0C0A, 0xF59290),
        }
    }
}

fn action(id: String, text: &str, tone: Tone, enabled: bool) -> Stateful<Div> {
    let (background, border, foreground) = tone.colors();
    button(
        SharedString::from(id),
        SharedString::from(text.to_owned()),
        false,
        enabled,
    )
    .h(px(28.))
    .px_3()
    .text_size(px(10.))
    .bg(rgb(background))
    .border_color(rgb(border))
    .text_color(color(foreground))
    .when(enabled, |button| {
        button.hover(move |style| style.bg(rgb(border)))
    })
}

fn card(id: &str, version: &str, note: String, tone: Tone, action: Stateful<Div>) -> Div {
    let (background, border, foreground) = tone.colors();
    div()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(rgb(border))
        .flex_shrink_0()
        .bg(rgb(if matches!(tone, Tone::Success | Tone::Removal) {
            background
        } else {
            SURFACE
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(label(pretty_id(id), TEXT, 12.).font_weight(FontWeight::SEMIBOLD))
                        .child(
                            meta(format!("{id}  ·  v{version}"))
                                .mt_1()
                                .text_size(px(10.)),
                        ),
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

fn panel(title: &str, count: usize, subtitle: &str, list: Stateful<Div>) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .border_1()
        .border_color(rgb(BORDER))
        .rounded_lg()
        .overflow_hidden()
        .child(section_title(title, count))
        .child(
            meta(SharedString::from(subtitle.to_owned()))
                .px_4()
                .py_2()
                .text_size(px(10.)),
        )
        .child(list)
}

fn list(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .p_3()
        .flex()
        .flex_col()
        .gap_2()
}

impl Manager {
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
            "Already registered in this save".into()
        } else if let Some(reason) = &pack.blocked {
            reason.clone()
        } else if queued {
            "Queued for addition to your new variant".into()
        } else if pack.manifest.content.iter().any(|c| c == "scenarios") {
            "Adds hardware · Your current scenario stays unchanged".into()
        } else {
            "Hardware pack · Ready to add".into()
        };
        let card_tone = if existing { Tone::Neutral } else { tone };
        card(
            &pack.manifest.id,
            &pack.manifest.version,
            note,
            card_tone,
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
            "Choose hardware to add to your variant.",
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
            "Queued for removal from your new variant".into()
        } else if reason.is_some_and(|reason| reason.contains("still in use")) {
            "In use · Remove this mod's equipment in Uptime first".into()
        } else if let Some(reason) = reason {
            reason.clone()
        } else {
            "Unused hardware · Can be removed safely after review".into()
        };
        card(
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

    fn addition_card(&self, id: &str, cx: &Context<Self>) -> Div {
        let version = self
            .installed
            .iter()
            .find(|pack| pack.manifest.id == id)
            .map_or("?", |pack| pack.manifest.version.as_str());
        let selected = id.to_owned();
        let button = action(
            format!("cancel-add-{id}"),
            "Undo",
            Tone::Success,
            !self.is_busy(),
        )
        .on_click(cx.listener(move |this, _, _, cx| this.toggle(selected.clone(), cx)));
        card(
            id,
            version,
            "Pending addition · Included in your new variant".into(),
            Tone::Success,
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
            list = list.child(self.addition_card(id, cx));
        }
        if old.is_empty() && self.additions.is_empty() {
            list = list.child(meta("No mods in this save yet. Choose a pack on the left.").p_2());
        }
        panel(
            "In this save",
            old.len() + self.additions.len() - self.removals.len(),
            "Review additions and remove unused hardware.",
            list,
        )
    }
}
