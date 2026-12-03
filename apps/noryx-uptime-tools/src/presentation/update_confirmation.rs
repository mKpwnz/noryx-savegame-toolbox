use super::*;

impl Manager {
    pub(super) fn update_confirmation(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let release = self.updater.confirmation.as_ref()?;
        let ui = self.ui;
        let notes = self.scroller(
            scrollbars::Area::ReleaseNotes,
            div()
                .id("release-notes-scroll")
                .overflow_y_scroll()
                .p_4()
                .child(ui.label(release.notes.clone(), TEXT, 13.)),
            cx,
        );
        let dialog = div().w(px(850.)).max_w(relative(0.94)).h(px(540.)).max_h(relative(0.9))
            .p_5().rounded(px(8.)).bg(ui.rgb(if ui.dark { 0x242429 } else { BG }))
            .border_1().border_color(ui.rgb(BORDER)).shadow_lg().flex().flex_col().gap_4()
            .child(ui.label("Update Uptime Tools", TEXT, 20.).font_weight(FontWeight::SEMIBOLD))
            .child(div().flex().items_center().gap_3()
                .child(ui.badge(format!("Current · v{}", env!("CARGO_PKG_VERSION")), false))
                .child(ui.label("→", MUTED, 16.))
                .child(ui.badge(format!("Target · v{}", release.version), true)))
            .child(ui.meta(if crate::update::test_mode::active() {
                "Local test: only this temporary app copy will be replaced. The public version stays unchanged."
            } else { "The app will download the verified update and restart. Your savegames stay unchanged." }))
            .child(ui.label("Changes in this version", TEXT, 13.).font_weight(FontWeight::SEMIBOLD))
            .child(notes.rounded(px(4.)).bg(ui.rgb(SURFACE)))
            .child(div().flex().flex_shrink_0().justify_end().gap_2()
                .child(ui.button("cancel-app-update", "Not now", false, true)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_update(cx))))
                .child(ui.button("confirm-app-update", "Update and restart", true, true)
                    .on_click(cx.listener(|this, _, _, cx| this.confirm_update(cx)))));
        Some(
            div()
                .id("confirm-update-overlay")
                .absolute()
                .top(px(HEADER_HEIGHT))
                .left_0()
                .right_0()
                .bottom_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgba(0x000000A6))
                .occlude()
                .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
                .child(dialog),
        )
    }
}
