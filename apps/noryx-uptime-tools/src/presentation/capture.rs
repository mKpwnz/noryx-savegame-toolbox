use super::*;

impl Manager {
    pub(super) fn capture_screenshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(windows)]
        {
            let Some(folder) = std::env::var_os("NORYX_CAPTURE_DIR") else {
                return;
            };
            let handle = match crate::native_capture::own_window(window) {
                Ok(handle) => handle,
                Err(error) => {
                    self.fail(error);
                    return;
                }
            };
            let task = cx.background_spawn(async move {
                crate::native_capture::capture(handle, &PathBuf::from(folder))
            });
            cx.spawn(async move |this, cx| {
                if let Err(error) = task.await {
                    drop(this.update(cx, |this, cx| {
                        this.fail(error);
                        cx.notify();
                    }));
                }
            })
            .detach();
        }
        #[cfg(not(windows))]
        let _ = (window, cx);
    }
}
