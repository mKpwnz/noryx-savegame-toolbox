use super::*;

#[derive(Clone, Copy)]
pub(super) enum Sidebar {
    Savegames,
    Snapshots,
}

pub(super) struct Resize {
    sidebar: Sidebar,
    x: f32,
    width: f32,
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
        (self.savegames_width, self.snapshots_width) = self
            .preferences
            .widths(window.viewport_size().width / px(1.));
    }

    pub(super) fn divider(&self, sidebar: Sidebar, cx: &Context<Self>) -> Stateful<Div> {
        let ui = self.ui;
        div()
            .id(match sidebar {
                Sidebar::Savegames => "resize-savegames",
                Sidebar::Snapshots => "resize-snapshots",
            })
            .w(px(8.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::ResizeLeftRight)
            .child(div().w(px(2.)).h(px(32.)).rounded_full().bg(ui.rgb(BORDER)))
            .hover(|style| style.bg(ui.rgb(ACCENT_BG)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if this.is_busy() {
                        return;
                    }
                    let width = match sidebar {
                        Sidebar::Savegames => this.savegames_width,
                        Sidebar::Snapshots => this.snapshots_width,
                    };
                    this.resizing = Some(Resize {
                        sidebar,
                        x: event.position.x / px(1.),
                        width,
                    });
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    pub(super) fn move_divider(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(resize) = &self.resizing else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.finish_resize(cx);
            return;
        }
        let other = match resize.sidebar {
            Sidebar::Savegames => self.snapshots_width,
            Sidebar::Snapshots => self.savegames_width,
        };
        let maximum = (window.viewport_size().width / px(1.) - other - 552.).clamp(220., 460.);
        let width = (resize.width + event.position.x / px(1.) - resize.x).clamp(220., maximum);
        match resize.sidebar {
            Sidebar::Savegames => self.preferences.savegames_width = width,
            Sidebar::Snapshots => self.preferences.snapshots_width = width,
        }
        cx.notify();
    }

    pub(super) fn finish_resize(&mut self, cx: &mut Context<Self>) {
        if self.resizing.take().is_some() {
            self.remember_preferences();
            cx.notify();
        }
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
    use super::header_drag_point;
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
