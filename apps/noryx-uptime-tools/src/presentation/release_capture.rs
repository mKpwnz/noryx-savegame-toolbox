//! Explicit developer capture: synthetic data, no discovery, SDK, update checks or input takeover.
use super::*;
use std::path::Path;

const PACKS: &[(&str, &str, u64)] = &[
    ("com.noryx.ai", "0.1.8", 3846407594),
    ("com.noryx.gaming", "0.1.3", 3848077107),
    ("com.noryx.hardware.network", "0.1.8", 3845897167),
    ("com.noryx.hardware.servers", "0.1.6", 3845896762),
];

pub(super) struct Fixture {
    assets: PathBuf,
    options: crate::sandbox::Options,
    save: save::Save,
}

impl Fixture {
    pub(super) fn load(assets: &Path) -> Result<Self> {
        save::regular_path(assets)?;
        let options: crate::sandbox::Options =
            serde_json::from_slice(&save::bounded_read(&assets.join("options.json"), 65536)?)?;
        anyhow::ensure!(
            options.sites.len() == 4 && options.edds.len() == 5,
            "Expected current demo profiles"
        );
        for (_, _, workshop) in PACKS {
            let bytes =
                save::bounded_read(&assets.join(format!("{workshop}.image")), 2 * 1024 * 1024)?;
            anyhow::ensure!(
                bytes.starts_with(&[0xff, 0xd8]) || bytes.starts_with(b"\x89PNG"),
                "Unsupported demo preview"
            );
        }
        Ok(Self {
            assets: assets.into(),
            options,
            save: demo_save()?,
        })
    }
}

fn demo_save() -> Result<save::Save> {
    use rmpv::Value;
    let active = save::ActivePack {
        id: PACKS[2].0.into(),
        version: PACKS[2].1.into(),
        affects_gameplay: true,
        hash: format!("sha256:{}", "0".repeat(64)),
        workshop_id: PACKS[2].2,
        client_required: true,
        kinds: vec!["content".into()],
    };
    let mut fields = vec![
        (
            "mods".into(),
            Value::Map(vec![
                ("active".into(), rmpv::ext::to_value(vec![active])?),
                ("gameplay_modded_ever".into(), true.into()),
            ]),
        ),
        ("scenario_id".into(), "sandbox".into()),
        ("cash".into(), 125_000_000_000_000u64.into()),
        ("customers".into(), Value::Array(Vec::new())),
        ("config".into(), Value::Map(Vec::new())),
        ("base_config".into(), Value::Map(Vec::new())),
        ("pool".into(), Value::Map(Vec::new())),
    ];
    for index in 0..100 {
        fields.push((format!("demo_field_{index}").into(), Value::Nil));
    }
    let mut bytes = b"CSIMC".to_vec();
    rmpv::encode::write_value(&mut bytes, &Value::Map(fields))?;
    save::decode(bytes)
}

pub(super) fn manager(fixture: Fixture, folder: &Path, cx: &mut Context<Manager>) -> Manager {
    let mut manager = Manager::with_preferences(
        cx,
        WindowAppearance::Dark,
        theme::Preferences {
            appearance: theme::Mode::Dark,
            ..Default::default()
        },
    );
    // Files are created by the scheduled task, inside its already validated empty output directory.
    let source = folder.join("demo.save");
    for (index, name) in [
        "Campus Sandbox",
        "Garage Workshop",
        "Data Center Expansion",
        "Basement Lab",
    ]
    .into_iter()
    .enumerate()
    {
        for snapshot in 0..3 {
            manager.discovery.saves.push(SaveEntry {
                path: if index == 0 && snapshot == 0 {
                    source.clone()
                } else {
                    folder.join(format!("demo-{index}-{snapshot}.save"))
                },
                label: "Isolated demo snapshot".into(),
                modified_secs: 30 - snapshot,
                name: if snapshot == 0 {
                    "Before the expansion".into()
                } else {
                    format!("Day {}", 12 - snapshot)
                },
                thread_id: format!("demo-{index}"),
                thread_name: name.into(),
                scenario: "Sandbox".into(),
                site: ["Campus", "Garage", "Data Center", "Basement"][index].into(),
                cash: Some(1_250_000.),
                day: Some(12 - snapshot),
                modded: Some(true),
            });
        }
    }
    for (id, version, workshop) in PACKS {
        manager.installed.push(Pack {
            path: fixture.assets.join(id),
            aliases: Vec::new(),
            manifest: packs::Manifest {
                id: (*id).into(),
                version: (*version).into(),
                content: vec!["hardware".into()],
                kind: vec!["content".into()],
                affects_gameplay: true,
                dependencies: BTreeMap::new(),
            },
            blocked: None,
        });
        manager.avatars.insert(
            (*id).into(),
            fixture.assets.join(format!("{workshop}.image")),
        );
    }
    manager.selected_run = Some("demo-0".into());
    manager.selected_save = Some(source);
    manager.library_page = layout::LibraryPage::Snapshots;
    manager.loaded = Some(fixture.save);
    manager
        .additions
        .extend([PACKS[0].0.into(), PACKS[1].0.into()]);
    manager
        .removal_blocks
        .insert(PACKS[2].0.into(), "Hardware still in use".into());
    manager.creator.release_demo(fixture.options);
    manager.status = format!(
        "Read 4 maps and 5 EDD profiles from Uptime {}",
        manager.creator.release_demo_version()
    );
    manager
}

pub(super) fn schedule(handle: WindowHandle<Manager>, folder: PathBuf, cx: &mut App) {
    cx.spawn(async move |cx| {
        let result: Result<Vec<PathBuf>> = async {
            handle.update(cx, |this, window, _| {
                crate::native_capture::show_without_activation(window)?;
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(folder.join("demo.save"))?;
                file.write_all(&this.loaded.as_ref().expect("Validated demo").raw)?;
                window.refresh();
                Ok::<_, anyhow::Error>(())
            })??;
            let mut captures = Vec::new();
            for stage in ["01-mod-manager", "04-sandbox-creator", "03-settings", "02-snapshot-progress"] {
                handle.update(cx, |this, _, cx| {
                    this.page = match stage { "04-sandbox-creator" => Page::Sandbox, "03-settings" => Page::Settings, _ => Page::ModManager };
                    this.previous_page = None;
                    this.page_started = None;
                    this.select.open = None;
                    if stage == "02-snapshot-progress" { this.select(folder.join("demo.save"), cx); }
                    cx.notify();
                })?;
                Timer::after(std::time::Duration::from_millis(if stage == "02-snapshot-progress" { 180 } else { 700 })).await;
                let hwnd = handle.update(cx, |this, window, _| {
                    anyhow::ensure!(stage != "02-snapshot-progress" || matches!(this.operation, Some(loading::Operation::Read)), "Real read dialog completed before capture");
                    crate::native_capture::own_window(window)
                })??;
                let destination = folder.join(stage);
                captures.push(cx.background_spawn(async move { crate::native_capture::capture(hwnd, &destination) }).await?);
            }
            Ok(captures)
        }.await;
        let report = match result { Ok(paths) => serde_json::json!({"ok":true,"version":env!("CARGO_PKG_VERSION"),"isolated_demo":true,"input_takeover":false,"captures":paths}), Err(error) => serde_json::json!({"ok":false,"error":format!("{error:#}")}) };
        let _ = std::fs::write(folder.join("capture-report.json"), serde_json::to_vec_pretty(&report).unwrap_or_default());
        let _ = cx.update(|cx| cx.quit());
    }).detach();
}
