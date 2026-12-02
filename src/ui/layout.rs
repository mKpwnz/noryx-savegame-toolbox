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
