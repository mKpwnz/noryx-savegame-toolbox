//! Compact global status; installation detection never claims the game is running.
use super::*;
use noryx_ui::StatusTone;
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
    pub(super) fn status_bar(&self, cx: &Context<Self>) -> Div {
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
                    .when_some(
                        self.loaded.as_ref().filter(|_| {
                            self.page == Page::ModManager && self.selected_save.is_some()
                        }),
                        |bar, saved| {
                            let hash = saved.source_hash.clone();
                            let short = hash
                                .strip_prefix("sha256:")
                                .unwrap_or(&hash)
                                .chars()
                                .take(12)
                                .collect::<String>();
                            let badge = noryx_ui::motion::background(
                                self.ui
                                    .status_badge(format!("SNAPSHOT {short}"), None)
                                    .id("copy-snapshot-hash")
                                    .flex_none()
                                    .cursor_pointer()
                                    .debug_selector(|| "snapshot-hash-badge".into()),
                                self.ui.rgb(BG),
                                self.ui.rgb(HOVER),
                                0.,
                            )
                            .on_click(cx.listener(
                                move |_, _, window, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(hash.clone()));
                                    use noryx_ui::catalog::controls::WindowExt;
                                    window.push_notification(
                                        noryx_ui::catalog::notifications::Notification::success(
                                            "Snapshot SHA-256 copied",
                                        ),
                                        cx,
                                    );
                                },
                            ));
                            bar.child(noryx_ui::tooltip::text(
                                "snapshot-hash-tooltip",
                                format!(
                                    "Snapshot {} · Click to copy full SHA-256",
                                    saved.source_hash
                                ),
                                badge,
                            ))
                        },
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

#[cfg(all(test, target_os = "linux"))]
mod regression {
    use crate::{
        presentation::{Manager, theme},
        save,
    };
    use gpui::{
        AppContext, IntoElement, Modifiers, TestAppContext, WindowAppearance, point, px, size,
    };
    #[gpui::test]
    fn selected_snapshot_hash_copies_exact_source_and_disappears_on_deselection(
        cx: &mut TestAppContext,
    ) {
        let executor = cx.executor();
        executor.allow_parking();
        let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
        let target = slot.clone();
        let (root, cx) = cx.add_window_view(|window, cx| {
            let manager = cx.new(|cx| {
                Manager::with_preferences(
                    window,
                    cx,
                    WindowAppearance::Dark,
                    theme::Preferences::default(),
                )
            });
            *target.borrow_mut() = Some(manager.clone());
            noryx_ui::catalog::Root::new(manager, window, cx)
        });
        let manager = slot.borrow_mut().take().unwrap();
        manager.update(cx, |this, cx| {
            this.selected_save = Some("synthetic.save".into());
            this.loaded = Some(save::decode(crate::editor::tests::fixture(b"CSIMD")).unwrap());
            this.sync_editor(cx);
        });
        let expected =
            manager.read_with(cx, |this, _| save::hash(&this.loaded.as_ref().unwrap().raw));
        for _ in 0..3 {
            cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
                root.clone().into_any_element()
            });
            executor.run_until_parked();
        }
        let badge = cx.debug_bounds("snapshot-hash-badge").unwrap();
        assert_eq!(badge.size.height, px(24.));
        cx.simulate_click(badge.center(), Modifiers::default());
        let copied = cx.update(|_, cx| cx.read_from_clipboard().unwrap().text().unwrap());
        assert_eq!(copied, expected);
        for (page, visible) in [
            (crate::presentation::Page::Settings, false),
            (crate::presentation::Page::Sandbox, false),
            (crate::presentation::Page::Updates, false),
            (crate::presentation::Page::ModManager, true),
        ] {
            manager.update(cx, |this, cx| {
                this.open_page(page);
                cx.notify();
            });
            cx.update(|_, cx| noryx_ui::text::TextAudit::enable(cx));
            cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
                root.clone().into_any_element()
            });
            let labels = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
            assert_eq!(
                labels
                    .iter()
                    .any(|label| label.text.starts_with("SNAPSHOT ")),
                visible
            );
            assert!(manager.read_with(cx, |this, _| this.loaded.is_some()
                && this.selected_save.is_some()));
        }
        manager.update(cx, |this, cx| this.leave_savegame(cx));
        assert!(manager.read_with(cx, |this, _| this.loaded.is_none()
            && this.selected_save.is_none()));
        // draw() retains historical debug-selector bounds. Inspect a fresh label audit
        // to prove removal instead of treating old bounds as a still-visible badge.
        cx.update(|_, cx| noryx_ui::text::TextAudit::enable(cx));
        cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
            root.clone().into_any_element()
        });
        let labels = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
        assert!(labels.iter().any(|label| label.text == "READY"));
        assert!(
            !labels
                .iter()
                .any(|label| label.text.starts_with("SNAPSHOT "))
        );
    }
}
