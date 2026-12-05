//! Selected icon details inside the existing shared modal.
use super::*;
pub(super) fn open(name: IconName, window: &mut Window, cx: &mut App) {
    let details = cx.new(|_| Details {
        name,
        copied: false,
    });
    noryx_ui::catalog::dialog::open(window, cx, move |dialog, _, _| {
        dialog
            .title(name.info().slug)
            .width(px(640.))
            .child(details.clone())
    });
}
struct Details {
    name: IconName,
    copied: bool,
}
impl Details {
    fn body(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let name = self.name;
        let code = format!("Icon::new(IconName::{})", name.info().identifier);
        let mut sizes = div().flex().flex_wrap().items_end().gap_4();
        for size in noryx_ui::ControlSize::ALL {
            sizes = sizes.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(Icon::new(name).control_size(size).color(ui.rgb(TEXT)))
                    .child(ui.label(
                        format!("{} · {:.0} px", size.name(), size.height()),
                        MUTED,
                        FONT_META,
                    )),
            );
        }
        let categories = name
            .categories()
            .map(|category| category.title)
            .collect::<Vec<_>>()
            .join(" · ");
        ui.island()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        ui.label(name.info().slug, TEXT, FONT_BODY)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui.meta(if categories.is_empty() {
                        "Uncategorized".to_owned()
                    } else {
                        categories
                    })),
            )
            .child(sizes)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(ui.label(code.clone(), TEXT, FONT_META).min_w_0())
                    .child(
                        ui.button(
                            "icons-copy-code",
                            if self.copied { "Copied" } else { "Copy code" },
                            false,
                            true,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(format!(
                                "use noryx_ui::icons::{{Icon, IconName}};\n\n{code}"
                            )));
                            this.copied = true;
                            cx.notify();
                        })),
                    ),
            )
    }
}
impl Render for Details {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.body(Theme::get(cx), cx)
    }
}
