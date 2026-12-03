use super::crossfade;
use gpui::{
    Context, Modifiers, Render, TestAppContext, Window, div, point, prelude::*, px, rgb, size,
};
use std::{cell::Cell, rc::Rc, time::Instant};
struct Fixture {
    old: Rc<Cell<u32>>,
    new: Rc<Cell<u32>>,
    start: Instant,
}
impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let old = self.old.clone();
        let new = self.new.clone();
        crossfade(
            Some(
                div()
                    .id("shared-control")
                    .size_full()
                    .on_click(move |_, _, _| old.set(old.get() + 1))
                    .into_any_element(),
            ),
            div()
                .id("shared-control")
                .size_full()
                .on_click(move |_, _, _| new.set(new.get() + 1))
                .into_any_element(),
            Some(self.start),
            rgb(0x121215).into(),
            true,
        )
    }
}
#[gpui::test]
fn incoming_page_owns_input_even_at_the_start_of_the_crossfade(cx: &mut TestAppContext) {
    let old = Rc::new(Cell::new(0));
    let new = Rc::new(Cell::new(0));
    let (a, b) = (old.clone(), new.clone());
    let (view, cx) = cx.add_window_view(|_, _| Fixture {
        old: a,
        new: b,
        start: Instant::now(),
    });
    cx.draw(point(px(0.), px(0.)), size(px(200.), px(100.)), |_, _| {
        view.into_any_element()
    });
    cx.simulate_click(point(px(20.), px(20.)), Modifiers::default());
    assert_eq!(old.get(), 0);
    assert_eq!(new.get(), 1);
}
