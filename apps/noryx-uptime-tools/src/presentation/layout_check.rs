//! Explicit Windows-only synthetic layout audit. Never discovers or loads user worlds.
use super::*;
use noryx_ui::text::TextAudit;
pub(super) fn manager(window: &mut Window, cx: &mut Context<Manager>) -> Manager {
    let mut manager = Manager::with_preferences(
        window,
        cx,
        WindowAppearance::Dark,
        theme::Preferences {
            appearance: theme::Mode::Dark,
            ..Default::default()
        },
    );
    for (index, (name, scenario)) in [
        ("Test Sandbox 14x400G", "Sandbox"),
        (
            "NORYX Game Hosting - Final Test",
            "NORYX Game Hosting - From Co-op to Campus (Beta)",
        ),
        ("The ARM Race", "The ARM Race"),
        (
            "NORYX Microslop - Campus Sandbox",
            "NORYX Microslop - Campus Sandbox",
        ),
        (
            "NORYX | All 71 Servers - NIC Slot Inspection",
            "NORYX | All 71 Servers - NIC Slot Inspection",
        ),
        ("The ARM Race - Garage", "The ARM Race - Garage"),
        ("Sandbox - Data Center", "Sandbox - Data Center"),
        ("Sandbox - Campus", "Sandbox - Campus"),
    ]
    .into_iter()
    .enumerate()
    {
        for snapshot in 0..3 {
            manager.discovery.saves.push(SaveEntry {
                path: format!("synthetic-{index}-{snapshot}.save").into(),
                label: "Synthetic snapshot".into(),
                modified_secs: 0,
                name: if snapshot == 0 {
                    format!("{name} - NORYX Modded")
                } else {
                    "Day 15".into()
                },
                thread_id: format!("synthetic-run-{index}"),
                thread_name: name.into(),
                scenario: scenario.into(),
                site: "Campus".into(),
                cash: Some(127823.),
                day: Some(15),
                modded: Some(true),
                customer_count: None,
            });
        }
    }
    manager
}
pub(super) fn schedule(handle: ManagerWindow, folder: PathBuf, cx: &mut App) {
    TextAudit::enable(cx);
    cx.spawn(async move |cx| {
        let result: Result<()> = async {
            handle.update(cx, |_, window, _| {
                crate::native_capture::show_without_activation(window)?;
                window.refresh();
                Ok::<_, anyhow::Error>(())
            })??;
            handle.update(cx, |this, window, cx| {
                this.navigate(Page::Settings, window, cx);
                anyhow::ensure!(this.page == Page::Settings, "Settings route failed");
                this.navigate(Page::ModManager, window, cx);
                anyhow::ensure!(this.page == Page::ModManager, "Mod manager route failed");
                anyhow::ensure!(this.operation.is_none(), "Tool navigation unexpectedly started discovery");
                this.previous_page = None;
                Ok::<_, anyhow::Error>(())
            })??;
            for (stage, snapshots) in [
                ("update-available", false),
                ("savegames", false),
                ("status-long", false),
                ("sandbox", false),
                ("snapshots", true),
                ("settings", false),
            ] {
                handle.update(cx, |this, _window, cx| {
                    TextAudit::clear(cx);
                    this.page = match stage {
                        "sandbox" => Page::Sandbox,
                        "settings" => Page::Settings,
                        _ => Page::ModManager,
                    };
                    this.updater.available = if stage == "update-available" {
                        Some(demo_update()?)
                    } else {
                        None
                    };
                    this.discovery.game =
                        matches!(stage, "update-available" | "status-long").then(|| PathBuf::from("synthetic-game"));
                    this.error = stage == "status-long";
                    this.status = if this.error {
                        "A selected hardware package needs attention. Check its installed version and dependencies before creating a new save variant. Your original savegame remains unchanged.".into()
                    } else { "Ready".into() };
                    this.select.dismiss = true;
                    this.selected_run = snapshots.then(|| "synthetic-run-1".into());
                    this.library_page = if snapshots {
                        layout::LibraryPage::Snapshots
                    } else {
                        layout::LibraryPage::Savegames
                    };
                    cx.notify();
                    Ok::<_, anyhow::Error>(())
                })??;
                Timer::after(std::time::Duration::from_millis(600)).await;
                if stage == "settings" {
                    handle.update(cx, |this, window, cx| {
                        this.select.appearance.update(cx,|state,cx|state.open_menu(window,cx));
                        cx.notify();
                    })?;
                }
                Timer::after(std::time::Duration::from_millis(600)).await;
                let (records, hwnd) = handle.update(cx, |_, window, cx| {
                    Ok::<_, anyhow::Error>((
                        TextAudit::take(cx),
                        crate::native_capture::own_window(window)?,
                    ))
                })??;
                let stage_folder = folder.join(stage);
                std::fs::create_dir(&stage_folder)?;
                std::fs::write(
                    stage_folder.join("text-layout.json"),
                    serde_json::to_vec_pretty(&records)?,
                )?;
                cx.background_spawn(
                    async move { crate::native_capture::capture(hwnd, &stage_folder) },
                )
                .await?;
                anyhow::ensure!(
                    !records.is_empty(),
                    "Native window did not render any labels"
                );
                let scenario: Vec<_> = records
                    .iter()
                    .filter(|record| {
                        if matches!(stage, "savegames" | "update-available" | "status-long") {
                            record.text == "NORYX Game Hosting - Final Test"
                        } else {
                            record.text.contains("From Co-op")
                        }
                    })
                    .collect();
                anyhow::ensure!(
                    matches!(
                        stage,
                        "settings" | "sandbox"
                    ) || (!scenario.is_empty()
                        && scenario.iter().all(|record| record.width >= 180.
                            && record.height < 160.
                            && record.wrapped.lines().count() <= 4)),
                    "Native scenario text still collapsed"
                );
            }
            Ok(())
        }
        .await;
        let report = match result {
            Ok(()) => "ok".to_owned(),
            Err(error) => format!("{error:#}"),
        };
        let _ = std::fs::write(folder.join("result.txt"), report);
        let _ = cx.update(|cx| cx.quit());
    })
    .detach();
}

fn demo_update() -> Result<crate::update::Release> {
    crate::update::parse_release(&serde_json::json!({
        "tag_name": "v0.1.4", "draft": false, "prerelease": false,
        "body": "# Update preview\n\n- Synthetic layout fixture; never downloaded.",
        "assets": [{ "name": "noryx-uptime-tools.exe", "state": "uploaded",
            "browser_download_url": "https://github.com/mKpwnz/noryx-uptime-tools/releases/download/v0.1.4/noryx-uptime-tools.exe",
            "digest": format!("sha256:{}", "0".repeat(64)), "size": 1024 }]
    }), env!("CARGO_PKG_VERSION"))?.ok_or_else(|| anyhow::anyhow!("Demo update not available"))
}
