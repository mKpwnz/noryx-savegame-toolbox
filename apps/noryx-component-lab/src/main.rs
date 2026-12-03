#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use gpui::{prelude::*, *};
use noryx_ui::{
    Accent, Assets, Theme, Tone, Typography, input,
    scroll::{Area, ScrollState},
    tokens::*,
};
use std::{cell::Cell, rc::Rc};
#[cfg(windows)]
mod audit;
mod pages;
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
    appearance: usize,
    applied_theme: Option<Theme>,
    typography: Typography,
    on: bool,
    clicks: usize,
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
        let focus = cx.focus_handle();
        focus.focus(window);
        Self {
            section: Section::Buttons,
            appearance: 0,
            applied_theme: None,
            typography: Typography::Exo2,
            on: true,
            clicks: 0,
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
    fn theme(&self, window: &Window) -> Theme {
        let dark = match self.appearance {
            1 => false,
            2 => true,
            _ => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        Theme::new(dark, Accent::Lime).with_typography(self.typography)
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
                    .child(items),
            )
            .with_priority(10),
        )
    }
    fn caption(&self, ui: Theme, window: &Window, cx: &Context<Self>) -> Div {
        let mut controls = div().h_full().flex_shrink_0().flex().items_start();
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
            controls = controls.child(
                ui.caption_button(id, icon, action == noryx_ui::window::Action::Close)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.header.release();
                        if let Err(error) = noryx_ui::window::request_action(window, action) {
                            eprintln!("{error:#}");
                        }
                        cx.stop_propagation();
                    })),
            );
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
            self.applied_theme = Some(ui);
        }
        cx.set_global(ui);
        let mut nav = div().flex().h_full().items_center().gap_1();
        for (target, id, label, icon) in [
            (Section::Buttons, "lab-components", "Components", "mods.svg"),
            (
                Section::Settings,
                "lab-settings",
                "Settings",
                "settings.svg",
            ),
        ] {
            let active = if target == Section::Settings {
                self.section == target
            } else {
                self.section != Section::Settings
            };
            nav = nav.child(
                ui.navigation_item(id, label, icon, active)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !this.header.dragged {
                            if target == Section::Settings || this.section == Section::Settings {
                                this.section = target;
                            }
                            this.open = None;
                            this.focus.focus(window);
                            this.scroll.scroll_to_start();
                            cx.notify();
                        }
                    })),
            );
        }
        let mut sections = div()
            .id("lab-sections")
            .flex()
            .flex_col()
            .gap_1()
            .overflow_y_scroll();
        for (index, section) in Section::ALL.into_iter().enumerate() {
            let (title, _, icon) = section.data();
            sections = sections.child(
                ui.compact_sidebar_item(
                    SharedString::from(format!("component-{index}")),
                    title,
                    icon,
                    self.section == section,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.section = section;
                    this.open = None;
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
                    .child(
                        ui.column(SIDEBAR_WIDTH, "lab-navigation")
                            .child(ui.section_title("Components", Section::ALL.len(), None))
                            .child(
                                self.nav_scroll
                                    .view(ui, Area::SettingsNav, sections)
                                    .p_2()
                                    .rounded(px(8.))
                                    .bg(ui.rgb(BG)),
                            ),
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
                                    ui.heading(self.section.data().0, self.section.data().1),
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
                            )
                            .child(ui.island().p_4().child(
                                ui.meta("Component Lab · Local preview · No game or save access"),
                            )),
                    ),
            )
            .children(self.popup(ui, cx))
    }
}
fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--verify-assets") {
        println!(
            "{}",
            serde_json::json!({"product":"NORYX | Component Lab","version":env!("CARGO_PKG_VERSION"),"shared_library":"noryx-ui","accent":"#A1FB1A","game_access":false,"font_license":noryx_ui::FONT_LICENSE.contains("SIL OPEN FONT LICENSE")})
        );
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--licenses") {
        println!(
            "{}",
            include_str!(concat!(env!("OUT_DIR"), "/licenses.txt"))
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
                |window, cx| cx.new(|cx| Lab::new(window, cx)),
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
                        audit::schedule(
                            audit_handle.expect("Configured component audit window"),
                            folder,
                            cx,
                        );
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
