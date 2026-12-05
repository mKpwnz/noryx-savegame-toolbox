//! In-memory GPUI dispatch only: no desktop window, input takeover or captures.
use super::{Catalog, InputState, Kind, NumberInputEvent, StepAction, c};
use crate::Lab;
use c::WindowExt;
use gpui::{
    AppContext, Entity, IntoElement, Modifiers, TestAppContext, VisualTestContext, point, px, size,
};
fn fixture(cx: &mut TestAppContext) -> (Entity<c::Root>, Entity<Catalog>, &mut VisualTestContext) {
    cx.update(noryx_ui::catalog::init);
    let (root, cx) = cx.add_window_view(|window, cx| {
        let lab = cx.new(|cx| {
            let mut lab = Lab::base(window, cx);
            lab.size_catalogs.clear();
            lab
        });
        c::Root::new(lab, window, cx)
    });
    let catalog = root.read_with(cx, |root, cx| {
        root.view()
            .clone()
            .downcast::<Lab>()
            .expect("Lab view")
            .read_with(cx, |lab, _| lab.catalog.clone())
    });
    cx.simulate_resize(size(px(1440.), px(860.)));
    (root, catalog, cx)
}
fn show(root: &Entity<c::Root>, kind: Kind, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.view()
            .clone()
            .downcast::<Lab>()
            .expect("Lab view")
            .update(cx, |lab, cx| {
                lab.section = crate::Section::Advanced(kind);
                lab.catalog.update(cx, |catalog, cx| {
                    catalog.kind = kind;
                    cx.notify();
                });
                cx.notify();
            });
    });
    cx.draw(point(px(0.), px(0.)), size(px(1440.), px(860.)), |_, _| {
        root.clone().into_any_element()
    });
}
#[gpui::test]
fn number_editing_and_steps_work_next_to_a_disabled_preview(cx: &mut TestAppContext) {
    let (root, catalog, cx) = fixture(cx);
    show(&root, Kind::NumberInput, cx);
    let input = catalog.read_with(cx, |catalog, _| catalog.number.clone());
    cx.update(|window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    cx.simulate_keystrokes("ctrl-a 7");
    assert_eq!(
        input.read_with(cx, |input, _| input.value().to_string()),
        "7"
    );
    for (event, expected) in [(StepAction::Increment, "8"), (StepAction::Decrement, "7")] {
        input.update(cx, |_: &mut InputState, cx| {
            cx.emit(NumberInputEvent::Step(event))
        });
        cx.run_until_parked();
        assert_eq!(
            input.read_with(cx, |input, _| input.value().to_string()),
            expected
        );
    }
    let disabled = catalog.read_with(cx, |catalog, _| catalog.disabled_inputs[0].clone());
    assert_eq!(
        disabled.read_with(cx, |input, _| input.value().to_string()),
        "42"
    );
    show(&root, Kind::Checkboxes, cx);
    show(&root, Kind::NumberInput, cx);
    assert_eq!(
        input.read_with(cx, |input, _| input.value().to_string()),
        "7"
    );
}
#[gpui::test]
fn checkbox_and_dialog_callbacks_dispatch_through_the_real_root(cx: &mut TestAppContext) {
    let (root, catalog, cx) = fixture(cx);
    show(&root, Kind::Checkboxes, cx);
    let bounds = cx
        .debug_bounds("catalog-live-check")
        .expect("Live checkbox bounds");
    cx.simulate_click(bounds.center(), Modifiers::default());
    assert!(catalog.read_with(cx, |catalog, _| catalog.checked));
    show(&root, Kind::Dialog, cx);
    let bounds = cx
        .debug_bounds("catalog-open-overlay")
        .expect("Dialog trigger bounds");
    cx.simulate_click(bounds.center(), Modifiers::default());
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.simulate_keystrokes("escape");
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui::test]
fn accordion_toggles_content_and_preserves_disabled_item(cx: &mut TestAppContext) {
    let (root, catalog, cx) = fixture(cx);
    show(&root, Kind::Accordion, cx);
    for expected in [true, false] {
        let bounds = cx
            .debug_bounds("accordion-second")
            .expect("Accordion title");
        cx.simulate_click(bounds.center(), Modifiers::default());
        assert_eq!(
            catalog.read_with(cx, |catalog, _| catalog.accordion_open.contains(&1)),
            expected
        );
        show(&root, Kind::Accordion, cx);
    }
    let bounds = cx
        .debug_bounds("accordion-disabled")
        .expect("Disabled accordion title");
    cx.simulate_click(bounds.center(), Modifiers::default());
    assert!(!catalog.read_with(cx, |catalog, _| catalog.accordion_open.contains(&2)));
}

#[gpui::test]
fn slider_sizes_keep_values_and_disabled_slider_ignores_clicks(cx: &mut TestAppContext) {
    let (root, catalog, cx) = fixture(cx);
    for size in noryx_ui::ControlSize::ALL {
        let height = size.height();
        catalog.update(cx, |catalog, cx| {
            catalog.size = size;
            cx.notify();
        });
        show(&root, Kind::Slider, cx);
        let state = catalog.read_with(cx, |catalog, _| catalog.slider.clone());
        let disabled = catalog.read_with(cx, |catalog, _| catalog.disabled_sliders[0].clone());
        assert_eq!(
            cx.debug_bounds("catalog-sized-slider")
                .expect("Slider viewport")
                .size
                .height,
            px(height)
        );
        assert_eq!(state.read_with(cx, |state, _| state.value().end()), 35.);
        let bounds = cx
            .debug_bounds("catalog-disabled-slider")
            .expect("Disabled slider viewport");
        cx.simulate_click(
            point(bounds.left() + bounds.size.width * 0.8, bounds.center().y),
            Modifiers::default(),
        );
        assert_eq!(disabled.read_with(cx, |state, _| state.value().end()), 35.);
    }
}

#[gpui::test]
fn column_menu_filters_defined_status_values_without_replacing_the_table(cx: &mut TestAppContext) {
    let (root, _, cx) = fixture(cx);
    cx.update(|_, cx| noryx_ui::text::TextAudit::enable(cx));
    show(&root, Kind::Table, cx);
    let header = cx.debug_bounds("table-column-1").expect("Status header");
    cx.simulate_click(header.center(), Modifiers::default());
    show(&root, Kind::Table, cx);
    assert!(cx.debug_bounds("table-filter-editor").is_some());
    let offline = cx
        .debug_bounds("filter-choice-Offline")
        .expect("Offline checkbox");
    cx.simulate_click(
        point(offline.left() + px(8.), offline.center().y),
        Modifiers::default(),
    );
    show(&root, Kind::Table, cx);
    let apply = cx
        .debug_bounds("table-apply-filter")
        .expect("Filter remains open");
    cx.simulate_click(apply.center(), Modifiers::default());
    cx.run_until_parked();
    show(&root, Kind::Table, cx);
    let records = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
    assert!(
        records.iter().any(|text| text.text.starts_with("80 rows")),
        "Expected 80 Ready rows; actual labels: {:?}",
        records
            .iter()
            .filter(|text| text.text.contains("rows") || text.text.contains("Filter"))
            .map(|text| &text.text)
            .collect::<Vec<_>>()
    );
}

#[gpui::test]
fn nested_numeric_filter_dropdown_opens_selects_and_applies_without_deferred_panic(
    cx: &mut TestAppContext,
) {
    let (root, _, cx) = fixture(cx);
    cx.update(|_, cx| noryx_ui::text::TextAudit::enable(cx));
    show(&root, Kind::Table, cx);
    let filter = cx
        .debug_bounds("table-column-2")
        .expect("Capacity filter icon");
    cx.simulate_click(filter.center(), Modifiers::default());
    show(&root, Kind::Table, cx);
    let operation = cx
        .debug_bounds("table-filter-operation")
        .expect("Filter operation select");
    cx.simulate_click(operation.center(), Modifiers::default());
    // This draw used to panic: GPUI 0.2.2 cannot defer inside a deferred popup.
    show(&root, Kind::Table, cx);
    let at_least = cx
        .debug_bounds("filter-operation-option-1")
        .expect("At least option");
    cx.simulate_mouse_move(at_least.center(), None, Modifiers::default());
    show(&root, Kind::Table, cx);
    cx.simulate_click(at_least.center(), Modifiers::default());
    cx.run_until_parked();
    show(&root, Kind::Table, cx);
    let text = cx
        .debug_bounds("table-filter-text")
        .expect("Filter value input");
    cx.simulate_click(text.center(), Modifiers::default());
    cx.simulate_keystrokes("2 0 0");
    show(&root, Kind::Table, cx);
    let apply = cx
        .debug_bounds("table-apply-filter")
        .expect("Filter apply button");
    cx.simulate_click(apply.center(), Modifiers::default());
    cx.run_until_parked();
    show(&root, Kind::Table, cx);
    let mut expected = super::data::model(120);
    expected
        .filter(2, noryx_ui::catalog::table_model::Filter::AtLeast(200.))
        .unwrap();
    let label = format!("{} rows", expected.row_count());
    let records = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
    assert!(
        records.iter().any(|text| text.text.starts_with(&label)),
        "Nested filter must apply {label}; records={:?}",
        records
            .iter()
            .filter(|text| text.text.contains("rows") || text.text.contains("Filter"))
            .map(|text| &text.text)
            .collect::<Vec<_>>()
    );
}

#[gpui::test]
fn color_picker_presets_and_real_tabs_keep_the_selected_color(cx: &mut TestAppContext) {
    let (root, catalog, cx) = fixture(cx);
    show(&root, Kind::ColorPicker, cx);
    let trigger = cx
        .debug_bounds("catalog-color-trigger")
        .expect("Color picker trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    show(&root, Kind::ColorPicker, cx);
    let swatch = cx
        .debug_bounds("color-swatch-1001")
        .expect("Brand success preset");
    cx.simulate_click(swatch.center(), Modifiers::default());
    show(&root, Kind::ColorPicker, cx);
    let color = catalog.read_with(cx, |catalog, _| catalog.color.clone());
    assert_eq!(
        color.read_with(cx, |color, _| color
            .value()
            .format(noryx_ui::catalog::color_model::Format::Hex)),
        "#2BB673"
    );
    for selector in ["color-tab-1", "color-tab-2", "color-tab-0"] {
        let tab = cx.debug_bounds(selector).expect("Real color editor tab");
        cx.simulate_click(tab.center(), Modifiers::default());
        show(&root, Kind::ColorPicker, cx);
        assert_eq!(
            color.read_with(cx, |color, _| color
                .value()
                .format(noryx_ui::catalog::color_model::Format::Hex)),
            "#2BB673"
        );
    }
}

#[gpui::test]
fn sheet_fills_content_height_and_closes_through_escape(cx: &mut TestAppContext) {
    let (root, _, cx) = fixture(cx);
    show(&root, Kind::Sheet, cx);
    let trigger = cx
        .debug_bounds("catalog-open-overlay")
        .expect("Sheet trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    show(&root, Kind::Sheet, cx);
    let panel = cx.debug_bounds("noryx-sheet-panel").expect("Open sheet");
    assert_eq!(panel.top(), px(72.));
    assert_eq!(panel.bottom(), px(852.));
    assert_eq!(panel.size.height, px(780.));
    assert!(cx.update(|window, cx| window.has_active_sheet(cx)));
    cx.simulate_keystrokes("escape");
    assert!(!cx.update(|window, cx| window.has_active_sheet(cx)));
    assert!(root.read_with(cx, |root, _| root.sheet_backdrop.is_none()));
}

// Debug bounds persist in GPUI 0.2.2 even after an element stops painting.
// Observe actual tooltip painting to test dismissal rather than stale bounds.
#[derive(Clone)]
struct TooltipPaintCount(std::rc::Rc<std::cell::Cell<usize>>);
impl gpui::Global for TooltipPaintCount {}
struct TooltipPaintProbe {
    content: gpui::AnyView,
    paints: std::rc::Rc<std::cell::Cell<usize>>,
}
impl gpui::Render for TooltipPaintProbe {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        use gpui::ParentElement;
        let paints = self.paints.clone();
        gpui::div().child(self.content.clone()).child(gpui::canvas(
            |_, _, _| {},
            move |_, _, _, _| paints.set(paints.get() + 1),
        ))
    }
}
fn observed_tooltip(
    element: gpui::Stateful<gpui::Div>,
    id: gpui::ElementId,
    build: c::tooltip::TooltipBuilder,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) -> gpui::Stateful<gpui::Div> {
    let paints = cx.global::<TooltipPaintCount>().0.clone();
    noryx_ui::tooltip::attach(
        element,
        id,
        std::rc::Rc::new(move |window, cx| {
            let content = build(window, cx);
            cx.new(|_| TooltipPaintProbe {
                content,
                paints: paints.clone(),
            })
            .into()
        }),
        window,
        cx,
    )
}

#[gpui::test]
fn tooltip_appears_after_short_delay_and_hides_on_leave(cx: &mut TestAppContext) {
    let (root, _, cx) = fixture(cx);
    let paints = std::rc::Rc::new(std::cell::Cell::new(0));
    cx.update(|_, cx| {
        cx.set_global(TooltipPaintCount(paints.clone()));
        c::tooltip::set_provider(cx, observed_tooltip);
    });
    show(&root, Kind::Tooltips, cx);
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear();
    });
    let trigger = cx
        .debug_bounds("catalog-help-tooltip")
        .expect("Tooltip trigger");
    cx.simulate_mouse_move(trigger.center(), None, Modifiers::default());
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear();
    });
    assert!(cx.debug_bounds("noryx-catalog-tooltip").is_none());
    // The production host uses wall time, not the test executor's virtual clock.
    std::thread::sleep(noryx_ui::tooltip::SHOW_DELAY + std::time::Duration::from_millis(30));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear();
    });
    assert!(cx.debug_bounds("noryx-catalog-tooltip").is_some());
    let shown = paints.get();
    assert!(shown > 0);
    cx.simulate_mouse_move(point(px(1400.), px(820.)), None, Modifiers::default());
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear();
    });
    assert_eq!(paints.get(), shown, "Tooltip must stop painting on leave");
}

#[gpui::test]
fn menu_hover_keeps_routing_and_actions_live_during_the_opening_fade(cx: &mut TestAppContext) {
    let (root, catalog, cx) = fixture(cx);
    show(&root, Kind::DropdownMenu, cx);
    let trigger = cx
        .debug_bounds("catalog-dropdown-trigger")
        .expect("Menu trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    show(&root, Kind::DropdownMenu, cx);
    let first = cx
        .debug_bounds("popup-menu-item-0")
        .expect("First menu action");
    let disabled = cx
        .debug_bounds("popup-menu-item-3")
        .expect("Disabled menu item");
    cx.simulate_mouse_move(first.center(), None, Modifiers::default());
    show(&root, Kind::DropdownMenu, cx);
    cx.simulate_mouse_move(disabled.center(), None, Modifiers::default());
    cx.simulate_click(disabled.center(), Modifiers::default());
    show(&root, Kind::DropdownMenu, cx);
    assert_ne!(
        catalog.read_with(cx, |catalog, _| catalog.feedback.to_string()),
        "Menu action selected"
    );
    let first = cx
        .debug_bounds("popup-menu-item-0")
        .expect("Disabled click keeps menu open");
    cx.simulate_mouse_move(first.center(), None, Modifiers::default());
    cx.simulate_click(first.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        catalog.read_with(cx, |catalog, _| catalog.feedback.to_string()),
        "Menu action selected"
    );
}
