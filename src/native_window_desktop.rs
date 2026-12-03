use anyhow::Result;
pub use noryx_ui::window::*;
pub fn asset_report() -> Result<serde_json::Value> {
    Ok(
        serde_json::json!({"product":"NORYX | Uptime Tools", "version":env!("CARGO_PKG_VERSION"),
        "platform":std::env::consts::OS, "preview_tools":cfg!(feature="preview-tools"),
        "embedded_notices":crate::licensing::NOTICES.contains("MIT License")}),
    )
}
