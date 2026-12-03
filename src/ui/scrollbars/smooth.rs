//! Ease discrete wheel steps; preserve native precise scrolling and direct thumb dragging.
use super::{Area, ScrollState};
use crate::ui::motion;
use gpui::*;
use std::time::Instant;

impl ScrollState {
    pub(super) fn smooth(&self, area: Area, hitbox: Hitbox, window: &mut Window) {
        let wheel = self.clone();
        let line_height = window.line_height();
        window.on_mouse_event(move |event: &ScrollWheelEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || !hitbox.should_handle_scroll(window) {
                return;
            }
            if event.delta.precise() {
                wheel.motion.set(None);
                return;
            }
            let delta = event.delta.pixel_delta(line_height);
            let step = if area.horizontal() {
                if delta.x != px(0.) { delta.x } else { delta.y }
            } else {
                delta.y
            } / px(1.);
            let (_, maximum, current, _) = wheel.measurements(area);
            if let Some(tween) =
                motion::wheel_target(current, wheel.motion.get(), step, maximum, Instant::now())
            {
                wheel.motion.set(Some(tween));
                // Input dispatch has no rendered-view stack. Start with a normal refresh;
                // subsequent animation frames are scheduled only below, during paint.
                window.refresh();
                cx.stop_propagation();
            }
        });
        let Some(tween) = self.motion.get() else {
            return;
        };
        let (_, maximum, _, _) = self.measurements(area);
        let (position, active) = tween.value(Instant::now());
        let mut offset = self.handle.offset();
        if area.horizontal() {
            offset.x = px(position.clamp(-maximum.max(0.), 0.));
        } else {
            offset.y = px(position.clamp(-maximum.max(0.), 0.));
        }
        let changed = self.handle.offset() != offset;
        self.handle.set_offset(offset);
        if active || changed {
            window.request_animation_frame();
        }
        if !active {
            self.motion.set(None);
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod regression;
