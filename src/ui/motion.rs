//! Bounded, frame-driven interaction transitions. No timers run after settling.
use super::*;
use std::time::{Duration, Instant};

pub(super) fn fade<E: IntoElement + Styled + 'static>(
    content: E,
    name: &'static str,
    revision: u64,
) -> AnyElement {
    if revision == 0 {
        return content.into_any_element();
    }
    content
        .with_animation(
            SharedString::from(format!("{name}-{revision}")),
            Animation::new(Duration::from_millis(160)).with_easing(ease_in_out),
            |element, phase| element.opacity(phase),
        )
        .into_any_element()
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Tween {
    pub from: f32,
    pub to: f32,
    pub start: Instant,
    pub duration: Duration,
}
impl Tween {
    pub fn value(self, now: Instant) -> (f32, bool) {
        let phase = (now.saturating_duration_since(self.start).as_secs_f32()
            / self.duration.as_secs_f32().max(0.001))
        .clamp(0., 1.);
        let eased = 1. - (1. - phase).powi(3);
        (self.from + (self.to - self.from) * eased, phase < 1.)
    }
}

pub(super) fn wheel_target(
    current: f32,
    pending: Option<Tween>,
    delta: f32,
    maximum: f32,
    now: Instant,
) -> Option<Tween> {
    if ![current, delta, maximum]
        .iter()
        .all(|value| value.is_finite())
        || maximum <= 0.5
        || delta == 0.
    {
        return None;
    }
    let current = current.clamp(-maximum, 0.);
    let origin = pending
        .filter(|tween| (tween.to - current).signum() == delta.signum())
        .map_or(current, |tween| tween.to);
    let target = (origin + delta.clamp(-maximum, maximum)).clamp(-maximum, 0.);
    ((target - current).abs() > 0.01).then_some(Tween {
        from: current,
        to: target,
        start: now,
        duration: Duration::from_millis(140),
    })
}

#[derive(Clone, Copy)]
struct HoverState {
    tween: Tween,
    hovered: bool,
}

pub(super) fn background(
    element: Stateful<Div>,
    base: Hsla,
    hover: Hsla,
    inset: f32,
) -> Stateful<Div> {
    surface(element, base, hover, inset, false)
}
pub(super) fn border(element: Stateful<Div>, base: Hsla, hover: Hsla) -> Stateful<Div> {
    surface(element, base, hover, 0., true)
}
fn surface(
    element: Stateful<Div>,
    base: Hsla,
    hover: Hsla,
    inset: f32,
    border: bool,
) -> Stateful<Div> {
    element
        .relative()
        .on_hover(|_, window, _| window.refresh())
        .child(
            div()
                .absolute()
                .inset(px(if border { -1. } else { 0. }))
                .child(HoverPaint {
                    base,
                    hover,
                    border,
                    radius: if border { 4. } else { 4. - inset },
                }),
        )
}
struct HoverPaint {
    base: Hsla,
    hover: Hsla,
    border: bool,
    radius: f32,
}
impl IntoElement for HoverPaint {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for HoverPaint {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;
    fn id(&self) -> Option<ElementId> {
        Some("soft-hover-surface".into())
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
    ) -> (LayoutId, ()) {
        let style = Style {
            size: size(relative(1.).into(), relative(1.).into()),
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) -> Hitbox {
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        _: &mut App,
    ) {
        let Some(id) = id else {
            return;
        };
        let now = Instant::now();
        let hovered = hitbox.is_hovered(window);
        let amount = window.with_element_state(id, |state: Option<HoverState>, window| {
            let mut state = state.unwrap_or(HoverState {
                tween: Tween {
                    from: 0.,
                    to: 0.,
                    start: now,
                    duration: Duration::from_millis(120),
                },
                hovered: false,
            });
            let (current, _) = state.tween.value(now);
            if hovered != state.hovered {
                state.hovered = hovered;
                state.tween = Tween {
                    from: current,
                    to: if hovered { 1. } else { 0. },
                    start: now,
                    duration: Duration::from_millis(120),
                };
            }
            let (value, active) = state.tween.value(now);
            if active && state.tween.from != state.tween.to {
                window.request_animation_frame();
            }
            (value, state)
        });
        let color = self.base.blend(self.hover.opacity(amount));
        window.paint_quad(quad(
            bounds,
            px(self.radius),
            if self.border { rgba(0).into() } else { color },
            px(if self.border { 1. } else { 0. }),
            color,
            BorderStyle::default(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::wheel_target;
    use std::time::{Duration, Instant};
    #[test]
    fn animation_settles_without_overshoot_and_reverses_from_current_position() {
        let now = Instant::now();
        let tween = wheel_target(-20., None, -100., 500., now).unwrap();
        let (middle, active) = tween.value(now + Duration::from_millis(70));
        assert!(active && (-120. ..-20.).contains(&middle));
        let reversed = wheel_target(middle, Some(tween), 30., 500., now).unwrap();
        assert_eq!(reversed.from, middle);
        assert!((reversed.to - middle - 30.).abs() < 0.001);
        assert_eq!(tween.value(now + Duration::from_secs(2)), (-120., false));
    }
    #[test]
    fn rapid_wheel_steps_accumulate_but_boundaries_and_invalid_values_are_safe() {
        let now = Instant::now();
        let first = wheel_target(0., None, -90., 200., now).unwrap();
        assert_eq!(
            wheel_target(-10., Some(first), -90., 200., now).unwrap().to,
            -180.
        );
        assert_eq!(
            wheel_target(-10., Some(first), -9999., 200., now)
                .unwrap()
                .to,
            -200.
        );
        assert!(wheel_target(-200., None, -50., 200., now).is_none());
        assert!(wheel_target(0., None, f32::NAN, 200., now).is_none());
        assert!(wheel_target(0., None, -50., 0., now).is_none());
    }
}
