//! Shared short-delay tooltip host using GPUI's public tooltip layer.
use crate::{Theme, tokens::*};
use gpui::{prelude::*, *};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};
pub const SHOW_DELAY: Duration = Duration::from_millis(120);
pub type Builder = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;
#[derive(Default)]
struct State {
    entered: Option<Instant>,
    view: Option<AnyView>,
}
/// Attach timing to a real interactive surface; no global mouse input is used.
pub fn attach(
    element: Stateful<Div>,
    id: ElementId,
    build: Builder,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let state = window.use_keyed_state(id, cx, |_, _| State::default());
    let hover = state.clone();
    element
        .relative()
        .on_hover(move |inside, window, cx| {
            hover.update(cx, |state, _| {
                state.entered = inside.then(Instant::now);
                state.view = None;
            });
            window.refresh();
        })
        .child(
            canvas(
                move |bounds, window, cx| {
                    let entered = state.read(cx).entered;
                    let Some(entered) = entered else {
                        return;
                    };
                    if !bounds.contains(&window.mouse_position()) {
                        return;
                    }
                    if entered.elapsed() < SHOW_DELAY {
                        window.request_animation_frame();
                        return;
                    }
                    let cached = state.read(cx).view.clone();
                    let view = cached.unwrap_or_else(|| {
                        let view = build(window, cx);
                        state.update(cx, |state, _| state.view = Some(view.clone()));
                        view
                    });
                    let visible = state.clone();
                    window.set_tooltip(AnyTooltip {
                        view,
                        mouse_position: window.mouse_position(),
                        check_visible_and_update: Rc::new(move |_, window, cx| {
                            visible.read(cx).entered.is_some()
                                && bounds.contains(&window.mouse_position())
                        }),
                    });
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
}
#[derive(IntoElement)]
pub struct Host {
    id: ElementId,
    child: AnyElement,
    label: SharedString,
}
pub fn text(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    child: impl IntoElement,
) -> Host {
    Host {
        id: id.into(),
        child: child.into_any_element(),
        label: label.into(),
    }
}
impl RenderOnce for Host {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = self.label;
        let id = self.id;
        attach(
            div()
                .id(id.clone())
                .flex_none()
                .debug_selector(|| "noryx-tooltip-host".into())
                .child(self.child),
            id,
            Rc::new(move |_, cx| {
                cx.new(|_| TextTip {
                    label: label.clone(),
                })
                .into()
            }),
            window,
            cx,
        )
    }
}
struct TextTip {
    label: SharedString,
}
impl Render for TextTip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::get(cx);
        div()
            .m_3()
            .px_2()
            .py_1()
            .rounded(px(6.))
            .bg(ui.rgb(SURFACE))
            .border_1()
            .border_color(ui.rgb(BORDER))
            .font_family(ui.font_family())
            .text_size(px(FONT_META))
            .text_color(ui.rgb(TEXT))
            .debug_selector(|| "noryx-tooltip-content".into())
            .child(self.label.clone())
    }
}
