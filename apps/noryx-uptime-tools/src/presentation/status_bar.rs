//! Compact global status; installation detection never claims the game is running.
use super::*;
use noryx_ui::StatusTone;
pub(super) const HEIGHT: f32 = noryx_ui::STATUS_BAR_HEIGHT;
fn connection(discovering: bool, found: bool, error: bool) -> (StatusTone, &'static str) {
    if discovering {
        (StatusTone::Blue, "FINDING UPTIME…")
    } else if !found {
        (StatusTone::Red, "UPTIME NOT FOUND")
    } else if error {
        (StatusTone::Yellow, "UPTIME FOUND · ATTENTION NEEDED")
    } else {
        (StatusTone::Green, "UPTIME FOUND")
    }
}
impl Manager {
    pub(super) fn status_bar(&self) -> Div {
        let (tone, connection) = connection(
            matches!(self.operation, Some(loading::Operation::Discover)),
            self.discovery.game.is_some(),
            self.error,
        );
        let status = if self.error {
            self.status.clone()
        } else if self.operation.is_some() {
            self.activity.detail.clone()
        } else {
            "READY".into()
        };
        let context = self.page.navigation().1.to_uppercase();
        self.ui
            .status_bar()
            .debug_selector(|| "tools-status-bar".into())
            .child(
                self.ui
                    .status_group()
                    .w(px(layout::SIDEBAR_WIDTH))
                    .flex_shrink_0()
                    .debug_selector(|| "tools-status-left".into())
                    .child(
                        self.ui
                            .status_badge(connection, Some(tone))
                            .w_full()
                            .debug_selector(|| "tools-connection-status".into()),
                    ),
            )
            .child(
                self.ui
                    .status_group()
                    .w(px(0.))
                    .flex_1()
                    .debug_selector(|| "tools-status-right".into())
                    .child(
                        self.ui
                            .status_badge(status, None)
                            .debug_selector(|| "tools-activity-status".into()),
                    )
                    .child(
                        self.ui
                            .status_spacer()
                            .debug_selector(|| "tools-status-right-space".into()),
                    )
                    .child(
                        self.ui
                            .status_badge(context, None)
                            .flex_shrink_0()
                            .debug_selector(|| "tools-context-status".into()),
                    ),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::{StatusTone, connection};
    #[test]
    fn installation_status_prioritizes_detection_missing_installation_and_attention() {
        assert_eq!(connection(true, false, false).0, StatusTone::Blue);
        assert_eq!(connection(false, false, false).0, StatusTone::Red);
        assert_eq!(connection(false, true, true).0, StatusTone::Yellow);
        assert_eq!(connection(false, true, false).0, StatusTone::Green);
        assert_eq!(connection(false, true, false).1, "UPTIME FOUND");
        assert_eq!(connection(true, false, false).1, "FINDING UPTIME…");
    }
}
