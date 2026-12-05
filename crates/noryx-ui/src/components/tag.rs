//! Shared tag renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::*;

impl Theme {
    /// A selectable category chip. Use badges for non-interactive status/counts.
    pub fn tag(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
        size: ControlSize,
    ) -> Control {
        self.button_variant(
            id,
            label,
            if selected {
                crate::ButtonVariant::Primary
            } else {
                crate::ButtonVariant::Secondary
            },
            size,
            true,
        )
    }
}
