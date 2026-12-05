//! Intrinsic-width badges that inherit their parent's cross-axis alignment.
use crate::{ACCENT_BG, ACCENT_TEXT, FONT_SMALL, MUTED, Theme};
use gpui::{prelude::*, *};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    /// A subtle themed blue surface and blue text.
    Accent,
    /// The primary action fill, with a matching contrast foreground.
    Primary,
    Success,
    Warning,
    Danger,
    Info,
    Violet,
    Cyan,
}

/// A noninteractive badge. Width is measured from the actual styled text, including
/// font/DPI and padding overrides, without using align_self to suppress stretching.
pub struct Badge {
    text: SharedString,
    ui: Theme,
    id: Option<ElementId>,
    root: Option<Div>,
}
impl Badge {
    pub fn new(text: impl Into<SharedString>, ui: Theme) -> Self {
        Self {
            text: text.into(),
            ui,
            id: None,
            root: Some(
                div()
                    .flex_none()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .text_size(px(FONT_SMALL))
                    .line_height(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap(),
            ),
        }
        .variant(BadgeVariant::Neutral)
    }
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        let (background, foreground) = match variant {
            BadgeVariant::Neutral => (self.ui.rgb(0x2C2C32), self.ui.rgb(MUTED)),
            BadgeVariant::Accent => (self.ui.rgb(ACCENT_BG), self.ui.rgb(ACCENT_TEXT)),
            variant => {
                let button = match variant {
                    BadgeVariant::Primary => crate::ButtonVariant::Primary,
                    BadgeVariant::Success => crate::ButtonVariant::Success,
                    BadgeVariant::Warning => crate::ButtonVariant::Warning,
                    BadgeVariant::Danger => crate::ButtonVariant::Danger,
                    BadgeVariant::Info => crate::ButtonVariant::Info,
                    BadgeVariant::Violet => crate::ButtonVariant::Violet,
                    BadgeVariant::Cyan => crate::ButtonVariant::Cyan,
                    BadgeVariant::Neutral | BadgeVariant::Accent => unreachable!(),
                };
                self.ui.semantic(button).filled_colors(self.ui.dark)
            }
        };
        let root = self
            .root
            .take()
            .expect("Badge construction precedes layout");
        self.root = Some(root.bg(background).text_color(foreground));
        self
    }
    /// 18 px high, 12 px text and 6 px horizontal padding. Used by sidebar slots.
    pub fn compact(mut self) -> Self {
        self.make_compact();
        self
    }
    pub(crate) fn make_compact(&mut self) {
        compact_style(self.root().style());
    }
    pub fn stretched(self) -> Self {
        self.w_full()
    }
    fn root(&mut self) -> &mut Div {
        self.root
            .as_mut()
            .expect("Badge construction precedes layout")
    }
}
/// Also applies to GPUI's Stateful<Badge> wrapper after callers assign an ID.
pub(crate) fn compact_style(style: &mut StyleRefinement) {
    let mut preset = div()
        .h_auto()
        .px(px(6.))
        .py(px(1.))
        .text_size(px(FONT_SMALL))
        .line_height(px(16.));
    let preset = preset.style();
    style.size.height = preset.size.height;
    style.padding = preset.padding.clone();
    let text = style.text.get_or_insert_default();
    let preset_text = preset
        .text
        .as_ref()
        .expect("Compact preset defines text metrics");
    text.font_size = preset_text.font_size;
    text.line_height = preset_text.line_height;
}
impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        self.root().style()
    }
}
impl InteractiveElement for Badge {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.root().interactivity()
    }
}
impl IntoElement for Badge {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for Badge {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        self.root
            .as_ref()
            .and_then(Element::id)
            .or_else(|| self.id.clone())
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
    ) -> (LayoutId, AnyElement) {
        let mut root = self.root.take().expect("Badge layout runs once per render");
        // The Div moves into layout state; retain its ID through prepaint/paint.
        self.id = Element::id(&root);
        if root.style().size.width.is_none() || root.style().size.width == Some(Length::Auto) {
            let mut probe = div();
            *probe.style() = root.style().clone();
            let mut probe = probe.child(self.text.clone()).into_any_element();
            let intrinsic = probe.layout_as_root(
                size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                window,
                cx,
            );
            root = root.w(intrinsic.width.ceil());
        }
        let mut element = root.child(self.text.clone()).into_any_element();
        (element.request_layout(window, cx), element)
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

impl BadgeVariant {
    pub const ALL: [Self; 9] = [
        Self::Neutral,
        Self::Accent,
        Self::Primary,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
        Self::Violet,
        Self::Cyan,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::Accent => "Accent",
            Self::Primary => "Primary",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Danger => "Danger",
            Self::Info => "Info",
            Self::Violet => "Violet",
            Self::Cyan => "Cyan",
        }
    }
}
impl Theme {
    /// A content-fit badge. The parent determines cross-axis alignment.
    pub fn badge(&self, text: impl Into<SharedString>, accent: bool) -> Badge {
        Badge::new(text, *self).variant(if accent {
            BadgeVariant::Accent
        } else {
            BadgeVariant::Neutral
        })
    }
    pub fn compact_badge(&self, text: impl Into<SharedString>, accent: bool) -> Badge {
        self.badge(text, accent).compact()
    }
    /// Explicit opt-in to a full-width badge.
    pub fn badge_stretched(&self, text: impl Into<SharedString>, accent: bool) -> Badge {
        self.badge(text, accent).stretched()
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "badge/regression.rs"]
mod regression;

#[cfg(test)]
mod palette_regression {
    use crate::{Accent, BadgeVariant, ButtonVariant, ControlSize, Theme};
    use gpui::{Hsla, Styled, rgb};

    #[test]
    fn light_warning_uses_dark_literal_ink_for_badges_and_buttons() {
        let ui = Theme::new(false, Accent::Blue);
        let mut badge = ui.badge("Warning", false).variant(BadgeVariant::Warning);
        let mut button = ui.button_variant(
            "warning-ink",
            "Warning",
            ButtonVariant::Warning,
            ControlSize::Default,
            true,
        );
        let expected: Hsla = rgb(0x17171C).into();
        assert_eq!(
            badge.style().text.as_ref().and_then(|text| text.color),
            Some(expected)
        );
        assert_eq!(
            button.style().text.as_ref().and_then(|text| text.color),
            Some(expected)
        );
        assert_ne!(
            expected,
            ui.rgb(crate::SIDEBAR),
            "A literal foreground must not become the light canvas token"
        );
    }
}
