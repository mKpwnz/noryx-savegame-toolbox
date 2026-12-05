use super::*;

pub(super) use noryx_ui::Tone;

fn list(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(8.))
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
        ui.0.mod_card(pretty_id(id), version, note, tone, action, avatar)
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
        .debug_selector({
            let id = pack.manifest.id.clone();
            move || format!("installed-card-{id}")
        })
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
            list = list.child(
                self.installed_card(pack, old.contains(pack.manifest.id.as_str()), cx)
                    .flex_none(),
            );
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
        let reason = self.removal_reason(&id);
        let allowed = !self.is_busy()
            && (removing || reason.is_none())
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
            reason.to_owned()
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
