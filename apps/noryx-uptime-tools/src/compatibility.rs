//! Native legacy upgrades operate exclusively on owned working copies.
use crate::{native::Session, plan, save};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};
/// Only an owned copy enters the runner; the supplied source is never loaded.
pub fn prepare_copy(
    game: &Path,
    source: &Path,
    work: &Path,
    progress: crate::progress::Reporter<'_>,
) -> Result<()> {
    ensure!(
        work.is_absolute() && work.is_dir() && fs::read_dir(work)?.next().is_none(),
        "Conversion needs an empty working directory"
    );
    save::regular_path(work)?;
    let original = save::bounded_read(source, save::MAX_SAVE)?;
    ensure!(
        save::legacy_header(&original),
        "Expected a recognized older CSIM envelope"
    );
    let copy = work.join("isolated-input.save");
    let converted = work.join("converted.save");
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&copy)?;
    use std::io::Write;
    file.write_all(&original)?;
    file.sync_all()?;
    drop(file);
    let old =
        rmpv::decode::read_value_with_max_depth(&mut std::io::Cursor::new(&original[5..]), 128)?;
    if let Some((_, registry)) = old
        .as_map()
        .context("Legacy root is not a map")?
        .iter()
        .find(|(key, _)| key.as_str() == Some("mods"))
    {
        ensure!(
            save::field(registry, "active")?
                .as_array()
                .is_some_and(Vec::is_empty),
            "Convert this modded save in Uptime so its pack selection is preserved"
        );
        ensure!(
            save::field(registry, "gameplay_modded_ever")?.as_bool() == Some(false),
            "Convert this modded legacy save in Uptime"
        );
    }
    ensure!(
        !save::field(&old, "scenario_id")?
            .as_str()
            .context("Invalid legacy scenario")?
            .contains(':'),
        "Convert custom scenarios in Uptime with their selected packs"
    );
    crate::progress::phase(
        progress,
        "load",
        "Upgrading the isolated copy through Uptime",
    );
    let result = (|| -> Result<serde_json::Value> {
        let mut session = Session::start(game, work)?;
        session.boot(serde_json::json!({"site":"garage","starting_cash_dollars":100000.,"difficulty":"normal","lock_churn":false,"tuning":{}}),42)?;
        session.reload_and_save(&copy, &converted)?;
        let saved = save::read(&converted)?;
        let new = rmpv::decode::read_value_with_max_depth(
            &mut std::io::Cursor::new(&saved.raw[5..]),
            128,
        )?;
        let mut invariants = serde_json::Map::new();
        for key in ["cash", "scenario_id", "now", "current_site"] {
            let before = save::field(&old, key)?;
            let after = save::field(&new, key)?;
            ensure!(before == after, "Native upgrade changed {key}");
            invariants.insert(key.into(), serde_json::json!(format!("{after}")));
        }
        Ok(
            serde_json::json!({"conversion":"passed","source_format":save::format_label(&original),"source_save_version":save::format_version(&original),"output_format":save::format_label(&saved.raw),"output_save_version":save::format_version(&saved.raw),"source_sha256":save::hash(&original),"converted_sha256":save::hash(&saved.raw),"preserved":invariants,"input_copy_was_upgraded_in_place":fs::read(&copy)?!=original}),
        )
    })();
    ensure!(
        save::bounded_read(source, save::MAX_SAVE)? == original,
        "Original changed during the isolated test"
    );
    let report = match &result {
        Ok(report) => report.clone(),
        Err(error) => {
            serde_json::json!({"conversion":"failed","error":format!("{error:#}"),"original_unchanged":true})
        }
    };
    fs::write(
        work.join("report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    result.map(|_| ())
}

fn output_path(source: &Path) -> Result<PathBuf> {
    let parent = source.parent().context("Save has no parent")?;
    save::regular_path(parent)?;
    let stem = source
        .file_stem()
        .context("Save has no name")?
        .to_string_lossy();
    for number in 1..=10_000 {
        let output = parent.join(format!("{stem}-noryx-compatible-{number}.save"));
        if !output.exists()
            && !output.with_extension("meta.json").exists()
            && [
                ".source-backup",
                ".source-backup.meta.json",
                ".conversion.json",
            ]
            .iter()
            .all(|suffix| !sibling(&output, suffix).exists())
        {
            return Ok(output);
        }
    }
    anyhow::bail!("No free filename for a compatible copy")
}
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}
/// Called only from the user's explicit Create compatible copy action.
pub fn create_copy(
    game: &Path,
    source: &Path,
    work: &Path,
    title: &str,
    progress: crate::progress::Reporter<'_>,
) -> Result<PathBuf> {
    let title = crate::editor::title(title)?;
    let original = save::bounded_read(source, save::MAX_SAVE)?;
    let metadata = plan::metadata_bytes(source)?;
    crate::progress::phase(
        progress,
        "copy",
        "Copying the old snapshot to an isolated workspace",
    );
    prepare_copy(game, source, work, progress)?;
    let converted = save::read(&work.join("converted.save"))?;
    ensure!(
        save::bounded_read(source, save::MAX_SAVE)? == original
            && plan::metadata_bytes(source)? == metadata,
        "Source changed during conversion; select it again"
    );
    let output = output_path(source)?;
    let mut sidecar: serde_json::Value = metadata
        .as_ref()
        .map(|bytes| serde_json::from_slice(bytes))
        .transpose()?
        .unwrap_or_else(|| serde_json::json!({}));
    ensure!(sidecar.is_object(), "Unsupported source metadata");
    sidecar["slot"] = output
        .file_stem()
        .context("Missing output name")?
        .to_string_lossy()
        .to_string()
        .into();
    sidecar["note"] = format!("{title} — Compatible").into();
    sidecar["save_version"] = (converted.raw[4] as u64).into();
    sidecar["saved_at"] = chrono::Utc::now().timestamp().into();
    crate::progress::phase(
        progress,
        "verify",
        "Verified the converted format, balance, scenario, time and map",
    );
    let report = save::bounded_read(&work.join("report.json"), 65536)?;
    plan::write_new(&sibling(&output, ".source-backup"), &original)?;
    if let Some(bytes) = &metadata {
        plan::write_new(&sibling(&output, ".source-backup.meta.json"), bytes)?;
    }
    crate::progress::phase(
        progress,
        "write",
        "Writing a new compatible snapshot, metadata and receipt",
    );
    plan::write_new(&output, &converted.raw)?;
    plan::write_new(
        &output.with_extension("meta.json"),
        &serde_json::to_vec_pretty(&sidecar)?,
    )?;
    plan::write_new(&sibling(&output, ".conversion.json"), &report)?;
    ensure!(
        save::bounded_read(source, save::MAX_SAVE)? == original
            && plan::metadata_bytes(source)? == metadata,
        "Source changed while publishing the compatible copy"
    );
    Ok(output)
}

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_format_is_typed_and_never_accepted_by_header_relabeling() {
        let error = crate::save::decode(b"CSIM3\xc0".to_vec()).err().unwrap();
        assert_eq!(
            error.downcast_ref::<crate::save::LegacyFormat>().unwrap().0,
            51
        );
        assert!(error.to_string().contains("save version 51"));
        assert!(error.to_string().contains("original was not changed"));
        let error = crate::save::decode(b"WRONG\xc0".to_vec()).err().unwrap();
        assert!(error.downcast_ref::<crate::save::LegacyFormat>().is_none());
        assert!(error.to_string().contains("expected CSIM magic"));
    }
    #[test]
    fn conversion_filenames_preserve_existing_output_and_sidecars() {
        let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures")
            .join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(&directory).unwrap();
        let directory = directory.canonicalize().unwrap();
        let source = directory.join("old.save");
        std::fs::write(&source, b"source").unwrap();
        std::fs::write(directory.join("old-noryx-compatible-1.save"), b"existing").unwrap();
        std::fs::write(
            directory.join("old-noryx-compatible-2.meta.json"),
            b"existing",
        )
        .unwrap();
        let output = super::output_path(&source).unwrap();
        assert_eq!(output.file_name().unwrap(), "old-noryx-compatible-3.save");
        assert_eq!(std::fs::read(&source).unwrap(), b"source");
        std::fs::remove_dir_all(directory).unwrap();
    }
}
