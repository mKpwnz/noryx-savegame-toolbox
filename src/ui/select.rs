//! Reusable keyboard-aware select flyout. Preview selections never modify settings or saves.
use super::*;
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    Appearance,
    Preview,
}

impl Target {
    fn options(self) -> [&'static str; 3] {
        match self {
            Self::Appearance => ["System", "Light", "Dark"],
            Self::Preview => ["Option one", "Option two", "Option three"],
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::Appearance => "appearance-select",
            Self::Preview => "preview-select",
        }
    }
    fn index(self) -> usize {
        if self == Self::Appearance { 0 } else { 1 }
    }
}

pub(super) struct State {
    pub open: Option<Target>,
    pub highlighted: usize,
    preview: usize,
    anchors: [Rc<Cell<Bounds<Pixels>>>; 2],
    focus: FocusHandle,
}

impl State {
    pub fn new(cx: &mut Context<Manager>) -> Self {
        Self {
            open: None,
            highlighted: 0,
            preview: 0,
            anchors: std::array::from_fn(|_| Rc::new(Cell::new(Bounds::default()))),
            focus: cx.focus_handle(),
        }
    }
}

fn next(index: usize, delta: isize, length: usize) -> usize {
    if length == 0 {
        return 0;
    }
    (index.min(length - 1) as isize + delta).rem_euclid(length as isize) as usize
}

impl Manager {
    fn selected_index(&self, target: Target) -> usize {
        if target == Target::Preview {
            return self.select.preview;
        }
        match self.preferences.appearance {
            theme::Mode::System => 0,
            theme::Mode::Light => 1,
            theme::Mode::Dark => 2,
        }
    }

    fn apply_select(
        &mut self,
        target: Target,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_busy() || index >= target.options().len() {
            return;
        }
        if target == Target::Appearance {
            self.preferences.appearance =
                [theme::Mode::System, theme::Mode::Light, theme::Mode::Dark][index];
            self.sync_theme(window, cx);
            self.remember_preferences();
        } else {
            self.select.preview = index;
        }
        self.select.open = None;
        self.focus.focus(window);
        cx.notify();
    }

    pub(super) fn select_button(&self, target: Target, cx: &Context<Self>) -> Control {
        let ui = self.ui;
        let anchor = self.select.anchors[target.index()].clone();
        let index = self.selected_index(target);
        div()
            .id(target.id())
            .relative()
            .w(px(180.))
            .h(px(CONTROL_HEIGHT))
            .rounded(px(CONTROL_RADIUS))
            .px_3()
            .border_1()
            .border_color(ui.rgb(if self.select.open == Some(target) {
                ACCENT
            } else {
                BORDER
            }))
            .bg(ui.rgb(SURFACE))
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .map(|element| {
                motion::border(
                    element,
                    ui.rgb(if self.select.open == Some(target) {
                        ACCENT
                    } else {
                        BORDER
                    }),
                    ui.rgb(ACCENT),
                )
            })
            .child(ui.label(target.options()[index], TEXT, 13.))
            .child(
                svg()
                    .path("chevron-down.svg")
                    .size(px(14.))
                    .text_color(ui.rgb(MUTED)),
            )
            .child(
                canvas(move |bounds, _, _| anchor.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                if this.is_busy() {
                    return;
                }
                if this.select.open == Some(target) {
                    this.select.open = None;
                } else {
                    this.select.highlighted = this.selected_index(target);
                    this.select.open = Some(target);
                    this.select.focus.focus(window);
                }
                cx.notify();
            }))
    }

    pub(super) fn select_popup(&self, cx: &Context<Self>) -> Option<Deferred> {
        let target = self.select.open?;
        let ui = self.ui;
        let anchor = self.select.anchors[target.index()].get();
        let mut menu = ui
            .island()
            .id("select-popup")
            .w(px(180.))
            .p_1()
            .border_1()
            .border_color(ui.rgb(BORDER))
            .shadow_lg()
            .occlude()
            .track_focus(&self.select.focus)
            .on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if !this.select.anchors[target.index()]
                    .get()
                    .contains(&event.position)
                {
                    this.select.open = None;
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "up" => this.select.highlighted = next(this.select.highlighted, -1, 3),
                    "down" => this.select.highlighted = next(this.select.highlighted, 1, 3),
                    "home" => this.select.highlighted = 0,
                    "end" => this.select.highlighted = 2,
                    "enter" | "space" => {
                        this.apply_select(target, this.select.highlighted, window, cx);
                    }
                    "escape" => {
                        this.select.open = None;
                        this.focus.focus(window);
                    }
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify();
            }));
        for (index, label) in target.options().iter().enumerate() {
            let selected = self.selected_index(target) == index;
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("select-option-{index}")))
                    .h(px(32.))
                    .px_2()
                    .rounded(px(CONTROL_RADIUS))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .bg(ui.rgb(if self.select.highlighted == index {
                        SURFACE
                    } else {
                        BG
                    }))
                    .map(|element| {
                        motion::background(
                            element,
                            ui.rgb(if self.select.highlighted == index {
                                SURFACE
                            } else {
                                BG
                            }),
                            ui.rgb(SURFACE),
                            0.,
                        )
                    })
                    .child(
                        ui.label(if selected { "✓" } else { "" }, ACCENT_TEXT, 12.)
                            .w(px(16.)),
                    )
                    .child(ui.label(*label, TEXT, 13.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_select(target, index, window, cx)
                    })),
            );
        }
        Some(
            deferred(
                anchored()
                    .position(point(anchor.left(), anchor.bottom() + px(4.)))
                    .snap_to_window_with_margin(px(8.))
                    .child(menu),
            )
            .with_priority(10),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::next;
    #[test]
    fn keyboard_selection_wraps_safely() {
        assert_eq!(next(0, -1, 3), 2);
        assert_eq!(next(2, 1, 3), 0);
        assert_eq!(next(999, 1, 3), 0);
        assert_eq!(next(0, 1, 0), 0);
    }
}
