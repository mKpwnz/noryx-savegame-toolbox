use super::*;
use crate::update::{ASSET, parse_release};
use serde_json::json;
fn entry(version: &str, body: &str) -> Value {
    json!({"tag_name":format!("v{version}"),"body":body,"draft":false,"prerelease":false})
}
fn latest() -> Value {
    let mut value = entry("0.1.4", "Latest changes");
    value["assets"] = json!([{"name":ASSET,"state":"uploaded","size":4096,
        "digest":format!("sha256:{}", "a".repeat(64)),
        "browser_download_url":format!("https://github.com/{REPO}/releases/download/v0.1.4/{ASSET}")}]);
    value
}
#[test]
fn skips_directly_to_latest_and_includes_every_intermediate_version_newest_first() {
    let latest = latest();
    let release = parse_release(&latest, "0.1.1").unwrap().unwrap();
    let url = release.url.clone();
    let digest = release.digest.clone();
    let result = include(release, &latest, "0.1.1", |_| {
        Ok((
            vec![
                entry("0.1.2", "Second"),
                entry("0.1.1", "Do not repeat current"),
                entry("0.1.3", "Third"),
                latest.clone(),
                entry("0.1.3", "Duplicate"),
                entry("0.1.5-beta.1", "Preview must be absent"),
                json!({"tag_name":"v0.1.6","body":"Draft","draft":true,"prerelease":false}),
            ],
            false,
        ))
    });
    assert_eq!(result.version, "0.1.4");
    assert_eq!(result.url, url);
    assert_eq!(result.digest, digest);
    assert!(result.notes.find("v0.1.4") < result.notes.find("v0.1.3"));
    assert!(result.notes.find("v0.1.3") < result.notes.find("v0.1.2"));
    assert!(result.notes.contains("Second") && result.notes.contains("Third"));
    assert!(
        !result.notes.contains("current")
            && !result.notes.contains("Preview")
            && !result.notes.contains("Draft")
            && !result.notes.contains("Duplicate")
    );
}
#[test]
fn follows_history_pages_and_reports_partial_history_without_changing_payload() {
    let latest = latest();
    let release = parse_release(&latest, "0.1.1").unwrap().unwrap();
    let mut pages = Vec::new();
    let complete = include(release.clone(), &latest, "0.1.1", |page| {
        pages.push(page);
        Ok((
            vec![entry(if page == 1 { "0.1.3" } else { "0.1.2" }, "Changes")],
            page == 1,
        ))
    });
    assert_eq!(pages, [1, 2]);
    assert!(complete.notes.contains("v0.1.2"));
    let partial = include(release.clone(), &latest, "0.1.1", |_| {
        anyhow::bail!("offline")
    });
    assert!(
        partial
            .notes
            .contains("Some release notes could not be loaded")
    );
    assert!(partial.notes.contains("Latest changes"));
    assert_eq!(partial.url, release.url);
    let mut calls = 0;
    let capped = include(release, &latest, "0.1.1", |_| {
        calls += 1;
        Ok((Vec::new(), true))
    });
    assert_eq!(calls, PAGES);
    assert!(capped.notes.contains("Read all changes on GitHub"));
}
#[test]
fn history_is_bounded_and_never_uses_an_old_or_prerelease_as_the_target() {
    let latest = latest();
    let release = parse_release(&latest, "0.1.1").unwrap().unwrap();
    let result = include(release, &latest, "0.1.1", |_| {
        Ok((
            (0..50)
                .map(|i| entry(&format!("0.1.{}", i + 2), &"Ä".repeat(9000)))
                .collect(),
            false,
        ))
    });
    assert!(result.notes.len() < 64 * 1024);
    assert!(result.notes.contains("display limit"));
    assert_eq!(result.version, "0.1.4");
    assert!(parse_release(&latest, "0.1.4").unwrap().is_none());
}
