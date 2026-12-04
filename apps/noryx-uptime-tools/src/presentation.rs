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
use noryx_ui::tokens::*;

use noryx_ui::Assets;

actions!(
    manager,
    [
        Refresh,
        Preview,
        SaveVariant,
        CaptureScreenshot,
        ConfirmUpdate,
        CancelUpdate,
        CancelFolder,
        BrowseFolder
    ]
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    ModManager,
    Sandbox,
    Settings,
    Diagnostics,
    Updates,
}

impl Page {
    fn visible(self) -> bool {
        cfg!(feature = "diagnostics")
            || matches!(
                self,
                Self::ModManager | Self::Sandbox | Self::Settings | Self::Updates
            )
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
    folder_picker: Option<folder_picker::Picker>,
    folder_sequence: u64,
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
    library_search: Entity<input::TextInput>,
    library_query: String,
    mod_status_pending: BTreeSet<PathBuf>,
    mod_status_generation: u64,
    scrolls: [scrollbars::ScrollState; 16],
    diagnostics: diagnostics_ui::State,
    select: select::State,
    header: noryx_ui::header::HeaderGesture,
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
        self.operation.is_some() || self.folder_picker.is_some()
    }

    fn new(cx: &mut Context<Self>, appearance: WindowAppearance) -> Self {
        let mut manager = Self::with_preferences(cx, appearance, theme::Preferences::load());
        if cfg!(feature = "diagnostics") {
            manager.watch_diagnostics_inputs(cx);
            manager.diagnostics_timer(cx);
        }
        manager.schedule_updates(cx);
        manager.refresh(cx);
        manager
    }

    fn with_preferences(
        cx: &mut Context<Self>,
        appearance: WindowAppearance,
        preferences: theme::Preferences,
    ) -> Self {
        let ui = Ui(noryx_ui::Theme::new(
            preferences.appearance.dark(appearance),
            noryx_ui::Accent::Blue,
        ));
        ui.install(cx);
        let library_search =
            cx.new(|cx| input::TextInput::new(cx, "").with_placeholder("Search savegames…"));
        cx.observe(&library_search, |this, search, cx| {
            let query: String = search.read(cx).value().trim().chars().take(256).collect();
            if this.library_query != query {
                this.library_query = query;
                this.scroll_to_start(scrollbars::Area::Groups);
                cx.notify();
            }
        })
        .detach();
        Self {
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
            folder_picker: None,
            folder_sequence: 0,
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
            library_search,
            library_query: String::new(),
            mod_status_pending: BTreeSet::new(),
            mod_status_generation: 0,
            scrolls: std::array::from_fn(|_| scrollbars::ScrollState::new()),
            select: select::State::new(cx),
            header: noryx_ui::header::HeaderGesture::default(),
            updater: updater::Updater::default(),
            diagnostics: diagnostics_ui::State::new(cx),
        }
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
        let activity_id = self.activity_id;
        let minimum_display = cx.background_executor().timer(loading::MINIMUM_DISPLAY);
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
            let result = loading::present_activity(task, minimum_display).await;
            let _ = this.update(cx, |this, cx| {
                if this.activity_id != activity_id
                    || !matches!(this.operation, Some(loading::Operation::Read))
                {
                    return;
                }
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

    fn choose_folder(&mut self, game: bool, window: &mut Window, cx: &mut Context<Self>) {
        if cfg!(target_os = "linux") {
            self.open_folder_picker(game, window, cx);
            return;
        }
        let dialog = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select folder".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = dialog.await;
            drop(this.update(cx, |this, cx| {
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.first()
                            && let Err(error) = this.apply_folder(path.clone(), game, cx)
                        {
                            this.fail(error);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => this.fail(error.context("Could not open the folder dialog")),
                    Err(error) => {
                        this.fail(anyhow::anyhow!("Folder dialog did not complete: {error}"))
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }
}

mod capture;
mod creator;
#[cfg(windows)]
mod diagnostics_ui;
#[cfg(not(windows))]
#[path = "presentation/diagnostics_unavailable.rs"]
mod diagnostics_ui;
mod folder_picker;
mod navigation;
mod status_bar;
use noryx_ui::input;
mod layout;
#[cfg(windows)]
mod layout_check;
mod library_view;
mod loading;
mod mod_cards;
use noryx_ui::motion;
mod scrollbars;
mod select;
mod settings;
mod theme;
mod update_page;
mod updater;
#[cfg(all(test, target_os = "linux"))]
mod updater_regression;
mod views;
mod widgets;
impl Render for Manager {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_theme(window, cx);
        let ui = self.ui;
        let surface = div()
            .id("toolbox")
            .when(self.page == Page::Updates, |root| {
                root.key_context("UpdatePage")
            })
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .gap_0()
            .bg(ui.rgb(SIDEBAR))
            .text_color(ui.rgb(TEXT))
            .font_family(self.ui.font_family())
            .track_focus(&self.focus)
            .capture_any_mouse_down(cx.listener(Self::press_header))
            .on_mouse_move(cx.listener(Self::move_header))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.header.release();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.header.release();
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
            .child(self.status_bar())
            .children(self.select_popup(cx))
            .children(self.folder_dialog(cx))
            .children(
                self.operation
                    .map(|operation| self.loading_overlay(operation, cx)),
            );
        noryx_ui::shell::surface(surface, window)
    }
}

#[cfg(windows)]
mod release_capture;

pub fn run() -> Result<()> {
    run_internal(None, None)
}
#[cfg(windows)]
pub fn run_layout_check(folder: PathBuf) -> Result<()> {
    anyhow::ensure!(
        folder.is_absolute() && folder.is_dir() && std::fs::read_dir(&folder)?.next().is_none(),
        "Layout audit needs an empty absolute output directory"
    );
    run_internal(Some(folder), None)
}
#[cfg(windows)]
pub fn run_release_capture(assets: PathBuf, folder: PathBuf) -> Result<()> {
    anyhow::ensure!(
        folder.is_absolute() && folder.is_dir() && std::fs::read_dir(&folder)?.next().is_none(),
        "Capture needs an empty absolute output directory"
    );
    run_internal(Some(folder), Some(assets))
}
fn run_internal(audit_folder: Option<PathBuf>, release_assets: Option<PathBuf>) -> Result<()> {
    #[cfg(windows)]
    let mut fixture = release_assets
        .as_deref()
        .map(release_capture::Fixture::load)
        .transpose()?;
    #[cfg(windows)]
    let release_mode = fixture.is_some();
    #[cfg(not(windows))]
    let _ = release_assets;
    let startup_error = std::rc::Rc::new(std::cell::RefCell::new(None::<String>));
    let error = startup_error.clone();
    Application::new()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if let Err(failure) = noryx_ui::install_fonts(cx) {
                *error.borrow_mut() = Some(format!("Cannot load bundled font: {failure:#}"));
                cx.quit();
                return;
            }
            input::bind(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-r", Refresh, None),
                KeyBinding::new("escape", CancelFolder, Some("FolderPicker")),
                KeyBinding::new("enter", BrowseFolder, Some("FolderPicker")),
                KeyBinding::new("escape", CancelUpdate, Some("UpdatePage")),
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
            let display = cx.primary_display();
            let preferred = size(px(1600.), px(900.));
            let bounds = display
                .as_ref()
                .and_then(|display| {
                    noryx_ui::placement::fit_window(
                        noryx_ui::placement::primary_work_area(display.bounds()),
                        preferred,
                    )
                })
                .unwrap_or_else(|| Bounds::centered(None, preferred, cx));
            let minimum = size(
                bounds.size.width.min(px(1120.)),
                bounds.size.height.min(px(640.)),
            );
            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    display_id: display.map(|display| display.id()),
                    focus: audit_folder.is_none(),
                    window_background: noryx_ui::shell::background(),
                    window_min_size: Some(minimum),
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
                        #[cfg(windows)]
                        let view = if let Some(fixture) = fixture.take() {
                            release_capture::manager(
                                fixture,
                                audit_folder.as_ref().expect("Capture directory"),
                                cx,
                            )
                        } else if audit_folder.is_some() {
                            layout_check::manager(cx)
                        } else {
                            Manager::new(cx, window.appearance())
                        };
                        #[cfg(not(windows))]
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
            let mut audit_handle = None;
            let configured = opened.and_then(|handle| {
                audit_handle = Some(handle);
                handle
                    .update(cx, |this, window, cx| {
                        crate::native_window::configure(window)?;
                        if audit_folder.is_none() {
                            crate::update::test_mode::ui_ready()?;
                        }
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
            if let Some(folder) = audit_folder {
                #[cfg(windows)]
                if release_mode {
                    release_capture::schedule(
                        audit_handle.expect("Configured capture window"),
                        folder,
                        cx,
                    );
                } else {
                    layout_check::schedule(
                        audit_handle.expect("Configured audit window"),
                        folder,
                        cx,
                    );
                }
                #[cfg(not(windows))]
                let _ = folder;
            } else {
                cx.activate(true);
            }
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
        assert_eq!(Page::Diagnostics.visible(), cfg!(feature = "diagnostics"));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod selection_regression;

#[cfg(all(test, target_os = "linux"))]
mod search_regression;
