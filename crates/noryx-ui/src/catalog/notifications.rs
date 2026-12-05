//! Shared notifications without requiring a replacement application root.
pub use super::controls::notification::{Notification, NotificationList};
use gpui::{prelude::*, *};
/// Anchor the actual shared renderer above the island status bar.
pub fn layer(list: &Entity<NotificationList>) -> Div {
    div()
        .absolute()
        .bottom(px(40.))
        .right(px(8.))
        .child(list.clone())
}
