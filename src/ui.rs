//! GPUI desktop interface. Existing registrations are rendered without mutation actions.
use crate::{
    discovery::{self, Discovery, SaveEntry},
    packs::{self, Pack},
    plan, save,
};
use anyhow::{Context as _, Result};
use gpui::{prelude::*, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

// Tokens from the user's Immortal color map. Muted text is the font token at 65% opacity.
const BG: u32 = 0x0D0D10;
const SIDEBAR: u32 = 0x17171C;
const SURFACE: u32 = 0x1E1F25;
const BORDER: u32 = 0x2A2B34;
const TEXT: u32 = 0xEFEFF1;
const MUTED: u32 = 0xEFEFF1A6;
const ACCENT: u32 = 0x0792F1;
const ACCENT_TEXT: u32 = 0x5BB9FA;
const ACCENT_BG: u32 = 0x011A2A;

fn color(value: u32) -> Hsla {
    if value > 0xFFFFFF {
        rgba(value).into()
    } else {
        rgb(value).into()
    }
}

struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let bytes: &[u8] = match path {
            "noryx-symbol-accent.svg" => include_bytes!("../assets/noryx-symbol-accent.svg"),
            "noryx-symbol-light.svg" => include_bytes!("../assets/noryx-symbol-light.svg"),
            "noryx-wordmark.svg" => include_bytes!("../assets/noryx-wordmark.svg"),
            _ => return Ok(None),
        };
        Ok(Some(std::borrow::Cow::Borrowed(bytes)))
    }
    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok([
            "noryx-symbol-accent.svg",
            "noryx-symbol-light.svg",
            "noryx-wordmark.svg",
        ]
        .into_iter()
        .map(Into::into)
        .collect())
    }
}

fn logo() -> Div {
    div()
        .flex()
        .gap_2()
        .items_center()
        .child(
            div()
                .relative()
                .w(px(25.))
                .h(px(27.4))
                .child(
                    svg()
                        .path("noryx-symbol-accent.svg")
                        .absolute()
                        .size_full()
                        .text_color(rgb(ACCENT)),
                )
                .child(
                    svg()
                        .path("noryx-symbol-light.svg")
                        .absolute()
                        .size_full()
                        .text_color(rgb(TEXT)),
                ),
        )
        .child(
            svg()
                .path("noryx-wordmark.svg")
                .w(px(86.))
                .h(px(30.6))
                .text_color(rgb(TEXT)),
        )
}

actions!(manager, [Refresh, Preview, SaveVariant]);

struct Manager {
    discovery: Discovery,
    selected_save: Option<PathBuf>,
    loaded: Option<save::Save>,
    installed: Vec<Pack>,
    additions: BTreeSet<String>,
    removals: BTreeSet<String>,
    removal_blocks: BTreeMap<String, String>,
    collapsed: BTreeSet<String>,
    plan: Option<plan::Plan>,
    busy: bool,
    status: String,
    error: bool,
    settings: bool,
    after_load_notice: Option<String>,
    focus: FocusHandle,
}

fn label(text: impl Into<SharedString>, color: u32, size: f32) -> Div {
    div()
        .text_size(px(size))
        .text_color(self::color(color))
        .child(text.into())
}

fn button(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    primary: bool,
    enabled: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px_4()
        .h(px(36.))
        .rounded_md()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(if primary && enabled { ACCENT } else { SURFACE }))
        .text_color(rgb(if primary && enabled {
            BG
        } else if enabled {
            TEXT
        } else {
            0x535566
        }))
        .border_1()
        .border_color(rgb(if primary && enabled { ACCENT } else { BORDER }))
        .when(enabled, |b| {
            b.cursor_pointer()
                .hover(|s| s.bg(rgb(if primary { 0x1FA0F8 } else { 0x30313B })))
        })
        .child(text.into())
}

fn badge(text: impl Into<SharedString>, accent: bool) -> Div {
    div()
        .px_2()
        .py_1()
        .rounded_sm()
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(if accent { ACCENT_BG } else { 0x2C2C32 }))
        .text_color(color(if accent { ACCENT_TEXT } else { MUTED }))
        .child(text.into())
}

fn money(value: Option<f64>) -> String {
    let Some(value) = value.filter(|v| v.is_finite()) else {
        return "Balance unavailable".into();
    };
    let digits = format!("{:.0}", value.abs());
    let mut grouped = String::new();
    for (index, ch) in digits.chars().enumerate().take(32) {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!("{}${grouped}", if value < 0. { "−" } else { "" })
}

fn pretty_id(id: &str) -> String {
    let known = match id {
        "com.noryx.hardware.servers" => Some("NORYX Server Collection"),
        "com.noryx.hardware.network" => Some("NORYX Networking"),
        "com.noryx.gaming" => Some("NORYX Game Hosting"),
        "com.noryx.ai" => Some("NORYX AI"),
        "com.noryx.scenarios" => Some("NORYX Scenario Pack"),
        "com.noryx.operations" => Some("NORYX Operations"),
        _ => None,
    };
    if let Some(name) = known {
        return name.to_owned();
    }
    id.strip_prefix("com.noryx.")
        .map(|v| format!("NORYX {}", v.replace(['.', '-'], " ")))
        .unwrap_or_else(|| id.to_owned())
}

fn save_name(entry: &SaveEntry) -> String {
    let name = &entry.name;
    if name.starts_with("autosave-") && name.len() >= 24 {
        let digits = &name[9..];
        if digits.is_ascii() && digits.len() >= 15 {
            return format!(
                "Auto-save · {}/{}/{}  {}:{}",
                &digits[0..4],
                &digits[4..6],
                &digits[6..8],
                &digits[9..11],
                &digits[11..13]
            );
        }
    }
    name.clone()
}

impl Manager {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut manager = Self {
            discovery: Discovery::default(),
            selected_save: None,
            loaded: None,
            installed: Vec::new(),
            additions: BTreeSet::new(),
            removals: BTreeSet::new(),
            removal_blocks: BTreeMap::new(),
            collapsed: BTreeSet::new(),
            plan: None,
            busy: false,
            status: "Finding Uptime and your save library…".into(),
            error: false,
            settings: false,
            after_load_notice: None,
            focus: cx.focus_handle(),
        };
        manager.refresh(cx);
        manager
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.status = "Refreshing your save library…".into();
        self.error = false;
        self.plan = None;
        let task = cx.background_spawn(async { discovery::detect() });
        cx.spawn(async move |this, cx| {
            let detected = task.await;
            let _ = this.update(cx, |this, cx| {
                this.discovery = detected;
                this.busy = false;
                this.loaded = None;
                this.installed.clear();
                this.additions.clear();
                this.removals.clear();
                this.removal_blocks.clear();
                this.selected_save = None;
                this.status = "Choose a save from the library to manage its mods.".into();
                if this.discovery.game.is_none() {
                    this.status =
                        "Uptime was not found. Open Settings to choose its folder.".into();
                } else if let Some(entry) = this.discovery.saves.first() {
                    this.select(entry.path.clone(), cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn select(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.selected_save = Some(path.clone());
        self.loaded = None;
        self.additions.clear();
        self.removals.clear();
        self.removal_blocks.clear();
        self.plan = None;
        self.installed.clear();
        self.busy = true;
        self.error = false;
        self.status = "Reading the save and installed mods…".into();
        let completion_notice = self.after_load_notice.take();
        let roots = self.discovery.mods.clone();
        let task = cx.background_spawn(async move {
            let save = save::read(&path)?;
            let installed = packs::scan_roots(&roots);
            let mut blocks = BTreeMap::new();
            if let Ok(packs) = &installed {
                for active in &save.active {
                    let result = packs
                        .iter()
                        .find(|p| p.manifest.id == active.id)
                        .ok_or_else(|| {
                            anyhow::anyhow!("Install this mod first so its contents can be checked")
                        })
                        .and_then(|pack| plan::removal_check(&save, pack));
                    if let Err(error) = result {
                        blocks.insert(active.id.clone(), error.to_string());
                    }
                }
            }
            Ok::<_, anyhow::Error>((save, installed, blocks))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok((save, installed, blocks)) => {
                        this.loaded = Some(save);
                        this.removal_blocks = blocks;
                        match installed {
                            Ok(packs) => { this.installed = packs; this.status = completion_notice.unwrap_or_else(|| "Choose additions or remove unused hardware mods. Preview before saving a new variant.".into()); }
                            Err(error) => this.fail(error),
                        }
                    }
                    Err(error) => this.fail(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn fail(&mut self, error: anyhow::Error) {
        self.status = format!("{error:#}");
        self.error = true;
        self.plan = None;
    }

    fn toggle(&mut self, id: String, cx: &mut Context<Self>) {
        if self.busy
            || self
                .loaded
                .as_ref()
                .is_some_and(|s| s.active.iter().any(|p| p.id == id))
        {
            return;
        }
        if !self.additions.remove(&id) {
            self.additions.insert(id);
        }
        self.plan = None;
        self.error = false;
        self.status = "Preview your additions before saving a new variant.".into();
        cx.notify();
    }

    fn toggle_remove(&mut self, id: String, cx: &mut Context<Self>) {
        if self.busy
            || self.removal_blocks.contains_key(&id)
            || !self.installed.iter().any(|p| p.manifest.id == id)
        {
            return;
        }
        if !self.removals.remove(&id) {
            self.removals.insert(id);
        }
        self.plan = None;
        self.error = false;
        self.status = "Removal affects the new variant only. Used content and dependencies are checked before writing.".into();
        cx.notify();
    }

    fn preview(&mut self, cx: &mut Context<Self>) {
        if self.busy || (self.additions.is_empty() && self.removals.is_empty()) {
            return;
        }
        let Some(source) = self.selected_save.clone() else {
            return;
        };
        let Some(sdk) = self.discovery.sdk.clone() else {
            self.fail(anyhow::anyhow!(
                "Choose your Uptime folder in Settings first"
            ));
            cx.notify();
            return;
        };
        let installed = self.installed.clone();
        let ids: Vec<_> = self.additions.iter().cloned().collect();
        let removals: Vec<_> = self.removals.iter().cloned().collect();
        self.busy = true;
        self.error = false;
        self.status = "Validating packages, versions and dependencies…".into();
        let task = cx.background_spawn(async move {
            plan::prepare_changes(&source, &sdk, &installed, &ids, &removals)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(plan) => { this.plan = Some(plan); this.status = "Preview passed. Only the planned registrations and the variant title will change.".into(); }
                    Err(error) => this.fail(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn save_variant(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.plan.is_none() {
            return;
        }
        let Some(source) = self.selected_save.clone() else {
            return;
        };
        let title = self
            .discovery
            .saves
            .iter()
            .find(|e| e.path == source)
            .map_or_else(|| "Save".to_owned(), |e| e.name.clone());
        match plan::automatic_output(&source, &title) {
            Ok(output) => self.write(output.path, output.title, cx),
            Err(error) => {
                self.fail(error);
                cx.notify();
            }
        }
    }

    fn write(&mut self, output: PathBuf, title: String, cx: &mut Context<Self>) {
        let Some(plan) = self.plan.take() else {
            return;
        };
        self.busy = true;
        self.status = "Creating your new variant and original backup…".into();
        let task = cx.background_spawn(async move {
            plan::commit_with_title(&plan, &output, Some(&title)).map(|_| output)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(path) => {
                        this.after_load_notice = Some("New variant saved beside the original. Enable additions in Uptime before loading it. Original untouched.".into());
                        this.additions.clear();
                        this.removals.clear();
                        this.discovery.saves.insert(0, discovery::external_save(path.clone()));
                        this.select(path, cx);
                    }
                    Err(error) => this.fail(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn choose_folder(&mut self, game: bool, cx: &mut Context<Self>) {
        let dialog = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(
                if game {
                    "Choose the Uptime game folder"
                } else {
                    "Choose a folder containing installed mod folders"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = dialog.await
                && let Some(path) = paths.first()
            {
                let path = path.clone();
                let _ = this.update(cx, |this, cx| {
                    if game {
                        let sdk = path.join("ModSDK/bin/uptime-mod.exe");
                        if sdk.is_file() {
                            this.discovery.game = Some(path);
                            this.discovery.sdk = Some(sdk);
                        } else {
                            this.fail(anyhow::anyhow!(
                                "That folder does not contain Uptime/ModSDK/bin/uptime-mod.exe"
                            ));
                        }
                    } else if !this.discovery.mods.contains(&path) {
                        this.discovery.mods.push(path);
                    }
                    this.plan = None;
                    if let Some(path) = this.selected_save.clone() {
                        this.select(path, cx);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let mut groups: Vec<(String, String, Vec<usize>)> = Vec::new();
        let mut index = BTreeMap::new();
        for (i, entry) in self.discovery.saves.iter().enumerate().take(4096) {
            let group = *index.entry(entry.thread_id.clone()).or_insert_with(|| {
                groups.push((
                    entry.thread_id.clone(),
                    entry.thread_name.clone(),
                    Vec::new(),
                ));
                groups.len() - 1
            });
            groups[group].2.push(i);
        }
        let mut list = div()
            .id("save-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px_3()
            .pb_4();
        for (group_id, name, entries) in groups {
            let collapsed = self.collapsed.contains(&group_id);
            let toggle_id = group_id.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("thread-{group_id}")))
                    .mt_3()
                    .mb_1()
                    .px_2()
                    .py_2()
                    .flex()
                    .gap_2()
                    .items_center()
                    .cursor_pointer()
                    .rounded_md()
                    .hover(|s| s.bg(rgb(SURFACE)))
                    .child(label(if collapsed { "›" } else { "⌄" }, MUTED, 16.))
                    .child(
                        label(name, TEXT, 12.)
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex_1()
                            .overflow_hidden(),
                    )
                    .child(label(entries.len().to_string(), MUTED, 11.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.collapsed.remove(&toggle_id) {
                            this.collapsed.insert(toggle_id.clone());
                        }
                        cx.notify();
                    })),
            );
            if collapsed {
                continue;
            }
            for i in entries {
                let entry = &self.discovery.saves[i];
                let selected = self.selected_save.as_ref() == Some(&entry.path);
                let path = entry.path.clone();
                list = list.child(
                    div()
                        .id(SharedString::from(format!("save-{i}")))
                        .mb_1()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(if selected { ACCENT_BG } else { SIDEBAR }))
                        .border_1()
                        .border_color(rgb(if selected { 0x045B97 } else { SIDEBAR }))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(if selected { ACCENT_BG } else { SURFACE })))
                        .child(
                            label(
                                save_name(entry),
                                if selected { ACCENT_TEXT } else { TEXT },
                                12.,
                            )
                            .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(
                            label(entry.scenario.clone(), MUTED, 11.)
                                .mt_1()
                                .overflow_hidden(),
                        )
                        .child(
                            div()
                                .mt_1()
                                .flex()
                                .justify_between()
                                .gap_2()
                                .child(label(entry.site.clone(), MUTED, 11.))
                                .child(label(money(entry.cash), TEXT, 11.)),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.select(path.clone(), cx))),
                );
            }
        }
        div()
            .w(px(260.))
            .flex_shrink_0()
            .h_full()
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .flex()
            .flex_col()
            .child(
                div()
                    .p_4()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(logo())
                    .child(
                        label("Save library", TEXT, 20.)
                            .mt_3()
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        label(
                            format!(
                                "{} saved snapshots · grouped by thread",
                                self.discovery.saves.len()
                            ),
                            MUTED,
                            11.,
                        )
                        .mt_1(),
                    )
                    .child(label("Read from Uptime automatically", MUTED, 10.).mt_3()),
            )
            .child(list)
            .child(
                div()
                    .p_4()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(label("Originals stay untouched", MUTED, 11.))
                    .child(
                        button("refresh", "Refresh", false, !self.busy)
                            .h(px(30.))
                            .px_3()
                            .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                    ),
            )
    }

    fn installed_column(&self, cx: &Context<Self>) -> Div {
        let mut list = div()
            .id("installed-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_3();
        let old: BTreeSet<_> = self
            .loaded
            .as_ref()
            .map(|s| s.active.iter().map(|p| p.id.as_str()).collect())
            .unwrap_or_default();
        for pack in self.installed.iter().take(1024) {
            let exists = old.contains(pack.manifest.id.as_str());
            let queued = self.additions.contains(&pack.manifest.id);
            let enabled = !exists && pack.blocked.is_none() && !self.busy;
            let id = pack.manifest.id.clone();
            let mut row = div()
                .id(SharedString::from(format!("installed-{id}")))
                .p_3()
                .mb_2()
                .rounded_md()
                .bg(rgb(if queued { ACCENT_BG } else { SURFACE }))
                .border_1()
                .border_color(rgb(if queued { 0x045B97 } else { BORDER }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            label(pretty_id(&id), TEXT, 13.)
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1(),
                        )
                        .child(badge(
                            if exists {
                                "IN SAVE"
                            } else if queued {
                                "QUEUED"
                            } else if pack.blocked.is_some() {
                                "UNAVAILABLE"
                            } else {
                                "+ ADD"
                            },
                            queued || enabled,
                        )),
                )
                .child(label(format!("{}  ·  v{}", id, pack.manifest.version), MUTED, 10.).mt_1())
                .when(
                    pack.blocked.is_some()
                        || pack.manifest.content.iter().any(|c| c == "scenarios"),
                    |row| {
                        row.child(
                            label(
                                pack.blocked.clone().unwrap_or_else(|| {
                                    "Adds hardware · Your current scenario stays unchanged".into()
                                }),
                                MUTED,
                                10.,
                            )
                            .mt_1(),
                        )
                    },
                );
            if enabled {
                row = row
                    .cursor_pointer()
                    .hover(|s| s.border_color(rgb(ACCENT)))
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(id.clone(), cx)));
            }
            list = list.child(row);
        }
        if self.installed.is_empty() {
            list = list.child(
                label(
                    if self.loaded.is_some() {
                        "No mods found. Check your mod folders in Settings."
                    } else {
                        "Select a save to see installed mods."
                    },
                    MUTED,
                    13.,
                )
                .p_3(),
            );
        }
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_lg()
            .overflow_hidden()
            .child(
                div()
                    .p_3()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(label("Installed mods", TEXT, 15.).font_weight(FontWeight::SEMIBOLD))
                    .child(badge(self.installed.len().to_string(), false)),
            )
            .child(list)
    }

    fn in_save_column(&self, cx: &Context<Self>) -> Div {
        let mut list = div()
            .id("in-save-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_3();
        let old = self
            .loaded
            .as_ref()
            .map(|s| s.active.as_slice())
            .unwrap_or_default();
        list = list.child(
            label("CURRENT MODS", MUTED, 10.)
                .mb_2()
                .font_weight(FontWeight::SEMIBOLD),
        );
        for pack in old.iter().take(256) {
            let removing = self.removals.contains(&pack.id);
            let allowed = !self.busy
                && self.installed.iter().any(|p| p.manifest.id == pack.id)
                && !self.removal_blocks.contains_key(&pack.id);
            let id = pack.id.clone();
            let blocked = self.removal_blocks.get(&pack.id);
            list = list.child(
                div()
                    .p_3()
                    .mb_2()
                    .rounded_md()
                    .bg(rgb(if removing { 0x290404 } else { SURFACE }))
                    .border_1()
                    .border_color(rgb(if removing { 0x92100E } else { BORDER }))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .gap_2()
                            .child(
                                label(pretty_id(&pack.id), TEXT, 13.)
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                button(
                                    SharedString::from(format!("remove-{id}")),
                                    if removing { "Undo removal" } else { "Remove" },
                                    false,
                                    allowed,
                                )
                                .h(px(26.))
                                .px_2()
                                .text_size(px(10.))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| this.toggle_remove(id.clone(), cx),
                                )),
                            ),
                    )
                    .child(label(format!("{}  ·  v{}", pack.id, pack.version), MUTED, 10.).mt_1())
                    .when(removing, |row| {
                        row.child(
                            label("Will be removed from the new variant", 0xF59290, 10.).mt_1(),
                        )
                    })
                    .when(blocked.is_some(), |row| {
                        row.child(
                            label(
                                if blocked.is_some_and(|s| s.contains("still in use")) {
                                    "In use: remove this mod's equipment in Uptime first."
                                } else {
                                    "Removal is not supported for this content type."
                                },
                                MUTED,
                                10.,
                            )
                            .mt_1(),
                        )
                    }),
            );
        }
        if old.is_empty() {
            list = list.child(
                label(
                    if self.loaded.is_some() {
                        "No mods registered in this save."
                    } else {
                        "Choose a compatible save to view its mods."
                    },
                    MUTED,
                    12.,
                )
                .mb_4(),
            );
        }
        if !self.additions.is_empty() {
            list = list.child(
                label("PENDING ADDITIONS", ACCENT, 10.)
                    .mt_5()
                    .mb_3()
                    .font_weight(FontWeight::SEMIBOLD),
            );
            for id in self.additions.iter().take(128) {
                let id = id.clone();
                list = list.child(
                    div()
                        .p_3()
                        .mb_2()
                        .rounded_md()
                        .bg(rgb(ACCENT_BG))
                        .border_1()
                        .border_color(rgb(0x045B97))
                        .child(label(pretty_id(&id), TEXT, 13.).font_weight(FontWeight::SEMIBOLD))
                        .child(
                            div()
                                .mt_2()
                                .flex()
                                .justify_between()
                                .items_center()
                                .child(label("Will be added to the new variant", ACCENT, 11.))
                                .child(
                                    button(
                                        SharedString::from(format!("undo-{id}")),
                                        "Undo",
                                        false,
                                        !self.busy,
                                    )
                                    .h(px(28.))
                                    .px_2()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| this.toggle(id.clone(), cx),
                                    )),
                                ),
                        ),
                );
            }
        }
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_lg()
            .overflow_hidden()
            .child(
                div()
                    .p_4()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(label("In this save", TEXT, 15.).font_weight(FontWeight::SEMIBOLD))
                    .child(badge(
                        format!("{}", old.len() + self.additions.len() - self.removals.len()),
                        !self.additions.is_empty() || !self.removals.is_empty(),
                    )),
            )
            .child(list)
    }

    fn workspace(&self, cx: &Context<Self>) -> Div {
        let entry = self
            .selected_save
            .as_ref()
            .and_then(|path| self.discovery.saves.iter().find(|e| &e.path == path));
        let title = entry.map_or_else(|| "Choose a save".into(), |e| e.thread_name.clone());
        let subtitle = entry.map_or_else(
            || "Choose a saved game from the library. Then add the hardware you want.".into(),
            |e| e.scenario.clone(),
        );
        let different_subtitle = title != subtitle;
        let mut header = div()
            .px_5()
            .pt_4()
            .pb_3()
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        label("NORYX · SAVEGAME TOOLBOX", MUTED, 10.)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        button("settings", "Settings", false, !self.busy)
                            .h(px(30.))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.busy {
                                    this.settings = true;
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .child(
                label(title, TEXT, 20.)
                    .mt_2()
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .when(different_subtitle, |header| {
                header.child(label(subtitle, MUTED, 12.).mt_1())
            });
        if let Some(entry) = entry {
            let cash = self
                .loaded
                .as_ref()
                .and_then(|s| s.summary["cash"].as_str())
                .and_then(|v| v.parse::<f64>().ok())
                .map(|v| v / 100_000_000.)
                .or(entry.cash);
            header = header.child(
                div()
                    .flex()
                    .gap_3()
                    .mt_2()
                    .items_center()
                    .child(badge(entry.site.clone(), false))
                    .child(label(money(cash), TEXT, 14.).font_weight(FontWeight::SEMIBOLD))
                    .child(label(
                        entry.day.map_or_else(String::new, |d| format!("Day {d}")),
                        MUTED,
                        12.,
                    ))
                    .child(label(save_name(entry), MUTED, 11.)),
            );
        }
        div().flex_1().min_w_0().h_full().flex().flex_col()
            .child(header)
            .child(div().px_5().pt_3().child(label("Manage mod registrations in a new variant. Original progress stays intact.", MUTED, 11.)))
            .child(div().p_4().flex_1().min_h_0().flex().gap_3().child(self.installed_column(cx)).child(self.in_save_column(cx)))
            .child(div().px_5().py_3().border_t_1().border_color(rgb(BORDER)).bg(rgb(SIDEBAR))
                .child(label(self.status.clone(), if self.error { 0xF59290 } else if self.plan.is_some() { 0x5BEBA3 } else { MUTED }, 12.).mb_2())
                .child(div().flex().items_center().justify_between().gap_3()
                    .child(div().child(label(format!("+{} added  /  −{} removed", self.additions.len(), self.removals.len()), TEXT, 13.).font_weight(FontWeight::SEMIBOLD))
                        .child(label("Separate variant + backup · Gameplay mods mark the variant as modded", MUTED, 10.).mt_1()))
                    .child(div().flex().gap_2()
                        .child(button("preview", if self.busy { "Working…" } else { "Preview changes" }, false, !self.busy && (!self.additions.is_empty() || !self.removals.is_empty()))
                            .on_click(cx.listener(|this, _, _, cx| this.preview(cx))))
                        .child(button("save-variant", "Save modded variant  →", true, !self.busy && self.plan.is_some())
                            .on_click(cx.listener(|this, _, _, cx| this.save_variant(cx)))))))
    }

    fn settings_panel(&self, cx: &Context<Self>) -> Div {
        let mut folders = div().flex().flex_col().gap_2();
        for (index, path) in self.discovery.mods.iter().enumerate().take(16) {
            let path = path.clone();
            folders = folders.child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(BG))
                    .child(label(path.display().to_string(), MUTED, 11.))
                    .child(
                        button(
                            SharedString::from(format!("only-{index}")),
                            "Use this folder only",
                            false,
                            !self.busy,
                        )
                        .mt_2()
                        .h(px(28.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.discovery.mods = vec![path.clone()];
                            this.settings = false;
                            if let Some(path) = this.selected_save.clone() {
                                this.select(path, cx);
                            }
                            cx.notify();
                        })),
                    ),
            );
        }
        div().absolute().inset_0().bg(rgba(0x05080CCC)).flex().items_center().justify_center()
            .child(div().w(px(610.)).max_h(px(650.)).id("settings-panel").overflow_y_scroll().p_6().rounded_xl().bg(rgb(SURFACE)).border_1().border_color(rgb(BORDER)).shadow_lg()
                .child(div().flex().justify_between().items_center().child(label("Library settings", TEXT, 22.).font_weight(FontWeight::SEMIBOLD))
                    .child(button("close-settings", "Done", false, true).on_click(cx.listener(|this, _, _, cx| { this.settings = false; cx.notify(); }))))
                .child(label("UPTIME INSTALLATION", MUTED, 10.).mt_6().mb_2())
                .child(label(self.discovery.game.as_ref().map_or_else(|| "Not detected".into(), |p| p.display().to_string()), TEXT, 12.))
                .child(button("choose-game", "Choose Uptime folder", false, !self.busy).mt_3().on_click(cx.listener(|this, _, _, cx| this.choose_folder(true, cx))))
                .child(label("INSTALLED MOD FOLDERS", MUTED, 10.).mt_6().mb_2()).child(folders)
                .child(button("add-mod-folder", "+  Add mod folder", false, !self.busy).mt_3().on_click(cx.listener(|this, _, _, cx| this.choose_folder(false, cx))))
                .child(label("These are scan locations. Changing them never removes mods from a save or changes enabled.json.", MUTED, 11.).mt_4()))
    }
}

impl Render for Manager {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("app")
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .font_family("Segoe UI")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Refresh, _, cx| this.refresh(cx)))
            .on_action(cx.listener(|this, _: &Preview, _, cx| this.preview(cx)))
            .on_action(cx.listener(|this, _: &SaveVariant, _, cx| this.save_variant(cx)))
            .child(
                div()
                    .h(px(38.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .bg(rgb(SIDEBAR))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .id("titlebar-drag")
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .child(label("NORYX Savegame Toolbox", MUTED, 11.).ml_4())
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                window.start_window_move()
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .h_full()
                            .child(
                                div()
                                    .id("minimize")
                                    .w(px(42.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(color(MUTED))
                                    .hover(|s| s.bg(rgb(SURFACE)))
                                    .on_click(|_, window, _| window.minimize_window())
                                    .child("−"),
                            )
                            .child(
                                div()
                                    .id("maximize")
                                    .w(px(42.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(color(MUTED))
                                    .hover(|s| s.bg(rgb(SURFACE)))
                                    .on_click(|_, window, _| window.zoom_window())
                                    .child("□"),
                            )
                            .child(
                                div()
                                    .id("close")
                                    .w(px(42.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(color(MUTED))
                                    .hover(|s| s.bg(rgb(0x92100E)))
                                    .on_click(|_, window, _| window.remove_window())
                                    .child("×"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .child(self.workspace(cx)),
            )
            .when(self.settings, |view| view.child(self.settings_panel(cx)))
    }
}

pub fn run() -> Result<()> {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("ctrl-r", Refresh, None),
            KeyBinding::new("ctrl-enter", Preview, None),
            KeyBinding::new("ctrl-shift-s", SaveVariant, None),
        ]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(920.), px(580.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("NORYX Savegame Toolbox".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let view = Manager::new(cx);
                    view.focus.focus(window);
                    view
                })
            },
        );
        if let Err(error) = result.context("Cannot open GPUI window") {
            eprintln!("{error:#}");
            cx.quit();
        }
        cx.activate(true);
    });
    Ok(())
}
