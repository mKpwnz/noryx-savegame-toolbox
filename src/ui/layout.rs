use super::*;

pub(super) const SIDEBAR_WIDTH: f32 = 300.;
pub(super) const RAIL_WIDTH: f32 = 56.;
pub(super) const LIBRARY_HEADER_WIDTH: f32 = SIDEBAR_WIDTH + RAIL_WIDTH + 16.;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Sidebar {
    #[default]
    Savegames,
    Snapshots,
}

impl Sidebar {
    pub(super) fn available(self, has_savegame: bool) -> Self {
        if has_savegame { self } else { Self::Savegames }
    }
}

impl Manager {
    pub(super) fn remember_preferences(&mut self) {
        self.preferences.avatars = self.avatars_enabled;
        if let Err(error) = self.preferences.save() {
            self.status = format!("Could not save local preferences: {error:#}");
            self.error = true;
        }
    }

    pub(super) fn sync_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = self.preferences.appearance.dark(window.appearance());
        if dark != self.ui.dark {
            self.ui = Ui { dark };
            cx.set_global(self.ui);
        }
        if self.applied_caption != Some(dark) {
            // Color attributes are optional on older Windows; native controls remain OS-owned.
            drop(crate::native_window::appearance(
                window,
                dark,
                self.ui.canvas(),
                self.ui.foreground(),
            ));
            self.applied_caption = Some(dark);
        }
    }

    pub(super) fn library_rail(&self, sidebar: Sidebar, cx: &Context<Self>) -> Stateful<Div> {
        let ui = self.ui;
        let enabled = sidebar == Sidebar::Savegames || self.selected_run.is_some();
        let (id, name, icon) = match sidebar {
            Sidebar::Savegames => ("savegames-rail", "Saves", "mods.svg"),
            Sidebar::Snapshots => ("snapshots-rail", "Snaps", "mods.svg"),
        };
        ui.column(RAIL_WIDTH, id)
            .child(
                ui.selection(SharedString::from(format!("{id}-expand")), false)
                    .h(px(48.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .opacity(if enabled { 1. } else { 0.45 })
                    .child(svg().path(icon).size(px(16.)).text_color(ui.rgb(MUTED)))
                    .child(ui.label(name, MUTED, 10.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if enabled && !this.is_busy() {
                            this.library_sidebar = sidebar;
                            cx.notify();
                        }
                    })),
            )
            .child(ui.island().flex_1().min_h_0())
    }
}

impl Manager {
    pub(super) fn press_header(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left
            || !header_drag_point(event.position, window.viewport_size().width / px(1.))
        {
            return;
        }
        self.header_dragged = false;
        if event.click_count > 0 && event.click_count.is_multiple_of(2) {
            self.header_press = None;
            self.header_dragged = true;
            if let Err(error) = crate::native_window::request_action(
                window,
                crate::native_window::Action::ToggleMaximize,
            ) {
                self.fail(error);
            }
            cx.stop_propagation();
        } else {
            self.header_press = Some(event.position);
        }
    }
    pub(super) fn move_header(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(origin) = self.header_press else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.header_press = None;
            return;
        }
        let delta = event.position - origin;
        if (delta.x / px(1.)).powi(2) + (delta.y / px(1.)).powi(2) < 16. {
            return;
        }
        self.header_press = None;
        self.header_dragged = true;
        if let Err(error) = crate::native_window::request_move(window) {
            self.fail(error);
        }
        cx.stop_propagation();
    }
}

/// All header whitespace and content are draggable; caption buttons are click targets.
pub(super) fn header_drag_point(point: Point<Pixels>, width: f32) -> bool {
    let (x, y) = (point.x / px(1.), point.y / px(1.));
    width.is_finite()
        && (0. ..width).contains(&x)
        && (0. ..HEADER_HEIGHT).contains(&y)
        && !(x >= width - 138. && y < 32.)
}

#[cfg(test)]
mod tests {
    use super::{Sidebar, header_drag_point};
    #[test]
    fn snapshots_cannot_replace_the_savegame_list_without_a_selection() {
        assert_eq!(Sidebar::Snapshots.available(false), Sidebar::Savegames);
        assert_eq!(Sidebar::Snapshots.available(true), Sidebar::Snapshots);
        assert_eq!(Sidebar::Savegames.available(true), Sidebar::Savegames);
    }
    use gpui::{point, px};
    #[test]
    fn complete_header_drags_except_caption_buttons_and_content() {
        for (x, y) in [
            (0., 0.),
            (100., 16.),
            (350., 30.),
            (800., 2.),
            (1100., 50.),
            (20., 63.),
        ] {
            assert!(header_drag_point(point(px(x), px(y)), 1120.));
        }
        for (x, y) in [(1110., 16.), (1000., 0.), (10., 64.), (-1., 10.)] {
            assert!(!header_drag_point(point(px(x), px(y)), 1120.));
        }
    }
}
