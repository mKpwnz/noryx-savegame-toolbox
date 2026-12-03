use anyhow::Result;
pub use noryx_ui::window::*;
pub fn asset_report() -> Result<serde_json::Value> {
    let report = serde_json::json!({"product":"NORYX | Uptime Tools", "version":env!("CARGO_PKG_VERSION"),
        "platform":std::env::consts::OS, "preview_tools":cfg!(feature="preview-tools"),
        "embedded_notices":crate::licensing::NOTICES.contains("MIT License")});
    #[cfg(target_os = "linux")]
    let report = {
        let mut report = report;
        report["launcher_environment_restored"] =
            crate::platform::launcher::environment_restored().into();
        report
    };
    Ok(report)
}
