//! Compact local attributions and the version-pinned complete release notices.
pub const SUMMARY: &str = include_str!(concat!(env!("OUT_DIR"), "/license-summary.txt"));
pub fn download_url() -> String {
    format!(
        "https://github.com/mKpwnz/noryx-uptime-tools/releases/download/v{0}/noryx-uptime-tools-v{0}-licenses.txt",
        env!("CARGO_PKG_VERSION")
    )
}
#[cfg(test)]
mod tests {
    #[test]
    fn full_notice_download_is_pinned_to_the_running_version() {
        let version = env!("CARGO_PKG_VERSION");
        assert!(super::download_url().contains(&format!("/v{version}/")));
        assert!(super::download_url().ends_with(&format!("-v{version}-licenses.txt")));
        assert!(super::SUMMARY.contains("SIL OPEN FONT LICENSE"));
        assert!(super::SUMMARY.len() < 256 * 1024);
    }
}
