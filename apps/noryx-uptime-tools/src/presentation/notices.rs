use super::*;
use noryx_ui::catalog::notifications::{Notification, NotificationList};
impl Manager {
    pub(super) fn notify(
        &mut self,
        note: Notification,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let list = self
            .notifications
            .get_or_insert_with(|| cx.new(|cx| NotificationList::new(window, cx)));
        list.update(cx, |list, cx| list.push(note, window, cx));
        cx.notify();
    }
    pub(super) fn license_download_notice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.notify(
            Notification::info(
                "The complete license texts are available with this version on GitHub.",
            )
            .title("Open-source licenses"),
            window,
            cx,
        );
    }
}
