use crate::input::TextInput;
use crate::*;
use gpui::{prelude::*, *};
use std::time::Duration;
impl Theme {
    pub fn island(&self) -> Div {
        div().rounded(px(8.)).bg(self.rgb(BG)).overflow_hidden()
    }
    pub fn selection(&self, id: impl Into<ElementId>, selected: bool) -> Control {
        div()
            .id(id)
            .w_full()
            .min_w_0()
            .rounded(px(4.))
            .cursor_pointer()
            .bg(self.rgb(if selected { ACCENT_BG } else { SURFACE }))
            .map(|element| {
                motion::background(
                    element,
                    self.rgb(if selected { ACCENT_BG } else { SURFACE }),
                    self.rgb(if selected { ACCENT_BG } else { 0x26272F }),
                    0.,
                )
            })
    }
    pub fn refresh_button(&self, id: &'static str, enabled: bool) -> Control {
        div()
            .id(id)
            .size(px(32.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .bg(self.rgb(SURFACE))
            .opacity(if enabled { 1. } else { 0.45 })
            .when(enabled, |button| button.cursor_pointer())
            .map(|element| {
                motion::background(
                    element,
                    self.rgb(SURFACE),
                    self.rgb(if enabled { 0x26272F } else { SURFACE }),
                    0.,
                )
            })
            .child(
                svg()
                    .path("refresh.svg")
                    .size(px(16.))
                    .text_color(self.rgb(TEXT)),
            )
    }
    pub fn brand(
        &self,
        width: f32,
        notice: Option<AnyElement>,
        subtitle: &str,
        version: &str,
    ) -> Div {
        let compact = width < 280.;
        div()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .px(px(if compact { 8. } else { 16. }))
            .flex()
            .items_center()
            .gap(px(if compact { 4. } else { 8. }))
            .child(
                div()
                    .relative()
                    .size(px(if compact { 28. } else { 32. }))
                    .flex_shrink_0()
                    .child(
                        svg()
                            .path("noryx-symbol-accent.svg")
                            .absolute()
                            .inset_0()
                            .size_full()
                            .text_color(self.rgb(ACCENT)),
                    )
                    .child(
                        svg()
                            .path("noryx-symbol-light.svg")
                            .absolute()
                            .inset_0()
                            .size_full()
                            .text_color(self.rgb(TEXT)),
                    ),
            )
            .map(|brand| {
                brand.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            svg()
                                .path("noryx-lettering.svg")
                                .w(px(if compact { 88. } else { 104. }))
                                .h(px(15.))
                                .text_color(self.rgb(TEXT)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(if compact { 4. } else { 8. }))
                                .child(
                                    self.label(subtitle.to_owned(), TEXT, FONT_SMALL)
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(
                                    self.badge(format!("v{version}"), false)
                                        .text_size(px(FONT_SMALL))
                                        .px_1()
                                        .py(px(1.)),
                                ),
                        ),
                )
            })
            .child(div().flex_1().min_w_0())
            .children(notice)
    }
    pub fn sidebar_item(
        &self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        self.selection(id, selected)
            .p_3()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_3()
            .child(
                svg()
                    .path(icon)
                    .size(px(18.))
                    .flex_shrink_0()
                    .text_color(self.rgb(if selected { ACCENT_TEXT } else { MUTED })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        self.label(title, if selected { ACCENT_TEXT } else { TEXT }, FONT_BODY)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(self.meta(description).mt_1()),
            )
    }
    pub fn heading(
        &self,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Div {
        let ui = *self;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                ui.label(title, TEXT, FONT_HEADING)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(ui.label(subtitle, MUTED, FONT_META))
    }
    pub fn section_title(&self, title: &str, count: usize, action: Option<Control>) -> Div {
        let ui = *self;
        ui.island()
            .h(px(48.))
            .px_4()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .child(
                ui.label(SharedString::from(title.to_owned()), TEXT, FONT_BODY)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(ui.label(count.to_string(), MUTED, FONT_SMALL))
                    .children(action),
            )
    }
    pub fn meta(&self, text: impl Into<SharedString>) -> Div {
        let ui = *self;
        ui.label(text, MUTED, FONT_META)
    }
    pub fn column(&self, width: f32, id: &'static str) -> Stateful<Div> {
        div()
            .id(id)
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
    }
    pub fn choice(
        &self,
        id: String,
        title: String,
        description: String,
        selected: bool,
    ) -> Control {
        let ui = *self;
        ui.selection(SharedString::from(id), selected)
            .p_4()
            .w(px(210.))
            .child(
                ui.label(title, if selected { ACCENT_TEXT } else { TEXT }, FONT_BODY)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(ui.meta(description).mt_2().text_size(px(FONT_SMALL)))
    }
    pub fn input_field(&self, title: &str, hint: &str, field: Entity<TextInput>) -> Div {
        let ui = *self;
        div()
            .flex_1()
            .min_w_0()
            .child(
                ui.label(SharedString::from(title.to_owned()), TEXT, FONT_META)
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(div().mt_2().child(field))
            .child(
                ui.meta(SharedString::from(hint.to_owned()))
                    .mt_2()
                    .text_size(px(FONT_SMALL)),
            )
    }
    pub fn action(&self, id: String, text: &str, tone: Tone, enabled: bool) -> Control {
        let ui = *self;
        let (background, foreground) = tone.colors();
        div()
            .id(SharedString::from(id))
            .h(px(CONTROL_HEIGHT))
            .px_3()
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(FONT_BODY))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(ui.rgb(background))
            .text_color(ui.color(if matches!(tone, Tone::Primary) && ui.dark {
                SIDEBAR
            } else {
                foreground
            }))
            .when(enabled, |button| button.cursor_pointer())
            .map(|element| {
                let base = ui.rgb(background);
                motion::background(
                    element,
                    base,
                    if enabled {
                        base.blend(ui.rgb(TEXT).opacity(0.08))
                    } else {
                        base
                    },
                    0.,
                )
            })
            .child(SharedString::from(text.to_owned()))
    }
    pub fn fallback(&self) -> Div {
        let ui = *self;
        div()
            .size(px(44.))
            .rounded(px(4.))
            .bg(ui.rgb(0x2C2C32))
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("mods.svg")
                    .size(px(21.))
                    .text_color(ui.color(MUTED)),
            )
    }
    pub fn panel(&self, title: &str, count: usize, subtitle: &str, list: Div) -> Div {
        let ui = *self;
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_1()
                    .pb_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        ui.label(SharedString::from(title.to_owned()), TEXT, FONT_TITLE)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui.badge(count.to_string(), false)),
            )
            .child(
                ui.meta(SharedString::from(subtitle.to_owned()))
                    .px_1()
                    .pb_4()
                    .text_size(px(FONT_META)),
            )
            .child(list)
    }
    pub fn row(
        &self,
        title: &str,
        description: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Div {
        let ui = *self;
        div()
            .p_4()
            .mb_2()
            .rounded(px(4.))
            .bg(ui.rgb(SURFACE))
            .flex()
            .items_center()
            .gap_6()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        ui.label(SharedString::from(title.to_owned()), TEXT, FONT_BODY)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(ui.meta(description).mt_2()),
            )
            .child(control)
    }
    pub fn read_only(&self, value: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .flex_col()
            .items_end()
            .gap_1()
            .max_w(px(360.))
            .child(self.label(value, TEXT, FONT_BODY))
            .child(self.label("Read only", MUTED, FONT_SMALL))
    }
    pub fn info_row(
        &self,
        title: &str,
        description: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Div {
        self.row(title, description, self.read_only(value))
    }
    pub fn spinner(&self) -> Div {
        let ui = *self;
        let spinner = svg()
            .path("spinner.svg")
            .size(px(24.))
            .text_color(ui.rgb(ACCENT))
            .with_animation(
                "loading-spinner",
                Animation::new(Duration::from_secs(1)).repeat(),
                |icon, phase| icon.with_transformation(Transformation::rotate(percentage(phase))),
            );
        div().size(px(24.)).child(spinner)
    }
    pub fn component_section(
        &self,
        title: &str,
        description: &str,
        content: impl IntoElement,
    ) -> Div {
        self.island()
            .p_5()
            .flex_shrink_0()
            .child(
                self.label(SharedString::from(title.to_owned()), TEXT, FONT_SECTION)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(self.meta(SharedString::from(description.to_owned())).mt_1())
            .child(div().mt_4().child(content))
    }
}

impl Theme {
    pub fn caption_button(
        &self,
        id: &'static str,
        icon: &'static str,
        close: bool,
    ) -> Stateful<Div> {
        self.caption_button_state(id, icon, close, false)
    }
    pub fn caption_button_state(
        &self,
        id: &'static str,
        icon: &'static str,
        close: bool,
        hovered: bool,
    ) -> Stateful<Div> {
        let ui = *self;
        div()
            .id(id)
            .group(id)
            .w(px(46.))
            .h(px(32.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(ui.rgb(TEXT))
            .when(hovered, |style| {
                style.bg(ui.rgb(if close { 0xC42B1C } else { SURFACE }))
            })
            .hover(|style| {
                style
                    .bg(ui.rgb(if close { 0xC42B1C } else { SURFACE }))
                    .text_color(ui.rgb(if close { 0xFFFFFF } else { TEXT }))
            })
            .child(
                svg()
                    .path(icon)
                    .size(px(16.))
                    .text_color(ui.rgb(if hovered && close { 0xFFFFFF } else { TEXT }))
                    .group_hover(id, |style| {
                        style.text_color(ui.rgb(if close { 0xFFFFFF } else { TEXT }))
                    }),
            )
    }
}

impl Theme {
    pub fn select_trigger(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        open: bool,
    ) -> Control {
        self.select_trigger_state(id, label, open, true)
    }
    pub fn select_trigger_state(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        open: bool,
        enabled: bool,
    ) -> Control {
        motion::border(
            div()
                .id(id)
                .relative()
                .w(px(180.))
                .h(px(CONTROL_HEIGHT))
                .rounded(px(CONTROL_RADIUS))
                .px_3()
                .border_1()
                .border_color(self.rgb(if open { ACCENT } else { BORDER }))
                .bg(self.rgb(SURFACE))
                .flex()
                .items_center()
                .justify_between()
                .opacity(if enabled { 1. } else { 0.45 })
                .when(enabled, |element| element.cursor_pointer())
                .child(self.label(label, TEXT, FONT_BODY))
                .child(
                    svg()
                        .path("chevron-down.svg")
                        .size(px(14.))
                        .text_color(self.rgb(MUTED)),
                ),
            self.rgb(if open { ACCENT } else { BORDER }),
            self.rgb(if enabled { ACCENT } else { BORDER }),
        )
    }
}

impl Theme {
    pub fn select_option(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
        highlighted: bool,
    ) -> Control {
        let base = if selected {
            self.rgb(ACCENT_BG)
        } else if highlighted {
            self.rgb(SURFACE)
        } else {
            self.rgb(SURFACE).opacity(0.)
        };
        motion::background(
            div()
                .id(id)
                .h(px(CONTROL_HEIGHT))
                .w_full()
                .px_2()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .bg(base)
                .child(div().size(px(16.)).flex_shrink_0().when(selected, |slot| {
                    slot.child(
                        svg()
                            .path("check.svg")
                            .size(px(16.))
                            .text_color(self.rgb(ACCENT_TEXT))
                            .debug_selector(|| "noryx-select-selected".into()),
                    )
                }))
                .child(self.label(label, TEXT, FONT_BODY)),
            base,
            self.rgb(if selected { ACCENT_BG } else { SURFACE }),
            0.,
        )
    }
}

impl Theme {
    pub fn navigation_item(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        let name = name.into();
        let base = self.rgb(if selected { SURFACE } else { SIDEBAR });
        motion::background(
            div()
                .id(id)
                .h(px(34.))
                .px_3()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .child(
                    svg()
                        .path(icon)
                        .size(px(14.))
                        .text_color(self.rgb(if selected { ACCENT_TEXT } else { MUTED })),
                )
                .when(!name.is_empty(), |element| {
                    element.child(
                        self.label(name, if selected { TEXT } else { MUTED }, FONT_BODY)
                            .font_weight(FontWeight::MEDIUM),
                    )
                }),
            base,
            self.rgb(SURFACE),
            0.,
        )
    }
    /// A fixed icon-only destination using the same navigation style and hover behavior.
    pub fn navigation_icon(
        &self,
        id: impl Into<ElementId>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        self.navigation_item(id, "", icon, selected)
            .w(px(34.))
            .px_0()
            .gap_0()
            .flex_shrink_0()
            .justify_center()
    }
    pub fn compact_sidebar_item(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        self.selection(id, selected)
            .h(px(CONTROL_HEIGHT))
            .flex_shrink_0()
            .debug_selector(|| "noryx-compact-sidebar-row".into())
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .child(
                svg()
                    .path(icon)
                    .size(px(16.))
                    .flex_shrink_0()
                    .text_color(self.rgb(if selected { ACCENT_TEXT } else { MUTED })),
            )
            .child(
                self.label(name, if selected { ACCENT_TEXT } else { TEXT }, FONT_BODY)
                    .font_weight(FontWeight::MEDIUM),
            )
    }
    pub fn input_contents(&self, child: impl IntoElement) -> Div {
        div()
            .h(px(34.))
            .w_full()
            .px_3()
            .py(px(7.))
            .bg(self.rgb(self.input()))
            .child(child)
    }
    pub fn input_frame(&self, root: Stateful<Div>, focused: bool, enabled: bool) -> Control {
        let base = self.rgb(if focused { ACCENT } else { BORDER });
        motion::border(
            root.h(px(CONTROL_HEIGHT))
                .flex_shrink_0()
                .border_1()
                .flex()
                .bg(self.rgb(self.input()))
                .text_color(self.rgb(TEXT))
                .rounded(px(CONTROL_RADIUS))
                .overflow_hidden()
                .line_height(px(20.))
                .text_size(px(FONT_BODY))
                .opacity(if enabled { 1. } else { 0.45 }),
            base,
            if enabled { self.rgb(ACCENT) } else { base },
        )
    }
}

impl Theme {
    /// A compact accent action; unlike a selection row, it never fills its parent.
    pub fn navigation_action(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: &'static str,
    ) -> Control {
        let base = self.rgb(ACCENT_BG).opacity(0.78);
        motion::background(
            div()
                .id(id)
                .w_auto()
                .flex_shrink_0()
                .h(px(34.))
                .px_3()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .whitespace_nowrap()
                .child(
                    svg()
                        .path(icon)
                        .size(px(14.))
                        .flex_shrink_0()
                        .text_color(self.rgb(ACCENT_TEXT)),
                )
                .child(
                    self.label(label, ACCENT_TEXT, FONT_META)
                        .font_weight(FontWeight::MEDIUM),
                ),
            base,
            self.rgb(ACCENT_BG),
            0.,
        )
    }
}
