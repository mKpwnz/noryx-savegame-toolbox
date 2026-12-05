use crate::{EntryCard, UptimeComponents};
use gpui::{Context, Render, TestAppContext, Window, div, point, prelude::*, px, size};
use noryx_ui::{Accent, Theme};
struct Fixture {
    scroll: noryx_ui::scroll::ScrollState,
}
impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::new(true, Accent::Blue);
        let entry = EntryCard {
            kind: crate::EntryKind::Snapshot,
            corner_badge: Some("Day 1".into()),
            title: "Test Sandbox 14x400G - NORYX Modded".into(),
            subtitle: "Sandbox".into(),
            detail: None,
            balance: "$1,000,000,000".into(),
            badge: "MANUAL - MODDED".into(),
            badge_accent: true,
        };
        let content = div()
            .id("snapshot-test-list")
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2()
            .child(ui.entry_card("snapshot-regression", &entry, true));
        let panel = ui
            .column(noryx_ui::SIDEBAR_WIDTH, "snapshot-test-column")
            .child(ui.section_title("Snapshots", 1, None))
            .child(
                self.scroll
                    .view(ui, noryx_ui::scroll::Area::Snapshots, content)
                    .p_2(),
            );
        div()
            .w(px(noryx_ui::SIDEBAR_WIDTH))
            .h(px(600.))
            .child(noryx_ui::motion::crossfade(
                None,
                panel.into_any_element(),
                None,
                ui.rgb(noryx_ui::SIDEBAR),
                true,
            ))
    }
}
#[gpui::test]
fn long_snapshot_title_keeps_a_readable_width_and_does_not_overlap_metadata(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(|_, _| Fixture {
        scroll: noryx_ui::scroll::ScrollState::new(),
    });
    cx.draw(
        point(px(0.), px(0.)),
        size(px(noryx_ui::SIDEBAR_WIDTH), px(600.)),
        |_, _| view.into_any_element(),
    );
    let title = cx.debug_bounds("noryx-entry-title").expect("Title layout");
    let subtitle = cx
        .debug_bounds("noryx-entry-subtitle")
        .expect("Metadata layout");
    assert!(title.size.width >= px(200.), "Title collapsed: {title:?}");
    assert!(
        subtitle.size.width >= px(240.),
        "Card did not fill the sidebar: {subtitle:?}"
    );
    assert!(
        subtitle.top() >= title.bottom(),
        "Overlapping metadata: {title:?} / {subtitle:?}"
    );
    let day = cx
        .debug_bounds("noryx-entry-day")
        .expect("Day corner layout");
    assert!(
        day.top() == title.top() && day.left() >= title.right(),
        "Day must stay at the top right"
    );
    let badge = cx.debug_bounds("noryx-entry-badge").expect("Status layout");
    assert!(
        badge.top() >= title.bottom(),
        "Badge must not consume title width"
    );
    let card = cx.debug_bounds("noryx-entry-card").expect("Card layout");
    assert!(
        card.size.height <= px(150.),
        "Compact card grew unexpectedly: {card:?}"
    );
    assert!(
        title.size.height < px(200.),
        "Title became a vertical character column"
    );
}
