//! Live reference page built from the same primitives as the application.
use super::mod_cards::Tone;
use super::*;

impl Ui {
    fn component_section(&self, title: &str, description: &str, content: impl IntoElement) -> Div {
        self.island()
            .p_5()
            .flex_shrink_0()
            .child(
                self.label(SharedString::from(title.to_owned()), TEXT, 16.)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(self.meta(SharedString::from(description.to_owned())).mt_1())
            .child(div().mt_4().child(content))
    }
}

impl Manager {
    fn component_actions(&self) -> Div {
        let ui = self.ui;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(ui.button("sample-primary", "Primary action", true, true))
            .child(ui.button("sample-secondary", "Secondary action", false, true))
            .child(ui.button("sample-disabled", "Disabled", false, false))
            .child(ui.action("sample-add".into(), "+ Add", Tone::Primary, true))
            .child(ui.action("sample-undo".into(), "Undo", Tone::Success, true))
            .child(ui.action("sample-remove".into(), "Remove", Tone::Removal, true))
            .child(ui.action("sample-protected".into(), "Protected", Tone::Warning, false))
            .child(ui.refresh_button("sample-refresh", true))
    }

    fn component_badges(&self) -> Div {
        let ui = self.ui;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(ui.snapshot_badge("AUTO", Some(true), false))
            .child(ui.snapshot_badge("MANUAL", Some(false), false))
            .child(ui.snapshot_badge("VARIANT", Some(true), false))
            .child(ui.snapshot_badge("MANUAL", None, false))
            .child(ui.badge("Version 0.1.8", false))
            .child(ui.badge("Selected", true))
    }

    fn component_choices(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut choices = div().flex().flex_wrap().gap_3();
        for (index, selected, title) in [
            (0, !self.component_choice, "Garage"),
            (1, self.component_choice, "Campus"),
        ] {
            choices = choices.child(
                ui.choice(
                    format!("sample-choice-{index}"),
                    title.into(),
                    "Interactive selection tile".into(),
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.component_choice = index == 1;
                    cx.notify();
                })),
            );
        }
        choices.child(
            ui.choice(
                "sample-unavailable".into(),
                "MMR EDD".into(),
                "Requires a deeper rack".into(),
                false,
            )
            .opacity(0.45),
        )
    }

    fn component_mods(&self) -> Div {
        let ui = self.ui;
        let mut cards = div().flex().flex_col().gap_2();
        for (index, tone, note, action, action_tone, enabled) in [
            (
                0,
                Tone::Neutral,
                "In use · Remove equipment in Uptime first",
                "Protected",
                Tone::Warning,
                false,
            ),
            (
                1,
                Tone::Neutral,
                "Unused hardware · Eligible for removal",
                "Remove",
                Tone::Removal,
                true,
            ),
            (
                2,
                Tone::Success,
                "Added to the planned variant",
                "Undo",
                Tone::Success,
                true,
            ),
            (
                3,
                Tone::Removal,
                "Removed from the planned variant",
                "Undo",
                Tone::Removal,
                true,
            ),
        ] {
            cards = cards.child(self.mod_card(
                "com.noryx.hardware.servers",
                "0.1.6",
                note.into(),
                tone,
                ui.action(format!("sample-mod-{index}"), action, action_tone, enabled),
            ));
        }
        cards
    }

    fn component_activity(&self) -> Div {
        let ui = self.ui;
        let mut plan = crate::progress::Checklist::new(&[
            ("read", "Read the snapshot"),
            ("validate", "Validate selected mods"),
            ("save", "Create the new variant"),
        ]);
        plan.accept("@step:validate|Preview only · Checking package versions and hashes");
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(ui.spinner())
                    .child(ui.label("Operation checklist", TEXT, 14.)),
            )
            .child(ui.checklist(&plan))
    }

    pub(super) fn components_page(&self, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut colors = div().flex().flex_wrap().gap_3();
        for (name, token) in [
            ("Canvas", SIDEBAR),
            ("Island", BG),
            ("Control", SURFACE),
            ("Border", BORDER),
            ("Primary", ACCENT),
            ("Addition", 0x042113),
            ("Removal", 0x290404),
        ] {
            colors = colors.child(
                div()
                    .w(px(100.))
                    .child(div().h(px(40.)).rounded(px(4.)).bg(ui.rgb(token)))
                    .child(ui.meta(name).mt_2())
                    .child(
                        ui.meta(format!("#{:06X}", ui.resolve(token)))
                            .text_size(px(10.)),
                    ),
            );
        }
        div().flex_1().min_h_0().min_w_0().flex().flex_col().gap_2()
            .child(ui.island().p_5().flex_shrink_0().child(ui.heading("Components", "A live reference of the components used throughout Uptime Tools.")))
            .child(self.scroller(scrollbars::Area::Components, div().id("components-scroll").flex_1().min_h_0().overflow_y_scroll()
                .child(div().flex().flex_col().gap_2()
                    .child(ui.component_section("Colors & surfaces", "The current appearance palette. Change System, Light or Dark in Settings.", colors))
                    .child(ui.component_section("Buttons & actions", "Primary, secondary, disabled, mod actions and icon buttons.", self.component_actions()))
                    .child(ui.component_section("Inputs", "36 px height, 1 px border and 4 px corners, shared with buttons and selects.",
                        ui.input_field("Save title", "Edit and focus this preview. It never writes a savegame.", self.component_input.clone())))
                    .child(ui.component_section("Select", "Click to open; use arrows, Enter or Escape. This preview does not change settings.", self.select_button(select::Target::Preview, cx)))
                    .child(ui.component_section("Selection tiles", "Shared with Savegames, Snapshots, maps and EDD profiles.", self.component_choices(cx)))
                    .child(ui.component_section("Snapshot badges", "Save type and actual saved gameplay-modded status are independent.", self.component_badges()))
                    .child(ui.component_section("Mod cards", "Current, protected, added and removed states use the real mod-card component.", self.component_mods()))
                    .child(ui.component_section("Settings rows", "Editable controls are distinct from labeled read-only values.",
                        div().child(ui.row("Preview preference", "An editable control in the actual Settings page.", ui.button("sample-setting", "On", true, true)))
                            .child(ui.info_row("Application language", "A read-only value.", "English"))))
                    .child(ui.component_section("Activity", "The same spinner and prefilled checklist as operation dialogs. This example does no work.", self.component_activity()))), cx))
            .child(ui.island().p_4().flex_shrink_0().child(ui.meta("Component preview · Changes here do not affect your savegames")))
    }
}
