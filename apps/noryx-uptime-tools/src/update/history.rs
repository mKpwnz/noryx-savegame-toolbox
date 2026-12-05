//! Intermediate changelogs do not change the latest release's verified download payload.
use super::{REPO, Release, Result, Value, Version, release_notes};
use std::collections::BTreeMap;
const PAGES: u32 = 4;
const NOTES_BYTES: usize = 54 * 1024;
fn stable_version(value: &Value) -> Option<Version> {
    if value["draft"].as_bool()? || value["prerelease"].as_bool()? {
        return None;
    }
    let tag = value["tag_name"].as_str()?;
    if tag.len() > 64 {
        return None;
    }
    Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .ok()
        .filter(|v| v.pre.is_empty())
}
fn shortened(value: &Value) -> bool {
    value["body"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|ch| !ch.is_control() || matches!(ch, '\n' | '\t'))
        .take(8001)
        .count()
        > 8000
}
pub(super) fn include(
    mut release: Release,
    latest: &Value,
    current: &str,
    mut fetch: impl FnMut(u32) -> Result<(Vec<Value>, bool)>,
) -> Release {
    let (Ok(from), Ok(to)) = (Version::parse(current), Version::parse(&release.version)) else {
        return release;
    };
    let mut notes = BTreeMap::new();
    let mut incomplete = shortened(latest);
    for page in 1..=PAGES {
        let Ok((values, more)) = fetch(page) else {
            incomplete = true;
            break;
        };
        if values.len() > 50 {
            incomplete = true;
            break;
        }
        for value in values {
            let Some(version) = stable_version(&value).filter(|v| v > &from && v <= &to) else {
                continue;
            };
            incomplete |= shortened(&value);
            notes
                .entry(version)
                .or_insert_with(|| release_notes(value["body"].as_str()));
        }
        if !more {
            break;
        }
        incomplete |= page == PAGES;
    }
    notes.insert(to, release.notes.clone());
    release.notes = compose(notes, incomplete);
    release
}
fn compose(notes: BTreeMap<Version, String>, mut incomplete: bool) -> String {
    let mut content = String::new();
    for (version, body) in notes.into_iter().rev() {
        let titled = body
            .lines()
            .next()
            .is_some_and(|line| line.starts_with("# ") && line.contains(&version.to_string()));
        let section = if titled {
            body
        } else {
            format!("# v{version}\n\n{body}")
        };
        if content.len() + section.len() + 8 > NOTES_BYTES {
            incomplete = true;
            break;
        }
        if !content.is_empty() {
            content.push_str("\n\n---\n\n");
        }
        content.push_str(&section);
    }
    if incomplete {
        content.insert_str(0, &format!("> Some release notes could not be loaded or exceed the display limit. [Read all changes on GitHub](https://github.com/{REPO}/releases) before updating.\n\n"));
    }
    content
}
#[cfg(test)]
mod tests;
