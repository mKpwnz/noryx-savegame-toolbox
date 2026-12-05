//! Bounded, frame-driven interaction transitions. No timers run after settling.
use super::*;
use std::time::{Duration, Instant};

mod crossfade;
pub use crossfade::{active, crossfade};

#[derive(Clone, Copy, Debug)]
pub struct Tween {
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

pub fn wheel_target(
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

mod surface;
pub use surface::Control;

pub fn background(element: Stateful<Div>, base: Hsla, hover: Hsla, _: f32) -> Control {
    Control::new(element, base, hover, false)
}
pub fn border(element: Stateful<Div>, base: Hsla, hover: Hsla) -> Control {
    Control::new(element, base, hover, true)
}

pub const POPUP_FADE_DURATION: Duration = Duration::from_millis(90);
pub const OPTION_HOVER_DURATION: Duration = Duration::from_millis(70);
/// Fade the existing surface; adds no popup/deferred layer or input delay.
pub fn popup_fade<E: IntoElement + Styled + 'static>(
    id: impl Into<ElementId>,
    surface: E,
) -> impl IntoElement {
    surface.with_animation(
        id,
        Animation::new(POPUP_FADE_DURATION).with_easing(|phase| 1. - (1. - phase).powi(3)),
        |surface, phase| surface.opacity(0.35 + phase * 0.65),
    )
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
