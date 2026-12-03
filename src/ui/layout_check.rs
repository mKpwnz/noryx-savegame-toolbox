//! Explicit Windows-only synthetic layout audit. Never discovers or loads user worlds.
use super::*;
use noryx_ui::text::TextAudit;
pub(super) fn manager(cx: &mut Context<Manager>) -> Manager {
    let mut manager = Manager::with_preferences(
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
            });
        }
    }
    manager
}
pub(super) fn schedule(handle: WindowHandle<Manager>, folder: PathBuf, cx: &mut App) {
    TextAudit::enable(cx);
    cx.spawn(async move |cx| {
        let result: Result<()> = async {
            handle.update(cx, |_, window, _| {
                crate::native_capture::show_without_activation(window)?;
                window.refresh();
                Ok::<_, anyhow::Error>(())
            })??;
            for (stage, snapshots) in [
                ("savegames", false),
                ("snapshots", true),
                ("settings", false),
            ] {
                handle.update(cx, |this, _, cx| {
                    TextAudit::clear(cx);
                    this.page = if stage == "settings" {
                        Page::Settings
                    } else {
                        Page::ModManager
                    };
                    this.select.open = None;
                    this.selected_run = snapshots.then(|| "synthetic-run-1".into());
                    this.library_page = if snapshots {
                        layout::LibraryPage::Snapshots
                    } else {
                        layout::LibraryPage::Savegames
                    };
                    cx.notify();
                })?;
                Timer::after(std::time::Duration::from_millis(600)).await;
                if stage == "settings" {
                    handle.update(cx, |this, _, cx| {
                        this.select.open = Some(select::Target::Appearance);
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
                        if stage == "savegames" {
                            record.text == "NORYX Game Hosting - Final Test"
                        } else {
                            record.text.contains("From Co-op")
                        }
                    })
                    .collect();
                anyhow::ensure!(
                    stage == "settings"
                        || (!scenario.is_empty()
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
