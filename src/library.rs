//! Stable two-level navigation derived only from Uptime's saved thread metadata.
use crate::discovery::SaveEntry;
use std::{collections::BTreeMap, path::PathBuf};

pub struct RunGroup {
    pub id: String,
    pub name: String,
    pub scenario: String,
    pub site: String,
    pub cash: Option<f64>,
    pub count: usize,
    pub latest: PathBuf,
}

pub fn groups(saves: &[SaveEntry]) -> Vec<RunGroup> {
    let mut groups: Vec<RunGroup> = Vec::new();
    let mut index = BTreeMap::new();
    for entry in saves.iter().take(4096) {
        if let Some(position) = index.get(&entry.thread_id).copied() {
            let group: &mut RunGroup = &mut groups[position];
            group.count += 1;
        } else {
            index.insert(entry.thread_id.clone(), groups.len());
            groups.push(RunGroup {
                id: entry.thread_id.clone(),
                name: entry.thread_name.clone(),
                scenario: entry.scenario.clone(),
                site: entry.site.clone(),
                cash: entry.cash,
                count: 1,
                latest: entry.path.clone(),
            });
        }
    }
    groups
}

pub fn snapshot_kind(entry: &SaveEntry) -> &'static str {
    let name = entry.path.file_stem().unwrap_or_default().to_string_lossy();
    if name.contains("-noryx-modded") {
        "VARIANT"
    } else if name.starts_with("autosave-") {
        "AUTO"
    } else {
        "MANUAL"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save(run: &str, name: &str, cash: f64) -> SaveEntry {
        SaveEntry {
            path: PathBuf::from(name),
            label: name.into(),
            name: name.into(),
            modified_secs: 0,
            thread_id: run.into(),
            thread_name: format!("Run {run}"),
            scenario: "Sandbox".into(),
            site: "Campus".into(),
            cash: Some(cash),
            day: Some(1),
        }
    }

    #[test]
    fn runs_and_snapshots_have_separate_selection_identity() {
        let saves = vec![
            save("a", "newest.save", 20.),
            save("b", "second.save", 30.),
            save("a", "older.save", 10.),
        ];
        let result = groups(&saves);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].count, 2);
        assert_eq!(result[0].latest, PathBuf::from("newest.save"));
        assert_eq!(result[0].cash, Some(20.));
        assert_eq!(result[1].id, "b");
    }

    #[test]
    fn named_save_title_does_not_change_snapshot_type() {
        let mut entry = save("a", "autosave-20261202-150000.save", 20.);
        entry.name = "My title".into();
        assert_eq!(snapshot_kind(&entry), "AUTO");
        entry.path = "autosave-20261202-150000-noryx-modded-2.save".into();
        assert_eq!(snapshot_kind(&entry), "VARIANT");
    }
}
