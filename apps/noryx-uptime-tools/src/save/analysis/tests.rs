use super::*;
use crate::save::{
    self,
    editing::{self, Edit},
};
use rmpv::Value;
pub(crate) fn fixture() -> Vec<u8> {
    let mut root = rmpv::decode::read_value(&mut std::io::Cursor::new(
        &crate::editor::tests::fixture(b"CSIMD")[5..],
    ))
    .unwrap();
    let Value::Map(rows) = &mut root else {
        panic!("fixture map");
    };
    let mut replace = |key: &str, value: Value| {
        if let Some((_, old)) = rows.iter_mut().find(|(k, _)| k.as_str() == Some(key)) {
            *old = value;
        } else {
            rows.push((key.into(), value));
        }
    };
    replace(
        "pool",
        map(vec![
            (
                "hosts",
                Value::Array(vec![map(vec![
                    ("id", 1.into()),
                    ("display_name", "Host 1".into()),
                    ("display_name_plain", "Host 1".into()),
                    ("rack_id", 2.into()),
                    ("powered", true.into()),
                    (
                        "sku",
                        map(vec![("name", "Synthetic SKU".into()), ("vcpu", 8.into())]),
                    ),
                    ("unknown", Value::Binary(vec![0, 255, 1])),
                ])]),
            ),
            ("total_mem_mb", 16384.into()),
        ]),
    );
    replace(
        "racks",
        Value::Array(vec![map(vec![("id", 2.into()), ("name", "Rack A".into())])]),
    );
    replace(
        "components",
        Value::Map(vec![(
            1.into(),
            map(vec![
                ("id", 1.into()),
                ("owner", map(vec![("Host", 1.into())])),
                ("kind", "Psu".into()),
                ("health_pct", 95.into()),
                ("wear_hours", 1.25.into()),
                ("status", "Healthy".into()),
                ("spec", "Generic".into()),
            ]),
        )]),
    );
    replace(
        "service_settings",
        map(vec![
            (
                "db",
                map(vec![
                    ("auto_failover_enabled", true.into()),
                    ("default_backup_retention_days", 7.into()),
                ]),
            ),
            ("lb", map(vec![("algorithm", "RoundRobin".into())])),
        ]),
    );
    replace("unlocked_services", Value::Array(vec![]));
    replace("service_control_plane_replica_overrides", map(vec![]));
    replace(
        "config",
        map(vec![
            (
                "service_investment",
                map(vec![(
                    "function",
                    map(vec![("enabled_by_default", false.into())]),
                )]),
            ),
            (
                "service_plane",
                map(vec![(
                    "function",
                    map(vec![
                        ("control_plane_replicas", 1.into()),
                        ("min_control_plane_replicas", 1.into()),
                    ]),
                )]),
            ),
        ]),
    );
    replace(
        "customers",
        Value::Map(vec![(
            1.into(),
            map(vec![
                ("customer", map(vec![("name", "Synthetic customer".into())])),
                ("health", 0.8.into()),
                ("price_multiplier", Value::F32(1.0)),
            ]),
        )]),
    );
    let mut bytes = b"CSIMD".to_vec();
    rmpv::encode::write_value(&mut bytes, &root).unwrap();
    bytes
}
fn map(fields: Vec<(&str, Value)>) -> Value {
    Value::Map(
        fields
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    )
}
#[test]
fn parser_counts_hosts_resolves_component_owners_and_keeps_numeric_keys() {
    let saved = save::decode(fixture()).unwrap();
    let analysis = Analysis::read(&saved);
    assert_eq!(analysis.counts["Server"], 1);
    let component = analysis
        .records
        .iter()
        .find(|record| record.id == "components:1")
        .unwrap();
    assert_eq!(component.links, vec!["pool:1"]);
    assert!(
        component
            .facts
            .iter()
            .any(|(key, value)| key == "Linked entity" && value.contains("Host 1"))
    );
    assert!(
        analysis
            .records
            .iter()
            .any(|record| record.title == "Synthetic customer")
    );
}
#[test]
fn beta_edits_preserve_unedited_roots_unknown_nested_values_and_registry() {
    let bytes = fixture();
    let saved = save::decode(bytes.clone()).unwrap();
    let edits = [
        Edit {
            id: "service:db:auto_failover_enabled".into(),
            value: false.into(),
        },
        Edit {
            id: "unlock:Function".into(),
            value: true.into(),
        },
        Edit {
            id: "replicas:Function".into(),
            value: 3.into(),
        },
        Edit {
            id: "pool:1:name".into(),
            value: "Renamed host".into(),
        },
        Edit {
            id: "components:1:health_pct".into(),
            value: 70.into(),
        },
        Edit {
            id: "components:1:wear_hours".into(),
            value: 2.5.into(),
        },
        Edit {
            id: "customers:1:customer-name".into(),
            value: "Renamed customer".into(),
        },
    ];
    let after = save::decode(editing::apply(&saved, &edits).unwrap()).unwrap();
    assert_eq!(
        after.section("scenario_id").unwrap(),
        saved.section("scenario_id").unwrap()
    );
    assert_eq!(save::cash(&after).unwrap(), save::cash(&saved).unwrap());
    assert_eq!(
        save::field(&after.mods, "active").unwrap(),
        save::field(&saved.mods, "active").unwrap()
    );
    let pool = after.section("pool").unwrap();
    let host = &field(&pool, "hosts").unwrap().as_array().unwrap()[0];
    assert_eq!(
        field(host, "display_name").unwrap().as_str(),
        Some("Renamed host")
    );
    assert_eq!(
        field(host, "unknown").unwrap(),
        &Value::Binary(vec![0, 255, 1])
    );
    let defs = Analysis::read(&after);
    for edit in &edits {
        assert_eq!(
            defs.fields
                .iter()
                .find(|field| field.id == edit.id)
                .unwrap()
                .original,
            edit.value
        );
    }
    assert_eq!(saved.raw, bytes);
}
#[test]
fn invalid_fields_values_and_duplicate_edits_are_rejected() {
    let saved = save::decode(fixture()).unwrap();
    for edit in [
        Edit {
            id: "components:1:health_pct".into(),
            value: 101.into(),
        },
        Edit {
            id: "replicas:Function".into(),
            value: 0.into(),
        },
        Edit {
            id: "service:lb:algorithm".into(),
            value: "LeastConnections".into(),
        },
        Edit {
            id: "hidden:world-time".into(),
            value: 42.into(),
        },
    ] {
        assert!(editing::apply(&saved, &[edit]).is_err());
    }
    let edit = Edit {
        id: "replicas:Function".into(),
        value: 2.into(),
    };
    assert!(editing::apply(&saved, &[edit.clone(), edit]).is_err());
}
#[test]
fn reviewed_beta_and_cash_changes_commit_together_with_verified_backup() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-fixtures")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    let source = dir.join("source.save");
    let original = fixture();
    std::fs::write(&source, &original).unwrap();
    let mut plan = crate::plan::prepare_editor(
        &source,
        std::path::Path::new(""),
        &[],
        &[],
        &[],
        Some(12500025000000),
        &|_| {},
    )
    .unwrap();
    plan.apply_beta(&[
        Edit {
            id: "unlock:Function".into(),
            value: true.into(),
        },
        Edit {
            id: "components:1:health_pct".into(),
            value: 80.into(),
        },
    ])
    .unwrap();
    let output = crate::plan::automatic_edited_output(&source, "Combined BETA").unwrap();
    crate::plan::commit_with_title(&plan, &output.path, Some("Combined BETA")).unwrap();
    let saved = save::read(&output.path).unwrap();
    assert_eq!(save::cash(&saved).unwrap(), 12500025000000);
    assert_eq!(
        std::fs::read(format!("{}.source-backup", output.path.display())).unwrap(),
        original
    );
    assert!(
        Analysis::read(&saved)
            .fields
            .iter()
            .any(|field| field.id == "unlock:Function" && field.original.as_bool() == Some(true))
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn customer_price_edits_preserve_native_single_precision() {
    let saved = save::decode(fixture()).unwrap();
    let analysis = Analysis::read(&saved);
    let definition = analysis
        .fields
        .iter()
        .find(|field| field.id == "customers:1:price_multiplier")
        .unwrap();
    let value = definition.parse("1.1").unwrap();
    assert_eq!(value, Value::F32(1.1));
    let output = save::decode(
        editing::apply(
            &saved,
            &[Edit {
                id: definition.id.clone(),
                value: value.clone(),
            }],
        )
        .unwrap(),
    )
    .unwrap();
    let after = Analysis::read(&output);
    assert_eq!(
        after
            .fields
            .iter()
            .find(|field| field.id == definition.id)
            .unwrap()
            .original,
        value
    );
    assert!(
        editing::apply(
            &saved,
            &[Edit {
                id: definition.id.clone(),
                value: Value::F64(1.1)
            }]
        )
        .is_err()
    );
}

#[test]
fn sfp_modules_resolve_nested_mount_owners_and_keep_spares_unassigned() {
    let mut root = rmpv::decode::read_value(&mut std::io::Cursor::new(&fixture()[5..])).unwrap();
    let make = |id: i64, owner: &str| {
        map(vec![
            ("id", id.into()),
            ("sku", map(vec![("name", "25G SFP28 Module".into())])),
            (
                "mount",
                map(vec![
                    ("owner", map(vec![(owner, 1.into())])),
                    ("family", "NicCage".into()),
                    ("slot", 0.into()),
                ]),
            ),
            ("health_pct", 100.into()),
            ("wear_hours", 0.0.into()),
            ("status", "Healthy".into()),
        ])
    };
    let mounted = make(42, "Host");
    let unknown = make(43, "UnknownOwner");
    let Value::Map(root_fields) = &mut root else {
        panic!("Synthetic map");
    };
    root_fields.push((
        "modules".into(),
        Value::Map(vec![(42.into(), mounted), (43.into(), unknown)]),
    ));
    let mut bytes = b"CSIMD".to_vec();
    rmpv::encode::write_value(&mut bytes, &root).unwrap();
    let saved = save::decode(bytes.clone()).unwrap();
    let analysis = Analysis::read(&saved);
    let record = analysis
        .records
        .iter()
        .find(|r| r.id == "modules:42")
        .unwrap();
    assert_eq!(record.links, vec!["pool:1"]);
    assert_eq!(record.title, "25G SFP28 Module");
    assert!(record.fields.iter().any(|id| id == "modules:42:health_pct"));
    assert!(
        analysis
            .records
            .iter()
            .find(|r| r.id == "modules:43")
            .unwrap()
            .links
            .is_empty()
    );
    let output = editing::apply(
        &saved,
        &[Edit {
            id: "modules:42:health_pct".into(),
            value: 55.into(),
        }],
    )
    .unwrap();
    assert_eq!(saved.raw, bytes);
    let edited = save::decode(output).unwrap();
    let modules = edited.section("modules").unwrap();
    let changed = &modules.as_map().unwrap()[0].1;
    assert_eq!(get(changed, "health_pct").unwrap().as_i64(), Some(55));
    assert_eq!(
        get(changed, "mount"),
        get(
            &root
                .as_map()
                .unwrap()
                .iter()
                .find(|(k, _)| k.as_str() == Some("modules"))
                .unwrap()
                .1
                .as_map()
                .unwrap()[0]
                .1,
            "mount"
        )
    );
}
