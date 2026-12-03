//! GPUI application state and asynchronous save operations. Presentation lives in ui/views.rs.
use crate::{
    discovery::{self, Discovery, SaveEntry},
    packs::{self, Pack},
    plan, save,
};
use anyhow::Result;
use gpui::{prelude::*, *};
use motion::Control;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};
use theme::Ui;

// Tokens from the user's Immortal color map. Muted text is the font token at 65% opacity.
const HEADER_HEIGHT: f32 = 64.;
const CONTROL_HEIGHT: f32 = 36.;
const CONTROL_RADIUS: f32 = 4.;

const BG: u32 = 0x0D0D10;
const SIDEBAR: u32 = 0x17171C;
const SURFACE: u32 = 0x1E1F25;
const BORDER: u32 = 0x2A2B34;
const TEXT: u32 = 0xEFEFF1;
const MUTED: u32 = 0xEFEFF1A6;
const ACCENT: u32 = 0x0792F1;
const ACCENT_TEXT: u32 = 0x5BB9FA;
const ACCENT_BG: u32 = 0x011A2A;

struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let bytes: &[u8] = match path {
            "noryx-symbol-accent.svg" => include_bytes!("../assets/noryx-symbol-accent.svg"),
            "noryx-symbol-light.svg" => include_bytes!("../assets/noryx-symbol-light.svg"),
            "noryx-wordmark.svg" => include_bytes!("../assets/noryx-wordmark.svg"),
            "refresh.svg" => include_bytes!("../assets/refresh.svg"),
            "noryx-lettering.svg" => include_bytes!("../assets/noryx-lettering.svg"),
            "minimize.svg" => include_bytes!("../assets/minimize.svg"),
            "maximize.svg" => include_bytes!("../assets/maximize.svg"),
            "restore.svg" => include_bytes!("../assets/restore.svg"),
            "close.svg" => include_bytes!("../assets/close.svg"),
            "shield.svg" => include_bytes!("../assets/shield.svg"),
            "info.svg" => include_bytes!("../assets/info.svg"),
            "chevron-down.svg" => include_bytes!("../assets/chevron-down.svg"),
            "mods.svg" => include_bytes!("../assets/mods.svg"),
            "settings.svg" => include_bytes!("../assets/settings.svg"),
            "map-colocation.svg" => include_bytes!("../assets/map-colocation.svg"),
            "map-campus.svg" => include_bytes!("../assets/map-campus.svg"),
            "map-garage.svg" => include_bytes!("../assets/map-garage.svg"),
            "map-basement.svg" => include_bytes!("../assets/map-basement.svg"),
            "spinner.svg" => include_bytes!("../assets/spinner.svg"),
            _ => return Ok(None),
        };
        Ok(Some(std::borrow::Cow::Borrowed(bytes)))
    }
    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok([
            "noryx-symbol-accent.svg",
            "noryx-symbol-light.svg",
            "noryx-wordmark.svg",
            "refresh.svg",
            "noryx-lettering.svg",
            "minimize.svg",
            "maximize.svg",
            "restore.svg",
            "close.svg",
            "shield.svg",
            "info.svg",
            "chevron-down.svg",
            "mods.svg",
            "settings.svg",
            "map-colocation.svg",
            "map-campus.svg",
            "map-garage.svg",
            "map-basement.svg",
            "spinner.svg",
        ]
        .into_iter()
        .map(Into::into)
        .collect())
    }
}

actions!(
    manager,
    [
        Refresh,
        Preview,
        SaveVariant,
        CaptureScreenshot,
        ConfirmUpdate,
        CancelUpdate
    ]
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    ModManager,
    Sandbox,
    Settings,
    Components,
    Diagnostics,
}

impl Page {
    fn visible(self) -> bool {
        cfg!(feature = "preview-tools")
            || matches!(self, Self::ModManager | Self::Sandbox | Self::Settings)
    }
}

struct Manager {
    discovery: Discovery,
    selected_save: Option<PathBuf>,
    loaded: Option<save::Save>,
    installed: Vec<Pack>,
    additions: BTreeSet<String>,
    removals: BTreeSet<String>,
    removal_blocks: BTreeMap<String, String>,
    selected_run: Option<String>,
    plan: Option<plan::Plan>,
    operation: Option<loading::Operation>,
    activity_id: u64,
    activity: crate::progress::Checklist,
    avatars: BTreeMap<String, PathBuf>,
    avatars_enabled: bool,
    settings_section: settings::Section,
    status: String,
    error: bool,
    page: Page,
    previous_page: Option<Page>,
    page_started: Option<std::time::Instant>,
    previous_settings: Option<settings::Section>,
    settings_started: Option<std::time::Instant>,
    previous_library: Option<layout::LibraryPage>,
    library_started: Option<std::time::Instant>,
    after_load_notice: Option<String>,
    focus: FocusHandle,
    creator: creator::Creator,
    ui: Ui,
    preferences: theme::Preferences,
    applied_caption: Option<bool>,
    library_page: layout::LibraryPage,
    library_transition: u64,
    component_input: Entity<input::TextInput>,
    component_choice: bool,
    mod_status_pending: BTreeSet<PathBuf>,
    mod_status_generation: u64,
    scrolls: [scrollbars::ScrollState; 14],
    diagnostics: diagnostics_ui::State,
    scroll_drag: Option<scrollbars::Drag>,
    select: select::State,
    header_press: Option<Point<Pixels>>,
    header_dragged: bool,
    updater: updater::Updater,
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
    fn is_busy(&self) -> bool {
        self.operation.is_some() || self.updater.confirmation.is_some()
    }

    fn new(cx: &mut Context<Self>, appearance: WindowAppearance) -> Self {
        let preferences = theme::Preferences::load();
        let ui = Ui {
            dark: preferences.appearance.dark(appearance),
        };
        cx.set_global(ui);
        let mut manager = Self {
            discovery: Discovery::default(),
            selected_save: None,
            loaded: None,
            installed: Vec::new(),
            additions: BTreeSet::new(),
            removals: BTreeSet::new(),
            removal_blocks: BTreeMap::new(),
            selected_run: None,
            plan: None,
            operation: None,
            activity_id: 0,
            activity: crate::progress::Checklist::default(),
            avatars: BTreeMap::new(),
            avatars_enabled: preferences.avatars,
            settings_section: settings::Section::General,
            status: "Finding Uptime and your save library…".into(),
            error: false,
            page: Page::ModManager,
            previous_page: None,
            page_started: None,
            previous_settings: None,
            settings_started: None,
            previous_library: None,
            library_started: None,
            after_load_notice: None,
            focus: cx.focus_handle(),
            creator: creator::Creator::new(cx),
            ui,
            preferences,
            applied_caption: None,
            library_page: layout::LibraryPage::Savegames,
            library_transition: 0,
            component_input: cx.new(|cx| input::TextInput::new(cx, "My Sandbox")),
            component_choice: false,
            mod_status_pending: BTreeSet::new(),
            mod_status_generation: 0,
            scrolls: std::array::from_fn(|_| scrollbars::ScrollState::new()),
            scroll_drag: None,
            select: select::State::new(cx),
            header_press: None,
            header_dragged: false,
            updater: updater::Updater::default(),
            diagnostics: diagnostics_ui::State::new(cx),
        };
        if cfg!(feature = "preview-tools") {
            manager.watch_diagnostics_inputs(cx);
            manager.diagnostics_timer(cx);
        }
        manager.schedule_updates(cx);
        manager.refresh(cx);
        manager
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        self.mod_status_generation = self.mod_status_generation.wrapping_add(1);
        self.mod_status_pending.clear();
        let progress = self.begin_activity(loading::Operation::Discover, cx);
        self.status = "Refreshing your save library…".into();
        self.error = false;
        self.plan = None;
        let task = cx.background_spawn(async move {
            drop(progress.try_send("Detecting Steam libraries, Uptime and saved snapshots".into()));
            let result = discovery::detect_with_progress(&|message| {
                drop(progress.try_send(message.to_owned()));
            });
            drop(progress.try_send(format!(
                "Found {} snapshots and {} mod locations",
                result.saves.len(),
                result.mods.len()
            )));
            result
        });
        cx.spawn(async move |this, cx| {
            let detected = task.await;
            let _ = this.update(cx, |this, cx| {
                this.discovery = detected;
                this.operation = None;
                this.loaded = None;
                this.installed.clear();
                this.additions.clear();
                this.removals.clear();
                this.removal_blocks.clear();
                this.selected_save = None;
                this.selected_run = None;
                this.browse_library(layout::LibraryPage::Savegames, cx);
                this.status = "Choose a save from the library to manage its mods.".into();
                if this.discovery.game.is_none() {
                    this.status =
                        "Uptime was not found. Open Settings to choose its folder.".into();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn select(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        self.selected_run = self
            .discovery
            .saves
            .iter()
            .find(|e| e.path == path)
            .map(|e| e.thread_id.clone());
        self.selected_save = Some(path.clone());
        self.browse_library(layout::LibraryPage::Snapshots, cx);
        self.loaded = None;
        self.additions.clear();
        self.removals.clear();
        self.removal_blocks.clear();
        self.plan = None;
        self.installed.clear();
        let progress = self.begin_activity(loading::Operation::Read, cx);
        self.error = false;
        self.status = "Reading the save and installed mods…".into();
        let completion_notice = self.after_load_notice.take();
        let roots = self.discovery.mods.clone();
        let task = cx.background_spawn(async move {
            drop(progress.try_send("Reading saved mod registrations and world summary".into()));
            crate::progress::phase(
                &|message| {
                    drop(progress.try_send(message.to_owned()));
                },
                "read",
                "Reading saved registrations",
            );
            let save = save::read(&path)?;
            crate::progress::phase(
                &|message| {
                    drop(progress.try_send(message.to_owned()));
                },
                "scan",
                "Scanning installed packages",
            );
            let installed = packs::scan_roots_with_progress(&roots, &|message| {
                drop(progress.try_send(message.to_owned()));
            });
            let mut blocks = BTreeMap::new();
            if let Ok(packs) = &installed {
                crate::progress::phase(
                    &|message| {
                        drop(progress.try_send(message.to_owned()));
                    },
                    "references",
                    "Checking saved equipment references",
                );
                for active in &save.active {
                    drop(progress.try_send(format!("Checking saved references: {}", active.id)));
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
                this.operation = None;
                match result {
                    Ok((save, installed, blocks)) => {
                        if let Some(entry) = this.discovery.saves.iter_mut().find(|entry| Some(&entry.path) == this.selected_save.as_ref()) {
                            entry.modded = crate::library::modded_marker(&save);
                        }
                        this.loaded = Some(save);
                        this.removal_blocks = blocks;
                        match installed {
                            Ok(packs) => { this.installed = packs; this.status = completion_notice.unwrap_or_else(|| "Choose additions or remove unused hardware mods. Preview before saving a new variant.".into()); this.load_avatars(cx); }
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
        if self.is_busy()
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
        if self.is_busy()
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
        if self.is_busy() || (self.additions.is_empty() && self.removals.is_empty()) {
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
        let progress = self.begin_activity(loading::Operation::Review, cx);
        self.error = false;
        self.status = "Validating packages, versions and dependencies…".into();
        let task = cx.background_spawn(async move {
            plan::prepare_changes_with_progress(
                &source,
                &sdk,
                &installed,
                &ids,
                &removals,
                &|message| {
                    drop(progress.try_send(message.to_owned()));
                },
            )
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.operation = None;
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
        if self.is_busy() || self.plan.is_none() {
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
        let progress = self.begin_activity(loading::Operation::Save, cx);
        self.status = "Creating your new variant and original backup…".into();
        let task = cx.background_spawn(async move {
            plan::commit_with_progress(&plan, &output, Some(&title), &|message| {
                drop(progress.try_send(message.to_owned()));
            })
            .map(|_| output)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.operation = None;
                match result {
                    Ok(path) => {
                        this.after_load_notice = Some("New variant saved beside the original. Enable additions in Uptime before loading it. Original untouched.".into());
                        this.additions.clear();
                        this.removals.clear();
                        let mut entry = discovery::external_save(path.clone());
                        entry.modded = Some(true);
                        this.discovery.saves.insert(0, entry);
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
                        let sdk = crate::platform::validator(&path);
                        if sdk.is_file() {
                            this.creator.invalidate();
                            this.discovery.game = Some(path);
                            this.discovery.sdk = Some(sdk);
                        } else {
                            this.fail(anyhow::anyhow!(
                                "That folder does not contain the native Uptime SDK validator for this platform"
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
}

mod capture;
mod components;
mod creator;
#[cfg(windows)]
mod diagnostics_ui;
#[cfg(not(windows))]
#[path = "ui/diagnostics_unavailable.rs"]
mod diagnostics_ui;
mod input;
mod layout;
mod library_view;
mod loading;
mod mod_cards;
mod motion;
mod scrollbars;
mod select;
mod settings;
mod theme;
mod update_confirmation;
mod updater;
mod views;
mod widgets;
impl Render for Manager {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_theme(window, cx);
        let ui = self.ui;
        div()
            .id("toolbox")
            .when(self.updater.confirmation.is_some(), |root| {
                root.key_context("UpdateConfirmation")
            })
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .gap_0()
            .bg(ui.rgb(SIDEBAR))
            .text_color(ui.rgb(TEXT))
            .font_family("Segoe UI")
            .track_focus(&self.focus)
            .on_mouse_move(cx.listener(Self::move_scrollbar))
            .capture_any_mouse_down(cx.listener(Self::press_header))
            .on_mouse_move(cx.listener(Self::move_header))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.header_press = None;
                    this.finish_scrollbar(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.header_press = None;
                    this.finish_scrollbar(cx);
                }),
            )
            .on_action(cx.listener(|this, _: &Refresh, _, cx| this.refresh(cx)))
            .on_action(cx.listener(|this, _: &Preview, _, cx| {
                if this.page == Page::ModManager {
                    this.preview(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SaveVariant, _, cx| {
                if this.page == Page::ModManager {
                    this.save_variant(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CaptureScreenshot, window, cx| {
                this.capture_screenshot(window, cx)
            }))
            .on_action(cx.listener(|this, _: &ConfirmUpdate, _, cx| this.confirm_update(cx)))
            .on_action(cx.listener(|this, _: &CancelUpdate, _, cx| this.cancel_update(cx)))
            .child(self.top_menu(window, cx))
            .child(
                div()
                    .flex_1()
                    .px_2()
                    .pb_2()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .flex()
                    .child(motion::crossfade(
                        self.previous_page
                            .filter(|_| motion::active(self.page_started))
                            .map(|page| self.workspace_page(page, cx).into_any_element()),
                        self.workspace_page(self.page, cx).into_any_element(),
                        self.page_started,
                        ui.rgb(SIDEBAR),
                        true,
                    )),
            )
            .children(self.select_popup(cx))
            .children(self.update_confirmation(cx))
            .children(
                self.operation
                    .map(|operation| self.loading_overlay(operation, cx)),
            )
    }
}

pub fn run() -> Result<()> {
    let startup_error = std::rc::Rc::new(std::cell::RefCell::new(None::<String>));
    let error = startup_error.clone();
    Application::new()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            input::bind(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-r", Refresh, None),
                KeyBinding::new("enter", ConfirmUpdate, Some("UpdateConfirmation")),
                KeyBinding::new("escape", CancelUpdate, Some("UpdateConfirmation")),
                KeyBinding::new("ctrl-shift-f12", CaptureScreenshot, None),
                KeyBinding::new("ctrl-enter", Preview, None),
                KeyBinding::new("ctrl-shift-s", SaveVariant, None),
            ]);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let bounds = Bounds::centered(None, size(px(1440.), px(860.)), cx);
            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(1120.), px(640.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("NORYX | Uptime Tools".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    window_decorations: if cfg!(target_os = "linux") {
                        Some(WindowDecorations::Client)
                    } else {
                        None
                    },
                    is_movable: true,
                    is_minimizable: true,
                    is_resizable: true,
                    app_id: Some("NORYX.UptimeTools".into()),
                    ..Default::default()
                },
                |window, cx| {
                    cx.new(|cx| {
                        let view = Manager::new(cx, window.appearance());
                        cx.observe_window_appearance(window, |this, window, cx| {
                            this.applied_caption = None;
                            this.sync_theme(window, cx);
                            cx.notify();
                        })
                        .detach();
                        view.focus.focus(window);
                        view
                    })
                },
            );
            let configured = opened.and_then(|handle| {
                handle
                    .update(cx, |this, window, cx| {
                        crate::native_window::configure(window)?;
                        crate::update::test_mode::ui_ready()?;
                        this.applied_caption = None;
                        this.sync_theme(window, cx);
                        Ok(())
                    })
                    .and_then(|value| value)
            });
            if let Err(failure) = configured {
                *error.borrow_mut() = Some(format!("{failure:#}"));
                cx.quit();
                return;
            }
            cx.activate(true);
        });
    if let Some(error) = startup_error.borrow_mut().take() {
        anyhow::bail!(error);
    }
    Ok(())
}

#[cfg(test)]
mod public_navigation_tests {
    use super::Page;
    #[test]
    fn public_navigation_excludes_preview_pages_unless_explicitly_built() {
        for page in [Page::ModManager, Page::Settings, Page::Sandbox] {
            assert!(page.visible());
        }
        for page in [Page::Diagnostics, Page::Components] {
            assert_eq!(page.visible(), cfg!(feature = "preview-tools"));
        }
    }
}
