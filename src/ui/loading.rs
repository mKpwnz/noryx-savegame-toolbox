use super::views::meta;
use super::*;
use std::time::Duration;

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Discover,
    Read,
    Review,
    Save,
}

impl Operation {
    fn copy(self) -> (&'static str, &'static str) {
        match self {
            Self::Discover => (
                "Refreshing your library",
                "Finding Uptime, mod locations and saved worlds.",
            ),
            Self::Read => (
                "Loading save details",
                "Reading the snapshot and checking installed mod contents.",
            ),
            Self::Review => (
                "Reviewing your changes",
                "Validating package contents, versions, hashes and dependencies.",
            ),
            Self::Save => (
                "Creating your modded variant",
                "Writing the separate save, source backup and verification receipt.",
            ),
        }
    }
}

impl Manager {
    pub(super) fn loading_overlay(&self, operation: Operation) -> Stateful<Div> {
        let (title, description) = operation.copy();
        let spinner = svg()
            .path("spinner.svg")
            .size(px(30.))
            .text_color(rgb(ACCENT))
            .with_animation(
                "loading-spinner",
                Animation::new(Duration::from_millis(1000)).repeat(),
                |icon, phase| icon.with_transformation(Transformation::rotate(percentage(phase))),
            );
        div()
            .id("loading-overlay")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000A6))
            .occlude()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(px(430.))
                    .max_w_full()
                    .p_6()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(SIDEBAR))
                    .shadow_lg()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .size(px(54.))
                                    .flex_shrink_0()
                                    .rounded_lg()
                                    .bg(rgb(ACCENT_BG))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(spinner),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        label("NORYX SAVEGAME TOOLBOX", ACCENT_TEXT, 9.)
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        label(title, TEXT, 18.)
                                            .mt_2()
                                            .font_weight(FontWeight::SEMIBOLD),
                                    ),
                            ),
                    )
                    .child(meta(description).mt_5().text_size(px(12.)))
                    .when(
                        matches!(operation, Operation::Review | Operation::Save),
                        |dialog| {
                            dialog.child(
                                div()
                                    .mt_4()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(SURFACE))
                                    .child(label(
                                        format!(
                                            "{} additions  ·  {} removals",
                                            self.additions.len(),
                                            self.removals.len()
                                        ),
                                        TEXT,
                                        11.,
                                    )),
                            )
                        },
                    )
                    .child(
                        div()
                            .mt_5()
                            .pt_4()
                            .border_t_1()
                            .border_color(rgb(BORDER))
                            .child(
                                meta("Please wait — this closes automatically.").text_size(px(11.)),
                            )
                            .child(
                                meta("Your original save stays unchanged.")
                                    .mt_1()
                                    .text_size(px(10.)),
                            ),
                    ),
            )
    }
}
