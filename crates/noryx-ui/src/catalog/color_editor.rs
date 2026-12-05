//! Color picker with explicit trigger, presets, an HSV field and synchronized formats.
use super::{
    color_model::{Color, Format},
    controls as c,
};
use crate::{ControlSize, Theme};
use c::{
    Sizable,
    button::Button,
    input::{Input, InputEvent, InputState},
    popover::Popover,
    scroll::ScrollableElement,
    slider::{Slider, SliderState},
    tab::{Tab, TabBar},
};
use gpui::{prelude::*, *};
use std::{cell::Cell, rc::Rc};
pub struct ColorEditor {
    value: Color,
    tab: usize,
    fields: [Entity<InputState>; 3],
    last: [String; 3],
    hue: Entity<SliderState>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    error: SharedString,
    _subscriptions: Vec<Subscription>,
}
impl ColorEditor {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let value = Color::from_hex("#0792F1").expect("Valid primary color");
        let last = [
            value.format(Format::Hex),
            value.format(Format::Rgb),
            value.format(Format::Hsl),
        ];
        let fields = std::array::from_fn(|i| {
            cx.new(|cx| InputState::new(window, cx).default_value(last[i].clone()))
        });
        let hue = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(360.)
                .step(1.)
                .default_value(value.to_hsv()[0] * 360.)
        });
        let mut subscriptions = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            subscriptions.push(cx.subscribe_in(
                field,
                window,
                move |this, _, event, window, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.edited(index, window, cx);
                    }
                },
            ));
        }
        subscriptions.push(cx.observe_in(&hue, window, |this, _, window, cx| {
            let h = this.hue.read(cx).value().end() / 360.;
            let [_, s, v] = this.value.to_hsv();
            let value = Color::hsv(h, s, v, this.value.a);
            if (value.r - this.value.r).abs()
                + (value.g - this.value.g).abs()
                + (value.b - this.value.b).abs()
                > 0.0001
            {
                this.value = value;
                this.sync(window, cx);
            }
        }));
        Self {
            value,
            tab: 0,
            fields,
            last,
            hue,
            bounds: Rc::new(Cell::new(Bounds::default())),
            error: "".into(),
            _subscriptions: subscriptions,
        }
    }
    pub fn value(&self) -> Color {
        self.value
    }
    fn edited(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.fields[index].read(cx).value().to_string();
        if text == self.last[index] {
            return;
        }
        self.last[index] = text.clone();
        match Color::parse([Format::Hex, Format::Rgb, Format::Hsl][index], &text) {
            Ok(value) => {
                self.value = value;
                self.sync_fields(Some(index), window, cx);
            }
            Err(error) => {
                self.error = error.to_string().into();
                cx.notify();
            }
        }
    }
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_fields(None, window, cx);
    }
    fn sync_fields(&mut self, skip: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let values = [
            self.value.format(Format::Hex),
            self.value.format(Format::Rgb),
            self.value.format(Format::Hsl),
        ];
        for (index, field) in self.fields.iter().enumerate() {
            if skip == Some(index) {
                continue;
            }
            let value = values[index].clone();
            self.last[index] = value.clone();
            if field.read(cx).value().as_ref() != value {
                field.update(cx, |field, cx| field.set_value(value, window, cx));
            }
        }
        let hue = self.value.to_hsv()[0] * 360.;
        if (self.hue.read(cx).value().end() - hue).abs() > 0.01 {
            self.hue
                .update(cx, |state, cx| state.set_value(hue, window, cx));
        }
        self.error = "".into();
        cx.notify();
    }
    fn choose_field(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bounds = self.bounds.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        let saturation = ((position.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
        let brightness = (1. - (position.y - bounds.top()) / bounds.size.height).clamp(0., 1.);
        let hue = self.hue.read(cx).value().end() / 360.;
        self.value = Color::hsv(hue, saturation, brightness, self.value.a);
        self.sync(window, cx);
    }
    fn swatch(&self, index: u64, color: Color, cx: &Context<Self>) -> impl IntoElement {
        let selected = self.value.format(Format::Hex) == color.format(Format::Hex);
        div()
            .id(("color-swatch", index))
            .size(px(24.))
            .flex_shrink_0()
            .rounded(px(4.))
            .bg(gpui::Rgba {
                r: color.r,
                g: color.g,
                b: color.b,
                a: 1.,
            })
            .border_1()
            .border_color(if selected {
                white()
            } else {
                transparent_black()
            })
            .cursor_pointer()
            .hover(|style| style.opacity(0.7))
            .debug_selector(move || format!("color-swatch-{index}"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.value = color;
                this.sync(window, cx);
            }))
    }
    fn field(&self, cx: &Context<Self>) -> impl IntoElement {
        let hue = self.hue.read(cx).value().end() / 360.;
        let rgb_value = Color::hsv(hue, 1., 1., 1.);
        let color = gpui::Rgba {
            r: rgb_value.r,
            g: rgb_value.g,
            b: rgb_value.b,
            a: 1.,
        };
        let anchor = self.bounds.clone();
        let [_, s, v] = self.value.to_hsv();
        div()
            .id("color-field")
            .relative()
            .h(px(190.))
            .w_full()
            .rounded(px(4.))
            .overflow_hidden()
            .cursor_crosshair()
            .bg(linear_gradient(
                90.,
                linear_color_stop(white(), 0.),
                linear_color_stop(color, 1.),
            ))
            .child(div().absolute().inset_0().bg(linear_gradient(
                180.,
                linear_color_stop(black().opacity(0.), 0.),
                linear_color_stop(black(), 1.),
            )))
            .child(
                div()
                    .absolute()
                    .left(relative(s))
                    .top(relative(1. - v))
                    .ml(px(-5.))
                    .mt(px(-5.))
                    .size(px(10.))
                    .rounded_full()
                    .border_2()
                    .border_color(white()),
            )
            .child(
                canvas(move |bounds, _, _| anchor.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.choose_field(event.position, window, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    this.choose_field(event.position, window, cx);
                }
            }))
    }
}
impl Render for ColorEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::get(cx);
        let tabs = TabBar::new("color-tabs")
            .segmented()
            .selected_index(self.tab)
            .with_size(c::Size::Small)
            .children(
                ["Presets", "Color field", "Values"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, label)| {
                        Tab::new()
                            .label(label)
                            .debug_selector(move || format!("color-tab-{index}"))
                    }),
            )
            .on_click(cx.listener(|this, index: &usize, _, cx| {
                this.tab = *index;
                cx.notify();
            }));
        let mut body = div().w(px(340.)).flex().flex_col().gap_3().child(tabs);
        match self.tab {
            0 => {
                let mut presets = div()
                    .id("color-presets")
                    .max_h(px(320.))
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap_1();
                let mut brand = div().flex().gap_1().flex_shrink_0();
                for (index, hex) in [
                    "#0792F1", "#2BB673", "#E9B949", "#E45D70", "#A78BFA", "#38C9CE", "#FFFFFF",
                    "#09090B",
                ]
                .into_iter()
                .enumerate()
                {
                    brand = brand.child(self.swatch(
                        1000 + index as u64,
                        Color::from_hex(hex).expect("Valid brand color"),
                        cx,
                    ));
                }
                presets = presets.child(brand);
                // Restore a complete shade palette rather than eight isolated colors.
                for (family_index, family) in c::ColorName::all().into_iter().enumerate() {
                    let mut row = div().flex().gap_1().flex_shrink_0();
                    for (shade_index, shade) in
                        [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950]
                            .into_iter()
                            .enumerate()
                    {
                        let rgba: gpui::Rgba = family.scale(shade).into();
                        let color = Color {
                            r: rgba.r,
                            g: rgba.g,
                            b: rgba.b,
                            a: 1.,
                        };
                        row = row.child(self.swatch(
                            (family_index * 11 + shade_index) as u64,
                            color,
                            cx,
                        ));
                    }
                    presets = presets.child(row);
                }
                body = body.child(presets);
            }
            1 => {
                body = body
                    .child(self.field(cx))
                    .child(ui.meta("Hue"))
                    .child(Slider::new(&self.hue))
            }
            _ => {
                for (index, label) in ["HEX", "RGB (0–255)", "HSL (degrees, %, %)"]
                    .into_iter()
                    .enumerate()
                {
                    body = body
                        .child(ui.meta(label))
                        .child(Input::new(&self.fields[index]));
                }
            }
        }
        body.child(ui.meta(self.value.format(Format::Hex)))
            .child(ui.meta(self.error.clone()))
    }
}
#[derive(IntoElement)]
pub struct ColorPicker {
    state: Entity<ColorEditor>,
    size: ControlSize,
}
impl ColorPicker {
    pub fn new(state: &Entity<ColorEditor>, size: ControlSize) -> Self {
        Self {
            state: state.clone(),
            size,
        }
    }
}
impl RenderOnce for ColorPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use c::Sizable;
        let value = self.state.read(cx).value();
        let editor = self.state.clone();
        Popover::new(("color-editor", self.state.entity_id()))
            .trigger(
                Button::new("color-trigger")
                    .debug_selector(|| "catalog-color-trigger".into())
                    .outline()
                    .label(format!("Pick color · {}", value.format(Format::Hex)))
                    .icon(c::IconName::Palette)
                    .with_size(c::Size::from(self.size)),
            )
            .content(move |_, _, _| editor.clone())
    }
}
