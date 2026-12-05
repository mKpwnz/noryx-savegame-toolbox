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
    pub(super) fn export_licenses(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.license_exporting || self.is_busy() {
            return;
        }
        self.license_exporting = true;
        let task = cx.background_spawn(async { crate::licensing::export() });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.license_exported(result, window, cx);
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn license_exported(
        &mut self,
        result: Result<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.license_exporting = false;
        let note = match result {
            Ok(path) => {
                Notification::success(format!("Saved to {}", crate::platform::display_path(&path)))
                    .title("Licenses exported")
            }
            Err(error) => Notification::error(format!("{error:#}")).title("License export failed"),
        };
        self.notify(note, window, cx);
    }
}
