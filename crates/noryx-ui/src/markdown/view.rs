use super::*;
use crate::{Theme, *};
use gpui::{prelude::*, *};
impl Document {
    pub fn render(&self, theme: Theme) -> Div {
        let mut content = div().w_full().min_w_0().flex().flex_col().gap_3();
        for (index, block) in self.blocks.iter().enumerate().take(MAX_BLOCKS) {
            content = content.child(block.render(theme, index));
        }
        if self.shortened {
            content = content.child(theme.meta("Release notes shortened."));
        }
        content
    }
}
impl Block {
    fn render(&self, theme: Theme, index: usize) -> Div {
        if matches!(self.kind, Kind::Rule) {
            return div().w_full().h(px(1.)).bg(theme.rgb(BORDER)).my_2();
        }
        let font_size = match self.kind {
            Kind::Heading(1) => 25.,
            Kind::Heading(2) => 21.,
            Kind::Heading(3) => 18.,
            Kind::Heading(_) => 16.,
            _ => FONT_BODY,
        };
        let mut row = div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .gap_2()
            .pl(px(self.indent as f32 * 16.))
            .text_size(px(font_size))
            .text_color(theme.rgb(TEXT))
            .debug_selector(move || format!("markdown-block-{index}"));
        if self.quote {
            row = row.border_l_2().border_color(theme.rgb(BORDER)).pl_3();
        }
        if matches!(self.kind, Kind::Code) {
            row = row.p_3().rounded(px(CONTROL_RADIUS)).bg(theme.rgb(SURFACE));
        }
        if matches!(self.kind, Kind::Heading(_)) {
            row = row.font_weight(FontWeight::SEMIBOLD).mt_2();
        }
        if let Kind::Item(ref marker) = self.kind {
            row = row.child(div().w(px(24.)).flex_shrink_0().child(theme.label(
                marker.clone(),
                MUTED,
                FONT_BODY,
            )));
        }
        row.child(div().min_w_0().flex_1().child(self.inline(theme, index)))
    }
    fn inline(&self, theme: Theme, index: usize) -> InteractiveText {
        let mut highlights = Vec::new();
        let mut links = Vec::new();
        let mut ranges = Vec::new();
        for span in self.spans.iter().take(MAX_EVENTS) {
            let mark = &span.mark;
            highlights.push((
                span.range.clone(),
                HighlightStyle {
                    font_weight: (mark.bold > 0).then_some(FontWeight::BOLD),
                    font_style: (mark.italic > 0).then_some(FontStyle::Italic),
                    strikethrough: (mark.strike > 0).then_some(StrikethroughStyle {
                        thickness: px(1.),
                        color: None,
                    }),
                    color: (mark.link.is_some()).then_some(theme.rgb(ACCENT_TEXT)),
                    background_color: mark.code.then_some(theme.rgb(SURFACE)),
                    underline: mark.link.as_ref().map(|_| UnderlineStyle {
                        thickness: px(1.),
                        color: None,
                        wavy: false,
                    }),
                    ..Default::default()
                },
            ));
            if let Some(link) = mark.link.as_ref() {
                links.push(link.clone());
                ranges.push(span.range.clone());
            }
        }
        InteractiveText::new(
            ("markdown-text", index),
            StyledText::new(self.text.clone()).with_highlights(highlights),
        )
        .on_click(ranges, move |index, _, cx| {
            if let Some(link) = links.get(index) {
                cx.open_url(link);
            }
        })
    }
}
