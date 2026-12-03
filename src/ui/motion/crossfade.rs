//! Keep the outgoing page visible beneath the incoming page; never fade the canvas to black.
use super::*;
const DURATION: Duration = Duration::from_millis(220);

pub(in crate::ui) fn active(start: Option<Instant>) -> bool {
    start.is_some_and(|start| start.elapsed() < DURATION)
}
pub(in crate::ui) fn crossfade(
    old: Option<AnyElement>,
    new: AnyElement,
    start: Option<Instant>,
    background: Hsla,
    fill: bool,
) -> AnyElement {
    Crossfade {
        old,
        new: Some(new),
        start,
        background,
        fill,
    }
    .into_any_element()
}
struct Crossfade {
    old: Option<AnyElement>,
    new: Option<AnyElement>,
    start: Option<Instant>,
    background: Hsla,
    fill: bool,
}
impl IntoElement for Crossfade {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for Crossfade {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let elapsed = self.start.map_or(DURATION, |start| start.elapsed());
        let phase = ease_in_out((elapsed.as_secs_f32() / DURATION.as_secs_f32()).clamp(0., 1.));
        let transitioning = self.old.is_some() && phase < 1.;
        let mut frame = div()
            .relative()
            .w_full()
            .min_w_0()
            .bg(self.background)
            .when(self.fill, |frame| frame.h_full().flex_1().min_h_0())
            .overflow_hidden();
        if transitioning {
            window.request_animation_frame();
            // Old controls remain under a full incoming hit-test layer and cannot receive input.
            frame = frame.child(
                div()
                    .id("crossfade-outgoing")
                    .absolute()
                    .inset_0()
                    .children(self.old.take()),
            );
        }
        let layer = div()
            .id("crossfade-incoming")
            .relative()
            .w_full()
            .min_w_0()
            .bg(self.background)
            .occlude()
            .when(self.fill, |layer| layer.h_full().flex().flex_1().min_h_0())
            .opacity(if transitioning { phase } else { 1. })
            .children(self.new.take());
        let mut element = frame.child(layer).into_any_element();
        (element.request_layout(window, cx), element)
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod regression;
