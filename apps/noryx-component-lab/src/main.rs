#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use gpui::{prelude::*, *};
use noryx_ui::{
    Accent, Assets, Theme, Tone, Typography, input,
    scroll::{Area, ScrollState},
    tokens::*,
};
use noryx_uptime_ui::UptimeComponents;
use std::{cell::Cell, rc::Rc};
#[cfg(windows)]
mod audit;
mod catalog;
mod icons;
mod pages;
mod sidebar_examples;
use pages::Section;
#[derive(Clone, Copy, PartialEq)]
enum Menu {
    Example,
    Appearance,
    Typeface,
}
impl Menu {
    fn index(self) -> usize {
        match self {
            Self::Example => 0,
            Self::Appearance => 1,
            Self::Typeface => 2,
        }
    }
}
struct Lab {
    section: Section,
    app_specific: bool,
    search: Entity<input::TextInput>,
    _search_watch: Subscription,

    icons: Entity<icons::Browser>,
    _icon_appearance_watch: Subscription,
    catalog: Entity<catalog::Catalog>,
    size_catalogs: Vec<Entity<catalog::Catalog>>,
    appearance: usize,
    applied_theme: Option<Theme>,
    typography: Typography,
    on: bool,
    clicks: usize,
    demo_navigation: usize,
    demo_sidebar: usize,
    demo_sidebars: [usize; 2],
    sidebar_scrolls: [ScrollState; 2],
    text_sizes: [Entity<input::TextInput>; 5],
    sample_scroll: [ScrollState; 2],
    choice: bool,
    example: usize,
    open: Option<Menu>,
    anchors: [Rc<Cell<Bounds<Pixels>>>; 3],
    input: Entity<input::TextInput>,
    scroll: ScrollState,
    nav_scroll: ScrollState,
    header: noryx_ui::header::HeaderGesture,
    focus: FocusHandle,
}
impl Lab {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut lab = Self::base(window, cx);
        lab.show_section(lab.section, cx);
        lab
    }
    fn base(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search =
            cx.new(|cx| input::TextInput::new(cx, "").with_placeholder("Search components…"));
        let search_watch = cx.observe(&search, |this, _, cx| {
            this.nav_scroll.scroll_to_start();
            cx.notify();
        });
        let focus = cx.focus_handle();
        focus.focus(window);
        let catalog = cx.new(|cx| catalog::Catalog::new(window, cx));
        let icons = cx.new(icons::Browser::new);
        let icon_appearance_watch =
            cx.subscribe(&icons, |this, _, _: &icons::AppearanceToggle, cx| {
                this.appearance = if this.applied_theme.is_some_and(|ui| ui.dark) {
                    1
                } else {
                    2
                };
                cx.notify();
            });
        let size_catalogs = noryx_ui::ControlSize::ALL
            .into_iter()
            .map(|size| {
                if size == noryx_ui::ControlSize::Default {
                    catalog.clone()
                } else {
                    cx.new(|cx| catalog::Catalog::new_sized(size, window, cx))
                }
            })
            .collect();
        Self {
            section: Section::first(false),
            app_specific: false,
            search,
            _search_watch: search_watch,
            catalog,
            size_catalogs,
            icons,
            _icon_appearance_watch: icon_appearance_watch,
            appearance: 0,
            applied_theme: None,
            typography: Typography::Exo2,
            on: true,
            clicks: 0,
            demo_navigation: 0,
            demo_sidebar: 0,
            demo_sidebars: [0; 2],
            sidebar_scrolls: std::array::from_fn(|_| ScrollState::new()),
            text_sizes: std::array::from_fn(|index| {
                cx.new(|cx| {
                    input::TextInput::new(cx, "Example value")
                        .with_size(noryx_ui::ControlSize::ALL[index])
                })
            }),
            sample_scroll: std::array::from_fn(|_| ScrollState::new()),
            choice: false,
            example: 0,
            open: None,
            anchors: std::array::from_fn(|_| Rc::new(Cell::new(Bounds::default()))),
            input: cx.new(|cx| input::TextInput::new(cx, "Example title")),
            scroll: ScrollState::new(),
            nav_scroll: ScrollState::new(),
            header: Default::default(),
            focus,
        }
    }
    fn show_section(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.open = None;
        self.scroll.scroll_to_start();
        if let Section::Advanced(kind) = section {
            for state in std::iter::once(&self.catalog).chain(
                self.size_catalogs
                    .iter()
                    .filter(|state| **state != self.catalog),
            ) {
                state.update(cx, |catalog, cx| {
                    catalog.kind = kind;
                    cx.notify();
                });
            }
        }
        cx.notify();
    }
    fn theme(&self, window: &Window) -> Theme {
        let dark = match self.appearance {
            1 => false,
            2 => true,
            _ => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        Theme::new(dark, Accent::Blue).with_typography(self.typography)
    }
    fn options(menu: Menu) -> &'static [&'static str] {
        match menu {
            Menu::Example => &["First option", "Second option", "Third option"],
            Menu::Appearance => &["System", "Light", "Dark"],
            Menu::Typeface => &["Exo 2", "System UI"],
        }
    }
    fn selected(&self, menu: Menu) -> usize {
        match menu {
            Menu::Example => self.example,
            Menu::Appearance => self.appearance,
            Menu::Typeface => usize::from(self.typography == Typography::System),
        }
    }
    fn select(&self, ui: Theme, menu: Menu, cx: &Context<Self>) -> noryx_ui::Control {
        let anchor = self.anchors[menu.index()].clone();
        ui.select_trigger(
            SharedString::from(format!("lab-select-{}", menu.index())),
            Self::options(menu)[self.selected(menu)],
            self.open == Some(menu),
        )
        .child(
            canvas(move |bounds, _, _| anchor.set(bounds), |_, _, _, _| {})
                .absolute()
                .inset_0(),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open = if this.open == Some(menu) {
                None
            } else {
                Some(menu)
            };
            cx.notify();
        }))
    }
    fn popup(&self, ui: Theme, cx: &Context<Self>) -> Option<Deferred> {
        let menu = self.open?;
        let anchor = self.anchors[menu.index()].get();
        let mut items = ui
            .island()
            .id("lab-select-menu")
            .w(px(180.))
            .p_1()
            .flex()
            .flex_col()
            .gap(px(2.))
            .border_1()
            .border_color(ui.rgb(BORDER))
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.open = None;
                cx.notify();
            }));
        for (index, title) in Self::options(menu).iter().enumerate() {
            items = items.child(
                ui.select_option(
                    SharedString::from(format!("lab-option-{index}")),
                    *title,
                    self.selected(menu) == index,
                    false,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    match menu {
                        Menu::Example => this.example = index,
                        Menu::Appearance => this.appearance = index,
                        Menu::Typeface => {
                            this.typography = if index == 0 {
                                Typography::Exo2
                            } else {
                                Typography::System
                            }
                        }
                    }
                    this.open = None;
                    cx.notify();
                })),
            );
        }
        Some(
            deferred(
                anchored()
                    .position(point(anchor.left(), anchor.bottom() + px(4.)))
                    .snap_to_window_with_margin(px(8.))
                    .child(noryx_ui::motion::popup_fade("lab-select-appear", items)),
            )
            .with_priority(10),
        )
    }
    fn caption(&self, ui: Theme, window: &Window, cx: &Context<Self>) -> Div {
        let mut controls = div()
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_start()
            .gap(px(4.))
            .px(px(8.))
            .pt(px(8.));
        for (id, icon, action) in [
            (
                "lab-min",
                "minimize.svg",
                noryx_ui::window::Action::Minimize,
            ),
            (
                "lab-max",
                if window.is_maximized() {
                    "restore.svg"
                } else {
                    "maximize.svg"
                },
                noryx_ui::window::Action::ToggleMaximize,
            ),
            ("lab-close", "close.svg", noryx_ui::window::Action::Close),
        ] {
            let label = match action {
                noryx_ui::window::Action::Minimize => "Minimize",
                noryx_ui::window::Action::ToggleMaximize => {
                    if window.is_maximized() {
                        "Restore"
                    } else {
                        "Maximize"
                    }
                }
                noryx_ui::window::Action::Close => "Close",
            };
            controls = controls.child(noryx_ui::tooltip::text(
                SharedString::from(format!("{id}-tip")),
                label,
                ui.caption_button(id, icon, action == noryx_ui::window::Action::Close)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.header.release();
                        if let Err(error) = noryx_ui::window::request_action(window, action) {
                            eprintln!("{error:#}");
                        }
                        cx.stop_propagation();
                    })),
            ));
        }
        controls
    }
}
impl Render for Lab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = self.theme(window);
        if self.applied_theme != Some(ui) {
            drop(noryx_ui::window::appearance(
                window,
                ui.dark,
                ui.canvas(),
                ui.foreground(),
            ));
            noryx_ui::catalog::apply_theme(ui, window, cx);
            self.applied_theme = Some(ui);
        }
        cx.set_global(ui);
        let mut nav = div().flex().h_full().items_center().gap_1();
        for (target, id, label, icon) in [
            (Section::Buttons, "lab-components", "Components", "mods.svg"),
            (Section::Icons, "lab-icons", "Icons", "mods.svg"),
            (
                Section::Savegames,
                "lab-app-components",
                "App-specific components",
                "map-campus.svg",
            ),
            (
                Section::Settings,
                "lab-settings",
                "Settings",
                "settings.svg",
            ),
        ] {
            let active = if matches!(target, Section::Settings | Section::Icons) {
                self.section == target
            } else if target == Section::Savegames {
                self.app_specific && !matches!(self.section, Section::Settings | Section::Icons)
            } else {
                !self.app_specific && !matches!(self.section, Section::Settings | Section::Icons)
            };
            nav = nav.child(
                ui.navigation_item(id, label, icon, active)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !this.header.dragged {
                            this.open_area(target, cx);
                            this.open = None;
                            this.focus.focus(window);
                            this.scroll.scroll_to_start();
                            cx.notify();
                        }
                    })),
            );
        }
        let mut sections = div().id("lab-sections").flex().flex_col().gap_1();
        let query = self.search.read(cx).value().to_lowercase();
        let mut routes = Section::ALL
            .into_iter()
            .filter(|section| section.app_specific() == self.app_specific)
            .filter(|section| section.data().0.to_lowercase().contains(query.trim()))
            .collect::<Vec<_>>();
        routes.sort_by_key(|section| section.data().0.to_lowercase());
        let route_count = routes.len();
        if self.app_specific {
            sections = sections.child(ui.meta("NORYX | Uptime Tools").p_2());
        }
        for (index, section) in routes.into_iter().enumerate() {
            let (title, _, icon) = section.data();
            sections = sections.child(
                noryx_ui::sidebar::SidebarItem::new(
                    SharedString::from(format!("component-{index}")),
                    title,
                )
                .icon_path(icon)
                .selected(self.section == section)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_section(section, cx);
                    this.focus.focus(window);
                    this.scroll.scroll_to_start();
                    cx.notify();
                })),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(ui.rgb(SIDEBAR))
            .text_color(ui.rgb(TEXT))
            .font_family(ui.font_family())
            .track_focus(&self.focus)
            .capture_any_mouse_down(cx.listener(|this, event, window, cx| {
                match this.header.press(event, window) {
                    Ok(true) => cx.stop_propagation(),
                    Ok(false) => {}
                    Err(error) => eprintln!("{error:#}"),
                }
            }))
            .on_mouse_move(cx.listener(|this, event, window, cx| {
                match this.header.move_pointer(event, window) {
                    Ok(true) => cx.stop_propagation(),
                    Ok(false) => {}
                    Err(error) => eprintln!("{error:#}"),
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.header.release()),
            )
            .child(
                div()
                    .h(px(HEADER_HEIGHT))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(ui.brand(
                        SIDEBAR_WIDTH + 8.,
                        None,
                        "Component Library",
                        env!("CARGO_PKG_VERSION"),
                    ))
                    .child(nav)
                    .child(div().flex_1())
                    .child(self.caption(ui, window, cx)),
            )
            .child(
                div()
                    .px_2()
                    .pb_2()
                    .flex()
                    .gap_2()
                    .flex_1()
                    .min_h_0()
                    .when(self.section == Section::Icons, |workspace| {
                        workspace.child(self.icons.clone())
                    })
                    .when(self.section != Section::Icons, |workspace| {
                        workspace
                            .child(
                                noryx_ui::sidebar::Sidebar::new("lab-navigation", &self.nav_scroll)
                                    .header(ui.section_title(
                                        if self.app_specific {
                                            "Uptime Tools"
                                        } else {
                                            "Components"
                                        },
                                        route_count,
                                        None,
                                    ))
                                    .toolbar(ui.island().p_2().child(self.search.clone()))
                                    .content(sections),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        ui.island().px_5().py_4().child(
                                            div()
                                                .flex()
                                                .items_start()
                                                .gap_4()
                                                .child(
                                                    ui.heading(
                                                        self.section.data().0,
                                                        self.section.data().1,
                                                    )
                                                    .flex_1()
                                                    .min_w_0(),
                                                )
                                                .child(self.appearance_toggle(ui, cx)),
                                        ),
                                    )
                                    .child(
                                        self.scroll.view(
                                            ui,
                                            Area::Components,
                                            div()
                                                .id("lab-content")
                                                .overflow_y_scroll()
                                                .flex()
                                                .flex_col()
                                                .gap_2()
                                                .child(self.body(ui, cx).flex_shrink_0()),
                                        ),
                                    ),
                            )
                    }),
            )
            .child(
                ui.status_bar()
                    .child(ui.status_badge("COMPONENT LAB", None).w(px(SIDEBAR_WIDTH)))
                    .child(ui.status_badge("READY", None))
                    .child(ui.status_spacer())
                    .child(ui.status_badge(self.section.data().0.to_uppercase(), None)),
            )
            .children(self.popup(ui, cx))
            .children(noryx_ui::catalog::Root::render_dialog_layer(window, cx))
            .children(noryx_ui::catalog::Root::render_sheet_layer(window, cx))
            .children(noryx_ui::catalog::Root::render_notification_layer(
                window, cx,
            ))
    }
}
fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--verify-assets") {
        println!(
            "{}",
            serde_json::json!({"product":"NORYX | Component Lab","version":env!("CARGO_PKG_VERSION"),"shared_library":"noryx-ui","accent":"#0792F1","components":Section::ALL.len(),"icons":noryx_ui::icons::IconName::ALL.len(),"icon_categories":noryx_ui::icons::CATEGORIES.len(),"game_access":false,"font_license":noryx_ui::FONT_LICENSE.contains("SIL OPEN FONT LICENSE")})
        );
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--licenses") {
        println!(
            "{}\n{}\n{}",
            include_str!(concat!(env!("OUT_DIR"), "/licenses.txt")),
            noryx_ui::catalog::ICON_NOTICES,
            noryx_ui::icons::LICENSE
        );
        return Ok(());
    }
    let audit_folder = if std::env::args().nth(1).as_deref() == Some("--ui-layout-check") {
        let folder = std::path::PathBuf::from(
            std::env::args()
                .nth(2)
                .ok_or_else(|| anyhow::anyhow!("Audit output directory missing"))?,
        );
        anyhow::ensure!(
            folder.is_absolute() && folder.is_dir() && std::fs::read_dir(&folder)?.next().is_none(),
            "Audit requires an empty absolute output directory"
        );
        Some(folder)
    } else {
        None
    };
    Application::new()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if let Err(error) = noryx_ui::install_fonts(cx) {
                eprintln!("{error:#}");
                cx.quit();
                return;
            }
            noryx_ui::catalog::init(cx);
            input::bind(cx);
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
                    focus: audit_folder.is_none(),
                    titlebar: Some(TitlebarOptions {
                        title: Some("NORYX | Component Lab".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    window_min_size: Some(size(px(1000.), px(680.))),
                    is_resizable: true,
                    app_id: Some("NORYX.ComponentLab".into()),
                    ..Default::default()
                },
                |window, cx| {
                    let lab = cx.new(|cx| {
                        let mut lab = Lab::new(window, cx);
                        if audit_folder.is_some()
                            && std::env::args().any(|arg| arg == "--system-font")
                        {
                            lab.typography = Typography::System;
                        }
                        lab
                    });
                    cx.new(|cx| noryx_ui::catalog::Root::new(lab, window, cx))
                },
            );
            let mut audit_handle = None;
            match opened.and_then(|handle| {
                audit_handle = Some(handle);
                handle
                    .update(cx, |_, window, _| noryx_ui::window::configure(window))
                    .and_then(|result| result)
            }) {
                Ok(()) => {
                    if let Some(folder) = audit_folder {
                        #[cfg(windows)]
                        if std::env::args().nth(3).as_deref() == Some("--icons-only") {
                            icons::audit::schedule(
                                audit_handle.expect("Configured Icons audit window"),
                                folder,
                                cx,
                            );
                        } else {
                            audit::schedule(
                                audit_handle.expect("Configured component audit window"),
                                folder,
                                std::env::args().nth(3).as_deref() == Some("--overlays-only"),
                                cx,
                            );
                        }
                        #[cfg(not(windows))]
                        {
                            let _ = folder;
                            cx.quit();
                        }
                    } else {
                        cx.activate(true);
                    }
                }
                Err(error) => {
                    eprintln!("{error:#}");
                    cx.quit();
                }
            }
        });
    Ok(())
}

impl Lab {
    fn appearance_toggle(&self, ui: Theme, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .child(ui.label("Light", if ui.dark { MUTED } else { TEXT }, FONT_META))
            .child(
                ui.switch("lab-appearance-toggle", ui.dark, true)
                    .debug_selector(|| "lab-appearance-toggle".into())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.appearance = if ui.dark { 1 } else { 2 };
                        cx.notify();
                    })),
            )
            .child(ui.label("Dark", if ui.dark { TEXT } else { MUTED }, FONT_META))
    }
}

impl Lab {
    fn open_area(&mut self, target: Section, cx: &mut Context<Self>) {
        self.search
            .update(cx, |search, cx| search.set_value("", cx));
        self.nav_scroll.scroll_to_start();
        self.app_specific = target == Section::Savegames;
        self.show_section(
            if matches!(target, Section::Settings | Section::Icons) {
                target
            } else {
                Section::first(self.app_specific)
            },
            cx,
        );
    }
}
