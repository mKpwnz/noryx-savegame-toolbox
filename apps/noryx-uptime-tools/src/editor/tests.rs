use super::*;
use crate::{plan, save};
use rmpv::Value;
use std::{fs, path::PathBuf};
pub(crate) fn fixture(magic: &[u8]) -> Vec<u8> {
    let mut fields = vec![
        ("cash".into(), 12_345_600_000i64.into()),
        ("scenario_id".into(), "career:synthetic".into()),
        (
            "config".into(),
            Value::Map(vec![("quests".into(), true.into())]),
        ),
        ("base_config".into(), Value::Map(Vec::new())),
        ("customers".into(), Value::Array(Vec::new())),
        ("pool".into(), Value::Map(Vec::new())),
        (
            "mods".into(),
            Value::Map(vec![
                ("active".into(), Value::Array(Vec::new())),
                ("gameplay_modded_ever".into(), false.into()),
                ("unknown".into(), Value::Binary(vec![0, 255, 1])),
            ]),
        ),
    ];
    for i in 0..100 {
        fields.push((
            format!("opaque-{i}").into(),
            Value::Binary(vec![0, 255, 128]),
        ));
    }
    let mut bytes = magic.to_vec();
    rmpv::encode::write_value(&mut bytes, &Value::Map(fields)).unwrap();
    bytes
}
fn directory() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-fixtures")
        .join(format!("editor-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&root).unwrap();
    root.canonicalize().unwrap()
}
#[test]
fn exact_money_parser_rejects_ambiguous_values_and_preserves_cents() {
    for text in [
        "NaN",
        "inf",
        "1e5",
        "1,000",
        "1.000000001",
        "",
        "--1",
        ".5",
        "1000000000.01",
        "-1000000000.01",
        "999999999999999999999999",
    ] {
        assert!(parse_amount(text).is_err(), "{text}");
    }
    for (text, units) in [
        ("125000.25", 12_500_025_000_000),
        ("0.01", 1_000_000),
        ("123.45678901", 12_345_678_901),
        ("-4.50", -450_000_000),
        ("1000000000", 100_000_000_000_000_000),
    ] {
        assert_eq!(parse_amount(text).unwrap(), units);
        assert_eq!(parse_amount(&display_amount(units)).unwrap(), units);
    }
}
#[test]
fn cash_edit_preserves_both_formats_and_all_unrelated_data() {
    for magic in [b"CSIMC", b"CSIMD"] {
        let source = save::decode(fixture(magic)).unwrap();
        let changed = save::decode(save::edit_cash(&source, -450_000_000).unwrap()).unwrap();
        assert_eq!(&changed.raw[..5], magic);
        assert_eq!(save::cash(&changed).unwrap(), -450_000_000);
        assert_eq!(
            source.summary["scenario_id"],
            changed.summary["scenario_id"]
        );
        assert_eq!(
            save::field(&source.mods, "unknown").unwrap(),
            save::field(&changed.mods, "unknown").unwrap()
        );
        assert_eq!(
            save::field(&changed.mods, "gameplay_modded_ever")
                .unwrap()
                .as_bool(),
            Some(true)
        );
    }
}
#[test]
fn editor_variant_preserves_source_metadata_and_rejects_reuse_or_stale_previews() {
    let dir = directory();
    let source = dir.join("original.save");
    let original = fixture(b"CSIMD");
    fs::write(&source, &original).unwrap();
    let metadata = serde_json::json!({"thread_id":"synthetic-thread", "note":"Original", "cash":123.456, "future":{"keep":true}});
    fs::write(
        source.with_extension("meta.json"),
        serde_json::to_vec(&metadata).unwrap(),
    )
    .unwrap();
    let amount = parse_amount("9999.25").unwrap();
    let prepared = plan::prepare_cash(&source, amount).unwrap();
    let output = plan::automatic_edited_output(&source, "My edited snapshot").unwrap();
    plan::commit_with_title(&prepared, &output.path, Some(&output.title)).unwrap();
    assert_eq!(fs::read(&source).unwrap(), original);
    assert_eq!(
        fs::read(format!("{}.source-backup", output.path.display())).unwrap(),
        original
    );
    assert_eq!(
        save::cash(&save::read(&output.path).unwrap()).unwrap(),
        amount
    );
    let actual: serde_json::Value =
        serde_json::from_slice(&fs::read(output.path.with_extension("meta.json")).unwrap())
            .unwrap();
    assert_eq!(actual["thread_id"], metadata["thread_id"]);
    assert_eq!(actual["future"], metadata["future"]);
    assert_eq!(actual["note"], "My edited snapshot");
    assert_eq!(actual["cash"], 9999.25);
    assert!(plan::commit_with_title(&prepared, &output.path, Some(&output.title)).is_err());
    let next = plan::automatic_edited_output(&source, "Next").unwrap();
    assert_ne!(next.path, output.path);
    fs::write(&source, fixture(b"CSIMC")).unwrap();
    assert!(plan::commit_with_title(&prepared, &next.path, Some("Next")).is_err());
    assert!(!next.path.exists());
}

#[test]
fn missing_metadata_gets_a_new_title_sidecar_and_metadata_changes_invalidate_a_plan() {
    let dir = directory();
    let source = dir.join("legacy.save");
    fs::write(&source, fixture(b"CSIMC")).unwrap();
    let prepared = plan::prepare_cash(&source, parse_amount("25.12").unwrap()).unwrap();
    let output = plan::automatic_edited_output(&source, "Legacy edited").unwrap();
    plan::commit_with_title(&prepared, &output.path, Some(&output.title)).unwrap();
    let metadata: serde_json::Value =
        serde_json::from_slice(&fs::read(output.path.with_extension("meta.json")).unwrap())
            .unwrap();
    assert_eq!(metadata["note"], "Legacy edited");
    assert!(!source.with_extension("meta.json").exists());
    let next = plan::automatic_edited_output(&source, "Next").unwrap();
    fs::write(source.with_extension("meta.json"), b"{}").unwrap();
    assert!(plan::commit_with_title(&prepared, &next.path, Some("Next")).is_err());
    assert!(!next.path.exists());
}
