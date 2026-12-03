//! Exercise full control hover regions on GPUI's in-memory platform, including opaque children.
use super::{Control, Probe};
use crate::ui::{ACCENT, BORDER, SURFACE, motion, theme::Ui};
use gpui::{
    Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, point,
    prelude::*, px, size,
};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

struct Fixture {
    probe: Rc<RefCell<Probe>>,
    bordered: bool,
    primary: bool,
}
impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ui = Ui { dark: true };
        let mut control: Control = if self.bordered {
            motion::border(
                div()
                    .id("bordered-input-select")
                    .w(px(180.))
                    .h(px(36.))
                    .border_1()
                    .border_color(ui.rgb(BORDER))
                    .bg(ui.rgb(SURFACE))
                    .rounded(px(4.))
                    .child(
                        div()
                            .size_full()
                            .bg(ui.rgb(SURFACE))
                            .child("Opaque input content"),
                    ),
                ui.rgb(BORDER),
                ui.rgb(ACCENT),
            )
        } else {
            ui.button("review-or-toggle", "Review changes", self.primary, true)
                .w(px(180.))
                .h(px(32.))
        };
        control.probe = Some(self.probe.clone());
        div().p(px(10.)).child(control)
    }
}
fn redraw(cx: &mut VisualTestContext, view: &Entity<Fixture>) {
    cx.draw(point(px(0.), px(0.)), size(px(240.), px(100.)), |_, _| {
        view.clone().into_any_element()
    });
}
#[gpui::test]
fn hover_covers_controls_from_every_side_and_survives_opaque_children(cx: &mut TestAppContext) {
    for (bordered, primary) in [(true, false), (false, false), (false, true)] {
        let probe = Rc::new(RefCell::new(Probe::default()));
        let fixture_probe = probe.clone();
        let (view, cx) = cx.add_window_view(|_, _| Fixture {
            probe: fixture_probe,
            bordered,
            primary,
        });
        redraw(cx, &view);
        for (x, y) in [(11., 25.), (188., 25.), (100., 11.), (100., 40.)] {
            cx.simulate_mouse_move(point(px(220.), px(80.)), None, Modifiers::default());
            redraw(cx, &view);
            cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
            redraw(cx, &view);
            let state = probe.borrow().state.clone().unwrap();
            assert!(
                state.borrow().hovered,
                "Missing hover bordered={bordered} primary={primary} at {x},{y}"
            );
            state.borrow_mut().tween.start = Instant::now() - Duration::from_secs(1);
            redraw(cx, &view);
            if bordered {
                assert_eq!(probe.borrow().applied, Some(Ui { dark: true }.rgb(ACCENT)));
            }
        }
        cx.simulate_mouse_move(point(px(220.), px(80.)), None, Modifiers::default());
        redraw(cx, &view);
        assert!(!probe.borrow().state.as_ref().unwrap().borrow().hovered);
    }
}
