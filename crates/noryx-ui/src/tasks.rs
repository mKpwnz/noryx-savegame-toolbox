//! Read-only task progress. Consumers supply labels/state; UI owns geometry/icons/colors.
use crate::{
    icons::{Icon, IconName},
    *,
};
use gpui::{prelude::*, *};
#[derive(Clone, Copy)]
pub enum TaskStatus {
    Pending,
    Active,
    Complete,
}
pub struct TaskItem {
    pub label: SharedString,
    pub status: TaskStatus,
}
#[derive(IntoElement)]
pub struct TaskList {
    id: ElementId,
    items: Vec<TaskItem>,
    activity: Option<SharedString>,
}
impl TaskList {
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = TaskItem>) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().take(64).collect(),
            activity: None,
        }
    }
    pub fn activity(mut self, text: impl Into<SharedString>) -> Self {
        self.activity = Some(text.into());
        self
    }
}
impl RenderOnce for TaskList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = Theme::get(cx);
        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(self.items.into_iter().map(|item| {
                let (icon, color, background) = match item.status {
                    TaskStatus::Pending => (IconName::Circle, MUTED, SURFACE),
                    TaskStatus::Active => (IconName::ArrowRight01, ACCENT_TEXT, ACCENT_BG),
                    TaskStatus::Complete => (IconName::CheckmarkCircle02, 0x8DE4B3, SURFACE),
                };
                div()
                    .w_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(px(CONTROL_RADIUS))
                    .bg(ui.rgb(background))
                    .child(Icon::new(icon).size(16.).color(ui.rgb(color)))
                    .child(ui.label(item.label, TEXT, FONT_META).flex_1().min_w_0())
            }))
            .when_some(self.activity, |root, activity| {
                root.child(
                    ui.island()
                        .p_2()
                        .mt_2()
                        .child(ui.meta("CURRENT ACTIVITY"))
                        .child(ui.label(activity, TEXT, FONT_META).mt_1()),
                )
            })
    }
}
