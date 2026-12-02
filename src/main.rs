#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod discovery;
mod library;
#[cfg(windows)]
mod native_window;
mod packs;
mod plan;
mod save;
#[cfg(windows)]
mod ui;

use anyhow::{Context, Result, bail};
use std::path::Path;

fn cli(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        #[cfg(windows)]
        Some("--verify-assets") if args.len() == 1 => {
            println!(
                "{}",
                serde_json::to_string_pretty(&native_window::asset_report()?)?
            );
        }
        Some("--discover") if args.len() == 1 => {
            println!("{}", serde_json::to_string_pretty(&discovery::detect())?);
        }
        Some("--inspect") if args.len() == 2 => {
            let save = save::read(Path::new(&args[1]))?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"summary": save.summary, "mods": save.active, "sha256": save::hash(&save.raw)})
                )?
            );
        }
        Some("--dry-run" | "--stage" | "--stage-auto") if args.len() >= 5 => {
            let stage = args[0] == "--stage";
            let automatic = args[0] == "--stage-auto";
            let first_id = if stage { 5 } else { 4 };
            anyhow::ensure!(args.len() > first_id, "Select at least one package ID");
            let roots: Vec<_> = args[2]
                .split(';')
                .filter(|v| !v.trim().is_empty())
                .map(std::path::PathBuf::from)
                .collect();
            let installed = packs::scan_roots(&roots)?;
            let mut additions = Vec::new();
            let mut removals = Vec::new();
            for value in &args[first_id..] {
                if let Some(id) = value.strip_prefix("--remove=") {
                    removals.push(id.to_owned());
                } else {
                    additions.push(value.clone());
                }
            }
            let plan = if removals.is_empty() {
                plan::prepare(
                    Path::new(&args[1]),
                    Path::new(&args[3]),
                    &installed,
                    &additions,
                )?
            } else {
                plan::prepare_changes(
                    Path::new(&args[1]),
                    Path::new(&args[3]),
                    &installed,
                    &additions,
                    &removals,
                )?
            };
            let report = if stage {
                plan::commit(&plan, Path::new(&args[4]))?
            } else if automatic {
                let entry = discovery::external_save(plan.source.clone());
                let output = plan::automatic_output(&plan.source, &entry.name)?;
                plan::commit_with_title(&plan, &output.path, Some(&output.title))?
            } else {
                plan.report
            };
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Some("--help") => println!(
            "NORYX Savegame Toolbox\n\nNo arguments: GPUI desktop app.\n--discover\n--inspect SAVE\n--dry-run SAVE MODS_FOLDERS SDK_EXE PACK_ID...\n--stage-auto SAVE MODS_FOLDERS SDK_EXE PACK_ID...\n--stage SAVE MODS_FOLDERS SDK_EXE OUTPUT.save PACK_ID...\n\nUse --remove=PACK_ID instead of a package ID for unused hardware removal.\nOriginals are never overwritten."
        ),
        _ => bail!("Invalid arguments. Use --help."),
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).take(271).collect();
    anyhow::ensure!(args.len() <= 270, "Too many arguments");
    if args.is_empty() {
        #[cfg(windows)]
        return ui::run();
        #[cfg(not(windows))]
        bail!("The GUI requires Windows. Use --help for CLI commands.");
    }
    cli(&args).context("No original save was modified")
}
