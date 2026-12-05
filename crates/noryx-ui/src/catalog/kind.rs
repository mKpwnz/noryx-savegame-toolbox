//! Stable catalog navigation metadata, independent of any application state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Checkboxes,
    Radio,
    Slider,
    RangeSlider,
    NumberInput,
    TextArea,
    Password,
    Combobox,
    Calendar,
    DatePicker,
    DateRange,
    ColorPicker,
    Tabs,
    Accordion,
    Collapsible,
    Breadcrumbs,
    Avatars,
    Alerts,
    ProgressBar,
    Skeletons,
    Tooltips,
    Popover,
    Dialog,
    Sheet,
    Notifications,
    ContextMenu,
    DropdownMenu,
    Table,
    Tree,
    Descriptions,
    Keyboard,
    Tags,
    Dividers,
}
impl Kind {
    pub const ALL: [Self; 33] = [
        Self::Checkboxes,
        Self::Radio,
        Self::Slider,
        Self::RangeSlider,
        Self::NumberInput,
        Self::TextArea,
        Self::Password,
        Self::Combobox,
        Self::Calendar,
        Self::DatePicker,
        Self::DateRange,
        Self::ColorPicker,
        Self::Tabs,
        Self::Accordion,
        Self::Collapsible,
        Self::Breadcrumbs,
        Self::Avatars,
        Self::Alerts,
        Self::ProgressBar,
        Self::Skeletons,
        Self::Tooltips,
        Self::Popover,
        Self::Dialog,
        Self::Sheet,
        Self::Notifications,
        Self::ContextMenu,
        Self::DropdownMenu,
        Self::Table,
        Self::Tree,
        Self::Descriptions,
        Self::Keyboard,
        Self::Tags,
        Self::Dividers,
    ];
    pub fn data(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Checkboxes => (
                "Checkboxes",
                "Independent choices, checked and disabled states.",
                "check.svg",
            ),
            Self::Radio => (
                "Radio groups",
                "Exclusive choices with horizontal, vertical and disabled layouts.",
                "check.svg",
            ),
            Self::Slider => (
                "Sliders",
                "Drag a value on a bounded scale. Live values are preserved while navigating.",
                "settings.svg",
            ),
            Self::RangeSlider => (
                "Range sliders",
                "Choose both ends of a range with two independently draggable thumbs.",
                "settings.svg",
            ),
            Self::NumberInput => (
                "Number inputs",
                "Editable numeric values with step buttons and bounded validation.",
                "settings.svg",
            ),
            Self::TextArea => (
                "Text areas",
                "Multiline editing, wrapping, selection and a disabled preview.",
                "settings.svg",
            ),
            Self::Password => (
                "Password inputs",
                "Masked text with an explicit reveal action. Demo values only.",
                "shield.svg",
            ),
            Self::Combobox => (
                "Comboboxes",
                "Searchable options, clear selection, empty search and disabled states.",
                "chevron-down.svg",
            ),
            Self::Calendar => (
                "Calendars",
                "Native GPUI month navigation and keyboard date selection.",
                "map-campus.svg",
            ),
            Self::DatePicker => (
                "Date pickers",
                "A calendar flyout with an optional clear action.",
                "map-campus.svg",
            ),
            Self::DateRange => (
                "Date ranges",
                "Select a start and end date across two visible months.",
                "map-campus.svg",
            ),
            Self::ColorPicker => (
                "Color pickers",
                "Interactive color selection with a live value and featured swatches.",
                "settings.svg",
            ),
            Self::Tabs => (
                "Tabs",
                "Underline, segmented and disabled tabs with live content switching.",
                "mods.svg",
            ),
            Self::Accordion => (
                "Accordions",
                "Expandable sections, multiple-open behavior and a disabled item.",
                "chevron-down.svg",
            ),
            Self::Collapsible => (
                "Collapsibles",
                "A controlled disclosure that keeps its expanded state.",
                "chevron-down.svg",
            ),
            Self::Breadcrumbs => (
                "Breadcrumbs",
                "Clickable hierarchy and a disabled destination.",
                "chevron-right.svg",
            ),
            Self::Avatars => (
                "Avatars",
                "Initials and icon fallbacks in multiple sizes, without remote image requests.",
                "info.svg",
            ),
            Self::Alerts => (
                "Alerts",
                "Information, success, warning, error and dismissible inline feedback.",
                "info.svg",
            ),
            Self::ProgressBar => (
                "Progress bars",
                "Determinate empty, partial and complete states with live progress.",
                "refresh.svg",
            ),
            Self::Skeletons => (
                "Skeletons",
                "Animated placeholders while content is unavailable.",
                "refresh.svg",
            ),
            Self::Tooltips => (
                "Tooltips",
                "Hover or focus a trigger to reveal contextual help.",
                "info.svg",
            ),
            Self::Popover => (
                "Popovers",
                "Anchored content with outside-click dismissal and focus handling.",
                "info.svg",
            ),
            Self::Dialog => (
                "Dialogs",
                "Modal content with keyboard dismissal and an explicit confirmation.",
                "mods.svg",
            ),
            Self::Sheet => (
                "Sheets",
                "A side panel for supporting information; original window chrome is preserved.",
                "mods.svg",
            ),
            Self::Notifications => (
                "Notifications",
                "Transient info, success, warning and error messages.",
                "info.svg",
            ),
            Self::ContextMenu => (
                "Context menus",
                "Right-click actions with disabled and checked menu entries.",
                "mods.svg",
            ),
            Self::DropdownMenu => (
                "Dropdown menus",
                "A button-triggered menu with separators and real action feedback.",
                "chevron-down.svg",
            ),
            Self::Table => (
                "Data tables",
                "Virtualized synthetic rows, sorting, selection and empty-state rendering.",
                "mods.svg",
            ),
            Self::Tree => (
                "Trees",
                "Expandable hierarchical data, selection and keyboard traversal.",
                "mods.svg",
            ),
            Self::Descriptions => (
                "Description lists",
                "Structured key/value information with horizontal and vertical variants.",
                "info.svg",
            ),
            Self::Keyboard => (
                "Keyboard hints",
                "Platform-aware shortcut notation in compact keycap surfaces.",
                "settings.svg",
            ),
            Self::Tags => (
                "Tags",
                "Semantic labels, outline variants and consistent NORYX corner radii.",
                "info.svg",
            ),
            Self::Dividers => (
                "Dividers",
                "Horizontal, vertical, labeled and dashed separators.",
                "mods.svg",
            ),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_routes_have_unique_labels_and_real_assets() {
        use gpui::AssetSource;
        let mut labels = std::collections::HashSet::new();
        for kind in Kind::ALL {
            let (label, description, icon) = kind.data();
            assert!(labels.insert(label), "Duplicate route: {label}");
            assert!(description.len() > 25);
            assert!(crate::Assets.load(icon).expect("Asset lookup").is_some());
        }
    }
}
