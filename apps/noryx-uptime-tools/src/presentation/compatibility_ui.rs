use super::*;
impl Manager {
    pub(super) fn create_compatible_copy(&mut self, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        let (Some(source), Some(game), Some(cache)) = (
            self.legacy_source.clone(),
            self.discovery.game.clone(),
            crate::platform::cache_home(),
        ) else {
            return;
        };
        let title = self
            .discovery
            .saves
            .iter()
            .find(|entry| entry.path == source)
            .map(save_name)
            .unwrap_or_else(|| "Snapshot".into());
        let sender = self.begin_activity(loading::Operation::Upgrade, cx);
        let serial = self.activity_id;
        let minimum = cx.background_executor().timer(loading::MINIMUM_DISPLAY);
        self.error = false;
        let task = cx.background_spawn(async move {
            let root = cache.join("NORYX/UptimeTools/compatibility");
            std::fs::create_dir_all(&root)?;
            save::regular_path(&root)?;
            let work = root.join(uuid::Uuid::new_v4().to_string());
            std::fs::create_dir(&work)?;
            crate::compatibility::create_copy(&game, &source, &work, &title, &|message| {
                let _ = sender.try_send(message.to_owned());
            })
        });
        cx.spawn(async move |this, cx| {
            let result = loading::present_activity(task, minimum).await;
            let _ = this.update(cx, |this, cx| {
                if this.activity_id != serial
                    || !matches!(this.operation, Some(loading::Operation::Upgrade))
                {
                    return;
                }
                this.operation = None;
                match result {
                    Ok(path) => {
                        this.discovery.saves.insert(0, discovery::external_save(path.clone()));
                        this.after_load_notice = Some(
                            "Compatible copy created. The original snapshot and its metadata were preserved.".into(),
                        );
                        this.select(path, cx);
                    }
                    Err(error) => this.fail(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
