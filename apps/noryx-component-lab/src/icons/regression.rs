//! In-memory GPUI events only; no native windows or desktop input.
use super::{Browser, IconName};
use crate::{Lab, Section};
use gpui::{
    AppContext, Entity, IntoElement, Modifiers, ScrollStrategy, TestAppContext, VisualTestContext,
    point, px, size,
};
use noryx_ui::catalog::controls::{Root, WindowExt};
fn fixture(cx: &mut TestAppContext) -> (Entity<Root>, Entity<Browser>, &mut VisualTestContext) {
    cx.update(noryx_ui::catalog::init);
    let (root, cx) = cx.add_window_view(|window, cx| {
        let lab = cx.new(|cx| {
            let mut lab = Lab::new(window, cx);
            lab.size_catalogs.clear();
            lab.section = Section::Icons;
            lab
        });
        Root::new(lab, window, cx)
    });
    let browser = root.read_with(cx, |root, cx| {
        root.view()
            .clone()
            .downcast::<Lab>()
            .expect("Lab")
            .read(cx)
            .icons
            .clone()
    });
    cx.simulate_resize(size(px(1440.), px(860.)));
    (root, browser, cx)
}
fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.draw(point(px(0.), px(0.)), size(px(1440.), px(860.)), |_, _| {
        root.clone().into_any_element()
    });
}
#[gpui::test]
fn virtual_grid_reaches_the_last_icon_and_opens_a_real_modal(cx: &mut TestAppContext) {
    let (root, browser, cx) = fixture(cx);
    draw(&root, cx);
    let rendered = browser.read_with(cx, |browser, _| browser.rendered_cards);
    assert!(rendered > 0 && rendered < 128, "{rendered}");
    let first = IconName::ALL[0];
    let card = cx
        .debug_bounds("icon-24-hours-clock")
        .expect("Visible first icon");
    cx.simulate_click(card.center(), Modifiers::default());
    draw(&root, cx);
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    assert_eq!(
        browser.read_with(cx, |browser, _| browser.selected),
        Some(first)
    );
    cx.simulate_keystrokes("escape");
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    browser.update(cx, |browser, cx| {
        let row = browser.results.len().div_ceil(browser.columns) - 1;
        browser
            .grid
            .scroll_to_item_strict(row, ScrollStrategy::Bottom);
        cx.notify();
    });
    draw(&root, cx);
    assert_eq!(IconName::ALL.last(), Some(&IconName::Zzz));
    let bounds = cx
        .debug_bounds("icon-zzz")
        .expect("Last icon reached through scrolling");
    assert!(bounds.top() >= px(0.) && bounds.bottom() <= px(860.));
    assert!(browser.read_with(cx, |browser, _| browser.rendered_cards) < 128);
}

#[gpui::test]
fn notification_timer_pauses_on_hover_and_resumes_after_leaving(cx: &mut TestAppContext) {
    use noryx_ui::catalog::notifications::Notification;
    use std::time::Duration;
    let (root, _, cx) = fixture(cx);
    cx.update(|window, cx| {
        window.push_notification(
            Notification::info("Hover pauses this message").duration(Duration::from_secs(1)),
            cx,
        )
    });
    draw(&root, cx);
    std::thread::sleep(Duration::from_millis(300));
    draw(&root, cx);
    let bounds = cx
        .debug_bounds("noryx-notification")
        .expect("Visible notification");
    cx.simulate_mouse_move(bounds.center(), None, Modifiers::default());
    draw(&root, cx);
    std::thread::sleep(Duration::from_millis(1200));
    cx.run_until_parked();
    assert_eq!(
        cx.update(|window, cx| window.notifications(cx).len()),
        1,
        "Hover must pause the owned timer"
    );
    cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::default());
    draw(&root, cx);
    std::thread::sleep(Duration::from_millis(1200));
    cx.run_until_parked();
    std::thread::sleep(Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!(
        cx.update(|window, cx| window.notifications(cx).len()),
        0,
        "Leaving resumes the remaining reading time"
    );
}
