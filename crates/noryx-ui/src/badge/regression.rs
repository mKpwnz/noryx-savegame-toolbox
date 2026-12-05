use crate::{Accent, TEXT, Theme};
use gpui::{Context, Render, TestAppContext, Window, div, point, prelude::*, px, size};
struct Fixture;
impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::get(cx);
        div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .w_full()
                    .h(px(52.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .debug_selector(|| "badge-header-row".into())
                    .child(ui.label("Kubernetes", TEXT, 22.))
                    .child(
                        ui.badge("BETA", false)
                            .debug_selector(|| "badge-header".into()),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        ui.badge("BETA", false)
                            .debug_selector(|| "badge-column".into()),
                    )
                    .child(
                        ui.badge_stretched("FULL", false)
                            .debug_selector(|| "badge-full".into()),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .h(px(40.))
                    .flex()
                    .items_end()
                    .debug_selector(|| "badge-bottom-row".into())
                    .child(
                        ui.badge("End", false)
                            .debug_selector(|| "badge-bottom".into()),
                    ),
            )
            .child(
                div().w_full().flex().justify_end().child(
                    ui.badge("RIGHT", false)
                        .debug_selector(|| "badge-right".into()),
                ),
            )
            .child(
                ui.badge("BETA", false)
                    .px(px(20.))
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .debug_selector(|| "badge-overrides".into()),
            )
    }
}
#[gpui::test]
fn content_width_does_not_override_parent_alignment_or_styling(cx: &mut TestAppContext) {
    for dark in [false, true] {
        cx.update(|cx| cx.set_global(Theme::new(dark, Accent::Blue)));
        let (view, cx) = cx.add_window_view(|_, _| Fixture);
        cx.draw(point(px(0.), px(0.)), size(px(400.), px(360.)), |_, _| {
            view.clone().into_any_element()
        });
        let row = cx.debug_bounds("badge-header-row").unwrap();
        let badge = cx.debug_bounds("badge-header").unwrap();
        let column = cx.debug_bounds("badge-column").unwrap();
        let full = cx.debug_bounds("badge-full").unwrap();
        let end_row = cx.debug_bounds("badge-bottom-row").unwrap();
        let end = cx.debug_bounds("badge-bottom").unwrap();
        let right = cx.debug_bounds("badge-right").unwrap();
        let custom = cx.debug_bounds("badge-overrides").unwrap();
        assert_eq!(badge.size.height, px(24.));
        assert!((badge.center().y - row.center().y).abs() <= px(0.5));
        assert_eq!(column.size.width, badge.size.width);
        assert!(column.size.width < px(120.));
        assert_eq!(full.size.width, px(320.));
        assert_eq!(end.bottom(), end_row.bottom());
        assert_eq!(right.right(), row.right());
        assert!(custom.size.width > badge.size.width + px(24.));
        assert_eq!(custom.size.height, px(32.));
    }
}
