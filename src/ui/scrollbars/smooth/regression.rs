//! Exercise real GPUI wheel dispatch on its in-memory platform, without game data or a desktop.
use crate::ui::scrollbars::{Area, ScrollState};
use gpui::{
    Context, HitboxBehavior, Modifiers, Render, ScrollDelta, ScrollWheelEvent, TestAppContext,
    Window, canvas, div, point, prelude::*, px, size,
};

struct WheelFixture {
    scroll: ScrollState,
}
impl Render for WheelFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let observed = self.scroll.clone();
        div()
            .size(px(200.))
            .relative()
            .child(
                div()
                    .id("wheel-fixture-content")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll.handle)
                    .child(div().h(px(2000.)).w_full()),
            )
            .child(
                div().absolute().inset_0().child(
                    canvas(
                        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                        move |_, hitbox, window, _| observed.smooth(Area::Groups, hitbox, window),
                    )
                    .size_full(),
                ),
            )
    }
}

#[gpui::test]
fn wheel_dispatch_without_a_rendered_view_starts_scroll_without_panicking(cx: &mut TestAppContext) {
    let scroll = ScrollState::new();
    let observed = scroll.clone();
    let (view, cx) = cx.add_window_view(|_, _| WheelFixture { scroll });
    cx.draw(point(px(0.), px(0.)), size(px(200.), px(200.)), |_, _| {
        view.into_any_element()
    });
    cx.simulate_mouse_move(point(px(20.), px(20.)), None, Modifiers::default());
    assert!(observed.handle.max_offset().height > px(0.));
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(20.), px(20.)),
        delta: ScrollDelta::Lines(point(0., -3.)),
        ..Default::default()
    });
    assert!(
        observed.motion.get().is_some() || observed.handle.offset().y < px(0.),
        "The production wheel handler must receive the event"
    );
    // Precise input takes over directly and cancels any in-flight glide.
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(20.), px(20.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-7.))),
        ..Default::default()
    });
    assert!(observed.motion.get().is_none());
}
