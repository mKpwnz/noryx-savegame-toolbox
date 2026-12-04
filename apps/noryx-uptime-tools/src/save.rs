use anyhow::{Context, Result, bail, ensure};
use rmpv::Value;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Cursor,
    path::Path,
};

pub const MAX_SAVE: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ActivePack {
    pub id: String,
    pub version: String,
    pub affects_gameplay: bool,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub workshop_id: u64,
    #[serde(default)]
    pub client_required: bool,
    #[serde(default)]
    pub kinds: Vec<String>,
}

pub struct Save {
    pub raw: Vec<u8>,
    pub mods: Value,
    pub active: Vec<ActivePack>,
    pub summary: serde_json::Value,
    span: (usize, usize),
    spans: BTreeMap<String, (usize, usize)>,
}

pub fn hash(raw: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(raw))
}

pub fn regular_path(path: &Path) -> Result<()> {
    ensure!(path.is_absolute(), "Choose an absolute path");
    for ancestor in path.ancestors().take(128) {
        let metadata = fs::symlink_metadata(ancestor)
            .with_context(|| format!("Cannot inspect {}", ancestor.display()))?;
        ensure!(
            !metadata.file_type().is_symlink(),
            "Symbolic links are unsupported"
        );
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(
                metadata.file_attributes() & 0x400 == 0,
                "Reparse points are unsupported"
            );
        }
    }
    ensure!(path.components().count() < 128, "Path is too deep");
    Ok(())
}

pub fn bounded_read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    regular_path(path)?;
    let metadata = fs::metadata(path)?;
    ensure!(
        metadata.is_file() && metadata.len() <= limit,
        "File is not regular or exceeds limit"
    );
    let data = fs::read(path)?;
    ensure!(data.len() as u64 <= limit, "File grew beyond limit");
    Ok(data)
}

pub fn field<'a>(map: &'a Value, key: &str) -> Result<&'a Value> {
    let rows = map.as_map().context("Expected a MessagePack map")?;
    let mut found = rows.iter().filter(|(k, _)| k.as_str() == Some(key));
    let result = &found
        .next()
        .with_context(|| format!("Missing field {key}"))?
        .1;
    ensure!(found.next().is_none(), "Duplicate field {key}");
    Ok(result)
}

fn set(map: &mut Value, key: &str, value: Value) -> Result<()> {
    let Value::Map(rows) = map else {
        bail!("Expected map");
    };
    let row = rows
        .iter_mut()
        .find(|(k, _)| k.as_str() == Some(key))
        .with_context(|| format!("Missing {key}"))?;
    row.1 = value;
    Ok(())
}

pub fn read(path: &Path) -> Result<Save> {
    decode(bounded_read(path, MAX_SAVE)?)
}

pub fn decode(raw: Vec<u8>) -> Result<Save> {
    ensure!(
        raw.len() > 5 && raw.len() as u64 <= MAX_SAVE,
        "Invalid save size"
    );
    ensure!(
        matches!(&raw[..5], b"CSIMC" | b"CSIMD"),
        "Unsupported save format: expected named CSIMC or CSIMD MessagePack"
    );
    let mut cursor = Cursor::new(&raw[5..]);
    let count = rmp::decode::read_map_len(&mut cursor).context("Expected named save map")?;
    ensure!((100..=1024).contains(&count), "Unsupported save layout");
    let mut keys = BTreeSet::new();
    let mut mods = None;
    let mut span = None;
    let mut summary = serde_json::Map::new();
    let mut spans = BTreeMap::new();
    for _ in 0..count {
        let key = rmpv::decode::read_value_with_max_depth(&mut cursor, 8)?;
        let key = key.as_str().context("Non-string root key")?.to_owned();
        ensure!(keys.insert(key.clone()), "Duplicate save root field {key}");
        let start = cursor.position() as usize + 5;
        let value = rmpv::decode::read_value_with_max_depth(&mut cursor, 128)?;
        let end = cursor.position() as usize + 5;
        spans.insert(key.clone(), (start, end));
        if key == "mods" {
            span = Some((start, end));
            mods = Some(value.clone());
        }
        summarize(&mut summary, &key, &value);
    }
    ensure!(
        cursor.position() as usize + 5 == raw.len(),
        "Unexpected trailing save data"
    );
    for key in [
        "config",
        "base_config",
        "scenario_id",
        "cash",
        "pool",
        "customers",
        "mods",
    ] {
        ensure!(keys.contains(key), "Unsupported save missing {key}");
    }
    let mods = mods.context("Missing mod registry")?;
    ensure!(
        field(&mods, "gameplay_modded_ever")?.is_bool(),
        "Invalid modded marker"
    );
    let active: Vec<ActivePack> = rmpv::ext::from_value(field(&mods, "active")?.clone())?;
    ensure!(active.len() <= 256, "Too many active mods");
    let unique: BTreeSet<_> = active.iter().map(|p| &p.id).collect();
    ensure!(unique.len() == active.len(), "Duplicate active pack IDs");
    Ok(Save {
        raw,
        mods,
        active,
        summary: summary.into(),
        span: span.context("Missing mods span")?,
        spans,
    })
}

fn summarize(summary: &mut serde_json::Map<String, serde_json::Value>, key: &str, value: &Value) {
    if [
        "scenario_id",
        "now",
        "cash",
        "reputation",
        "game_status",
        "current_site",
    ]
    .contains(&key)
    {
        summary.insert(key.to_owned(), serde_json::json!(format!("{value}")));
    }
    if ["customers", "pool", "switches", "racks", "units"].contains(&key) {
        let length = value
            .as_array()
            .map(Vec::len)
            .or_else(|| value.as_map().map(Vec::len));
        summary.insert(format!("{key}_entries"), serde_json::json!(length));
    }
}

pub fn add(save: &Save, packs: &[ActivePack]) -> Result<Vec<u8>> {
    change(save, packs, &[])
}

pub fn change(save: &Save, packs: &[ActivePack], removals: &[String]) -> Result<Vec<u8>> {
    ensure!(
        !packs.is_empty() || !removals.is_empty(),
        "Select a mod change"
    );
    ensure!(
        packs.len() <= 128 && removals.len() <= 128,
        "Too many mod changes"
    );
    let removed: BTreeSet<_> = removals.iter().collect();
    ensure!(removed.len() == removals.len(), "Duplicate removal");
    ensure!(
        removals
            .iter()
            .all(|id| save.active.iter().any(|p| &p.id == id)),
        "Removal is not registered in the save"
    );
    let mut mods = save.mods.clone();
    let registry = field(&mods, "active")?
        .as_array()
        .context("Invalid active registry")?;
    ensure!(
        registry.len() == save.active.len(),
        "Invalid registry count"
    );
    // Serde supports both named-map and compact-array records. Use the already decoded ID,
    // while retaining each untouched original record in its own representation.
    let mut active: Vec<Value> = registry
        .iter()
        .zip(&save.active)
        .filter(|(_, record)| !removed.contains(&record.id))
        .map(|(value, _)| value.clone())
        .collect();
    let mut ids: BTreeSet<_> = save.active.iter().map(|p| p.id.clone()).collect();
    for pack in packs {
        ensure!(
            ids.insert(pack.id.clone()),
            "Pack already registered: {}",
            pack.id
        );
        // Match the native writer by naming the fields of each new registration.
        // Keep untouched original map/sequence entries above; name every new field.
        active.push(rmpv::ext::to_value(serde_json::to_value(pack)?)?);
    }
    set(&mut mods, "active", Value::Array(active))?;
    set(&mut mods, "gameplay_modded_ever", true.into())?;
    let mut encoded = Vec::new();
    rmpv::encode::write_value(&mut encoded, &mods)?;
    let (begin, end) = save.span;
    let mut output = Vec::with_capacity(save.raw.len() + encoded.len());
    output.extend_from_slice(&save.raw[..begin]);
    output.extend_from_slice(&encoded);
    output.extend_from_slice(&save.raw[end..]);
    let checked = decode(output.clone())?;
    ensure!(
        checked.summary == save.summary,
        "Migration changed saved progress"
    );
    ensure!(
        checked.active.len() == save.active.len() + packs.len() - removals.len(),
        "Wrong mod count"
    );
    ensure!(
        output[..begin] == save.raw[..begin],
        "Prefix preservation failed"
    );
    ensure!(
        output[checked.span.1..] == save.raw[end..],
        "Suffix preservation failed"
    );
    if field(&checked.mods, "gameplay_modded_ever")?.as_bool() != Some(true) {
        bail!("Modded marker did not persist");
    }
    Ok(output)
}

pub fn content_references(save: &Save, id: &str) -> Result<Vec<String>> {
    let roots = [
        "scenario_id",
        "pool",
        "switches",
        "deliveries",
        "cart",
        "modules",
        "gateways",
        "security_appliances",
        "patch_panels",
        "racks",
        "spares",
        "pending_spare_orders",
        "components",
        "customers",
        "prospects",
        "archetype_catalog",
        "unlocked_services",
        "service_control_planes",
        "service_settings",
        "mod_runtime",
        "mod_panels",
        "mod_toasts",
    ];
    let mut found = Vec::new();
    let prefix = format!("{id}:");
    for root in roots {
        let Some((begin, end)) = save.spans.get(root) else {
            continue;
        };
        let value = rmpv::decode::read_value_with_max_depth(
            &mut Cursor::new(&save.raw[*begin..*end]),
            128,
        )?;
        let mut stack = vec![&value];
        let mut exhausted = false;
        for _ in 0..2_000_000 {
            let Some(value) = stack.pop() else {
                exhausted = true;
                break;
            };
            if value
                .as_str()
                .is_some_and(|s| s == id || s.starts_with(&prefix))
            {
                found.push(root.to_owned());
                exhausted = true;
                break;
            }
            match value {
                Value::Array(values) => stack.extend(values),
                Value::Map(rows) => {
                    for (key, value) in rows {
                        stack.push(key);
                        stack.push(value);
                    }
                }
                _ => {}
            }
            ensure!(stack.len() <= 2_000_000, "Reference scan exceeds bounds");
        }
        ensure!(
            exhausted || stack.is_empty(),
            "Reference scan exceeds node bound"
        );
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let mods = Value::Map(vec![
            ("active".into(), Value::Array(Vec::new())),
            ("gameplay_modded_ever".into(), false.into()),
            (
                "future_registry_field".into(),
                Value::Binary(vec![1, 2, 255]),
            ),
        ]);
        let mut rows = vec![
            ("mods".into(), mods),
            ("scenario_id".into(), "test:original".into()),
            ("cash".into(), 123456789012345678u64.into()),
            ("customers".into(), Value::Array(vec![Value::F32(0.7)])),
            ("config".into(), Value::Map(Vec::new())),
            ("base_config".into(), Value::Map(Vec::new())),
            (
                "pool".into(),
                Value::Map(vec![(
                    Value::Array(vec![1.into(), 2.into()]),
                    Value::F32(1.25),
                )]),
            ),
        ];
        for index in 0..100 {
            rows.push((
                format!("untouched_{index}").into(),
                Value::Binary(vec![0, 0x80, 0xff]),
            ));
        }
        let mut bytes = b"CSIMC".to_vec();
        rmpv::encode::write_value(&mut bytes, &Value::Map(rows)).expect("Fixture encoding");
        bytes
    }

    fn pack() -> ActivePack {
        ActivePack {
            id: "com.test.hardware".into(),
            version: "0.1.0".into(),
            affects_gameplay: true,
            hash: format!("sha256:{}", "0".repeat(64)),
            workshop_id: 123,
            client_required: true,
            kinds: vec!["content".into()],
        }
    }

    #[test]
    fn csimd_changes_preserve_header_unknown_fields_and_every_non_mod_byte() {
        let mut bytes = fixture();
        bytes[..5].copy_from_slice(b"CSIMD");
        let original = decode(bytes).unwrap();
        let added = decode(add(&original, &[pack()]).unwrap()).unwrap();
        assert!(
            field(&added.mods, "active").unwrap().as_array().unwrap()[0].is_map(),
            "New additions use native named records"
        );
        let removed = decode(change(&added, &[], &[pack().id]).unwrap()).unwrap();
        for value in [&added, &removed] {
            assert_eq!(&value.raw[..5], b"CSIMD");
            assert_eq!(&value.raw[..value.span.0], &original.raw[..original.span.0]);
            assert_eq!(&value.raw[value.span.1..], &original.raw[original.span.1..]);
            assert_eq!(
                field(&value.mods, "future_registry_field").unwrap(),
                field(&original.mods, "future_registry_field").unwrap()
            );
            assert_eq!(value.summary, original.summary);
        }
        assert!(removed.active.is_empty());
        let mut unknown = fixture();
        unknown[..5].copy_from_slice(b"CSIMZ");
        assert!(decode(unknown).is_err());
    }

    #[test]
    fn addition_preserves_exact_unrelated_bytes_and_unknown_registry_fields() {
        let before = decode(fixture()).expect("Input save");
        let output = add(&before, &[pack()]).expect("Addition");
        let after = decode(output).expect("Output save");
        assert_eq!(before.summary, after.summary);
        assert_eq!(
            field(&before.mods, "future_registry_field").unwrap(),
            field(&after.mods, "future_registry_field").unwrap()
        );
        assert_eq!(&before.raw[..before.span.0], &after.raw[..after.span.0]);
        assert_eq!(&before.raw[before.span.1..], &after.raw[after.span.1..]);
        assert_eq!(after.active[0].id, "com.test.hardware");
    }

    #[test]
    fn adding_more_never_removes_or_changes_existing_mods() {
        let before = decode(fixture()).unwrap();
        let first = decode(add(&before, &[pack()]).unwrap()).unwrap();
        let mut second_pack = pack();
        second_pack.id = "com.test.second".into();
        let second = decode(add(&first, &[second_pack]).unwrap()).unwrap();
        assert_eq!(
            field(&first.mods, "active").unwrap().as_array().unwrap()[0],
            field(&second.mods, "active").unwrap().as_array().unwrap()[0]
        );
        assert_eq!(second.active.len(), 2);
        assert!(add(&first, &[pack()]).is_err());
    }

    #[test]
    fn unsupported_truncated_duplicate_and_trailing_data_fail_closed() {
        let mut old = fixture();
        old[4] = b'B';
        assert!(decode(old).is_err());
        let mut truncated = fixture();
        truncated.truncate(100);
        assert!(decode(truncated).is_err());
        let mut trailing = fixture();
        trailing.push(0);
        assert!(decode(trailing).is_err());
        let raw = fixture();
        let mut cursor = Cursor::new(&raw[5..]);
        let Value::Map(mut rows) = rmpv::decode::read_value(&mut cursor).unwrap() else {
            panic!("Map");
        };
        rows.push(("cash".into(), 99.into()));
        let mut duplicate = b"CSIMC".to_vec();
        rmpv::encode::write_value(&mut duplicate, &Value::Map(rows)).unwrap();
        assert!(decode(duplicate).is_err());
    }

    #[test]
    fn removal_changes_only_requested_registry_entries_and_keeps_modded_marker() {
        let before = decode(fixture()).unwrap();
        let mut other = pack();
        other.id = "com.test.keep".into();
        let registered = decode(add(&before, &[pack(), other]).unwrap()).unwrap();
        let changed =
            decode(change(&registered, &[], &["com.test.hardware".into()]).unwrap()).unwrap();
        assert_eq!(changed.active.len(), 1);
        assert_eq!(changed.active[0].id, "com.test.keep");
        assert_eq!(changed.summary, registered.summary);
        assert_eq!(
            field(&changed.mods, "gameplay_modded_ever")
                .unwrap()
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            &registered.raw[registered.span.1..],
            &changed.raw[changed.span.1..]
        );
        assert!(change(&registered, &[], &["com.missing".into()]).is_err());
    }

    #[test]
    fn content_scan_finds_scenario_and_nested_hardware_references() {
        let raw = fixture();
        let Value::Map(mut rows) = rmpv::decode::read_value(&mut Cursor::new(&raw[5..])).unwrap()
        else {
            panic!("Map");
        };
        let pool = rows
            .iter_mut()
            .find(|r| r.0.as_str() == Some("pool"))
            .unwrap();
        pool.1 = Value::Array(vec![Value::Map(vec![(
            "sku".into(),
            "com.test.hardware:host".into(),
        )])]);
        let mut updated = b"CSIMC".to_vec();
        rmpv::encode::write_value(&mut updated, &Value::Map(rows)).unwrap();
        let save = decode(updated).unwrap();
        assert_eq!(
            content_references(&save, "com.test.hardware").unwrap(),
            vec!["pool"]
        );
        assert_eq!(
            content_references(&save, "test").unwrap(),
            vec!["scenario_id"]
        );
        assert!(
            content_references(&save, "com.test.unused")
                .unwrap()
                .is_empty()
        );
    }
}
