// NORYX modification: host-configured, short popup/option motion.
/// A cubic bezier function like CSS `cubic-bezier`.
///
/// Builder:
///
/// https://cubic-bezier.com
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
    move |t: f32| {
        let one_t = 1.0 - t;
        let one_t2 = one_t * one_t;
        let t2 = t * t;
        let t3 = t2 * t;

        // The Bezier curve function for x and y, where x0 = 0, y0 = 0, x3 = 1, y3 = 1
        let _x = 3.0 * x1 * one_t2 * t + 3.0 * x2 * one_t * t2 + t3;
        let y = 3.0 * y1 * one_t2 * t + 3.0 * y2 * one_t * t2 + t3;

        y
    }
}

pub type OptionHoverProvider =
    fn(gpui::Stateful<gpui::Div>, gpui::Hsla, gpui::Hsla, bool, bool) -> gpui::AnyElement;
struct PopupMotion {
    duration: std::time::Duration,
    hover: OptionHoverProvider,
}
impl gpui::Global for PopupMotion {}
pub fn set_popup_motion(
    cx: &mut gpui::App,
    duration: std::time::Duration,
    hover: OptionHoverProvider,
) {
    cx.set_global(PopupMotion { duration, hover });
}
pub fn popup_fade<E: gpui::IntoElement + gpui::Styled + 'static>(
    id: impl Into<gpui::ElementId>,
    surface: E,
    cx: &gpui::App,
) -> impl gpui::IntoElement {
    use gpui::AnimationExt;
    let duration = cx
        .try_global::<PopupMotion>()
        .map_or(std::time::Duration::from_millis(90), |motion| {
            motion.duration
        });
    surface.with_animation(
        id,
        gpui::Animation::new(duration).with_easing(|phase| 1. - (1. - phase).powi(3)),
        |surface, phase| surface.opacity(0.35 + phase * 0.65),
    )
}
pub fn option_hover(
    surface: gpui::Stateful<gpui::Div>,
    base: gpui::Hsla,
    hover: gpui::Hsla,
    enabled: bool,
    highlighted: bool,
    cx: &gpui::App,
) -> gpui::AnyElement {
    use gpui::{InteractiveElement, IntoElement, Styled, prelude::FluentBuilder};
    if let Some(motion) = cx.try_global::<PopupMotion>() {
        return (motion.hover)(surface, base, hover, enabled, highlighted);
    }
    surface
        .bg(if enabled && highlighted { hover } else { base })
        .when(enabled, |surface| surface.hover(|style| style.bg(hover)))
        .into_any_element()
}
