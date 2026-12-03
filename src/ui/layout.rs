use super::*;

pub(super) const SIDEBAR_WIDTH: f32 = 300.;
pub(super) const LIBRARY_HEADER_WIDTH: f32 = SIDEBAR_WIDTH + 8.;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum LibraryPage {
    #[default]
    Savegames,
    Snapshots,
}

impl LibraryPage {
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

    pub(super) fn open_page(&mut self, page: Page) {
        if self.page != page {
            self.previous_page = Some(self.page);
            self.page_started = Some(std::time::Instant::now());
            self.page = page;
        }
    }

    pub(super) fn browse_library(&mut self, page: LibraryPage, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        let destination = page.available(self.selected_run.is_some());
        if self.library_page != destination {
            self.previous_library = Some(self.library_page);
            self.library_started = Some(std::time::Instant::now());
            self.library_page = destination;
            self.library_transition = self.library_transition.wrapping_add(1);
            cx.notify();
        }
    }

    pub(super) fn library_panel(&self, cx: &Context<Self>) -> Div {
        let page = self.library_page.available(self.selected_run.is_some());
        let panel = match page {
            LibraryPage::Savegames => self.groups_panel(cx),
            LibraryPage::Snapshots => self.snapshots_panel(cx),
        };
        let old = self
            .previous_library
            .filter(|_| motion::active(self.library_started))
            .map(|previous| match previous {
                LibraryPage::Savegames => self.groups_panel(cx).into_any_element(),
                LibraryPage::Snapshots => self.snapshots_panel(cx).into_any_element(),
            });
        let content = motion::crossfade(
            old,
            panel.into_any_element(),
            self.library_started,
            self.ui.rgb(SIDEBAR),
            true,
        );
        div()
            .w(px(SIDEBAR_WIDTH))
            .h_full()
            .flex_shrink_0()
            .overflow_hidden()
            .child(content)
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
    use super::{LibraryPage, header_drag_point};
    #[test]
    fn snapshots_cannot_replace_the_savegame_list_without_a_selection() {
        assert_eq!(
            LibraryPage::Snapshots.available(false),
            LibraryPage::Savegames
        );
        assert_eq!(
            LibraryPage::Snapshots.available(true),
            LibraryPage::Snapshots
        );
        assert_eq!(
            LibraryPage::Savegames.available(true),
            LibraryPage::Savegames
        );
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
