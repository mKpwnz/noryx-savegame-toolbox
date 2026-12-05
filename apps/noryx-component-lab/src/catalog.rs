//! Synthetic, persistent state for the optional shared control catalog.
use super::*;
use c::{
    calendar::CalendarState,
    date_picker::DatePickerState,
    input::{InputState, NumberInputEvent, StepAction},
    select::{SearchableVec, SelectState},
    slider::SliderState,
    tree::{TreeItem, TreeState},
};
use noryx_ui::catalog::{Kind, controls as c};
mod data;
mod views;
use noryx_ui::catalog::data_table::DataTable;

pub(super) struct Catalog {
    pub kind: Kind,
    checked: bool,
    radio: usize,
    tab: usize,
    expanded: bool,
    selected_tags: [bool; 3],
    accordion_open: Vec<usize>,
    size: noryx_ui::ControlSize,
    dismissed: bool,
    progress: f32,
    feedback: SharedString,
    slider: Entity<SliderState>,
    range: Entity<SliderState>,
    disabled_sliders: [Entity<SliderState>; 2],
    number: Entity<InputState>,
    disabled_inputs: [Entity<InputState>; 3],
    notes: Entity<InputState>,
    password: Entity<InputState>,
    combo: Entity<SelectState<SearchableVec<SharedString>>>,
    disabled_combo: Entity<SelectState<SearchableVec<SharedString>>>,
    calendar: Entity<CalendarState>,
    date: Entity<DatePickerState>,
    dates: Entity<DatePickerState>,
    color: Entity<noryx_ui::catalog::color_editor::ColorEditor>,
    table: Entity<DataTable>,
    empty_table: Entity<DataTable>,
    tree: Entity<TreeState>,
    subscriptions: Vec<Subscription>,
}
impl Catalog {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let number = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("42")
                .validate(|value, _| {
                    value.is_empty() || value.parse::<u16>().is_ok_and(|v| v <= 1000)
                })
        });
        let slider = new_slider(false, cx);
        let range = new_slider(true, cx);
        let color = cx.new(|cx| noryx_ui::catalog::color_editor::ColorEditor::new(window, cx));
        let subscriptions = vec![
            cx.subscribe_in(&number, window, |_, state, event, window, cx| {
                step_number(state, event, window, cx)
            }),
            cx.observe(&slider, |_, _, cx| cx.notify()),
            cx.observe(&range, |_, _, cx| cx.notify()),
            cx.observe(&color, |_, _, cx| cx.notify()),
        ];
        let table = cx.new(|cx| {
            DataTable::new_with_columns(
                data::model(120),
                &[240., 170., 160.],
                data::display,
                window,
                cx,
            )
        });
        table.update(cx, |table, cx| {
            table.select_row(1, cx);
        });
        Self {
            kind: Kind::Checkboxes,
            checked: false,
            radio: 0,
            tab: 0,
            expanded: false,
            selected_tags: [true, false, false],
            accordion_open: vec![0],
            size: noryx_ui::ControlSize::Default,
            dismissed: false,
            progress: 35.,
            feedback: "No action yet".into(),
            disabled_sliders: [new_slider(false, cx), new_slider(true, cx)],
            slider,
            range,
            number,
            disabled_inputs: [
                editor("42", false, false, window, cx),
                editor("Disabled multiline example.", true, false, window, cx),
                editor("demo-password", false, true, window, cx),
            ],
            notes: editor(
                "A reusable multiline input.\nSelect, edit and wrap this text.",
                true,
                false,
                window,
                cx,
            ),
            password: editor("demo-password", false, true, window, cx),
            combo: combobox(
                &["Garage", "Basement", "Data Center", "Campus"],
                true,
                window,
                cx,
            ),
            disabled_combo: combobox(&["Unavailable"], false, window, cx),
            calendar: cx.new(|cx| CalendarState::new(window, cx)),
            date: cx.new(|cx| DatePickerState::new(window, cx)),
            dates: cx.new(|cx| DatePickerState::range(window, cx).number_of_months(2)),
            color,
            table,
            empty_table: cx.new(|cx| {
                DataTable::new_with_columns(
                    data::model(0),
                    &[240., 170., 160.],
                    data::display,
                    window,
                    cx,
                )
            }),
            tree: cx.new(|cx| TreeState::new(cx).items(tree_items())),
            subscriptions,
        }
    }
}
impl Render for Catalog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keep observers alive for values changed by child views.
        debug_assert!(self.subscriptions.len() >= 4);
        let ui = Theme::get(cx);
        div()
            .w_full()
            .min_w_0()
            .text_size(px(FONT_BODY))
            .flex()
            .flex_col()
            .gap_2()
            .when(supports_sizes(self.kind), |this| {
                this.child(ui.label(
                    format!("{} · {:.0} px", self.size.name(), self.size.height()),
                    MUTED,
                    FONT_META,
                ))
            })
            .child(self.page(ui, cx))
    }
}
fn panel(ui: Theme, title: &'static str, content: impl IntoElement) -> Div {
    crate::pages::sample(ui, title, content)
        .w_full()
        .flex_none()
}

fn column() -> Div {
    div().flex().flex_col().gap_3().min_w_0()
}
fn row() -> Div {
    div().flex().flex_wrap().items_center().gap_4()
}

#[cfg(all(test, target_os = "linux"))]
mod regression;

fn editor(
    value: &'static str,
    multiline: bool,
    masked: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    cx.new(|cx| {
        let state = InputState::new(window, cx)
            .multi_line(multiline)
            .rows(if multiline { 4 } else { 1 })
            .default_value(value);
        if masked { state.masked(true) } else { state }
    })
}
fn combobox(
    items: &'static [&'static str],
    searchable: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<SearchableVec<SharedString>>> {
    assert!(!items.is_empty() && items.len() <= 8);
    let items = items
        .iter()
        .map(|item| SharedString::from(*item))
        .collect::<Vec<_>>();
    cx.new(|cx| {
        SelectState::new(SearchableVec::new(items), None, window, cx).searchable(searchable)
    })
}
fn new_slider(range: bool, cx: &mut App) -> Entity<SliderState> {
    cx.new(|_| {
        let state = SliderState::new()
            .min(0.)
            .max(100.)
            .step(if range { 5. } else { 1. });
        if range {
            state.default_value(20.0..80.0)
        } else {
            state.default_value(35.)
        }
    })
}
fn step_number(
    state: &Entity<InputState>,
    event: &NumberInputEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let NumberInputEvent::Step(action) = event;
    state.update(cx, |state, cx| {
        let value = state.value().parse::<u16>().unwrap_or(0);
        let next = match action {
            StepAction::Increment => value.saturating_add(1).min(1000),
            StepAction::Decrement => value.saturating_sub(1),
        };
        state.set_value(next.to_string(), window, cx);
    });
}
fn tree_items() -> Vec<TreeItem> {
    vec![
        TreeItem::new("workspace", "Workspace")
            .expanded(true)
            .children([
                TreeItem::new("saves", "Savegames").children([
                    TreeItem::new("campus", "Campus sandbox"),
                    TreeItem::new("garage", "Garage sandbox"),
                ]),
                TreeItem::new("packages", "Packages")
                    .child(TreeItem::new("example", "Example pack")),
                TreeItem::new("locked", "Unavailable item").disabled(true),
            ]),
        TreeItem::new("readme", "README.md"),
    ]
}

impl Catalog {
    pub fn new_sized(
        size: noryx_ui::ControlSize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut catalog = Self::new(window, cx);
        catalog.size = size;
        catalog
    }
    fn control_size(&self) -> c::Size {
        self.size.into()
    }
}

#[cfg(windows)]
pub(super) fn audit_overlay(
    kind: Kind,
    entity: Entity<Catalog>,
    window: &mut Window,
    cx: &mut App,
) {
    views::open_example(kind, entity, window, cx);
}

pub(super) fn supports_sizes(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Checkboxes
            | Kind::Radio
            | Kind::Slider
            | Kind::RangeSlider
            | Kind::NumberInput
            | Kind::TextArea
            | Kind::Password
            | Kind::Combobox
            | Kind::Calendar
            | Kind::DatePicker
            | Kind::DateRange
            | Kind::ColorPicker
            | Kind::Tabs
            | Kind::Tags
    )
}
