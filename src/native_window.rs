use anyhow::{Result, ensure};
pub use noryx_ui::window::*;
pub fn asset_report() -> Result<serde_json::Value> {
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/noryx.ico"));
    ensure!(
        bytes.len() > 118 && bytes[..4] == [0, 0, 1, 0],
        "Invalid embedded icon container"
    );
    ensure!(icons_available(), "EXE icon resources could not be loaded");
    Ok(
        serde_json::json!({"product":"NORYX | Uptime Tools", "version":env!("CARGO_PKG_VERSION"),
        "icon_frames":u16::from_le_bytes([bytes[4], bytes[5]]), "exe_icon_resource":true,
        "caption":"gpui_integrated_explicit_windows_commands", "style_contract":true, "preview_tools":cfg!(feature = "preview-tools"), "embedded_notices":crate::licensing::NOTICES.contains("self-replace") && crate::licensing::NOTICES.contains("MIT License")}),
    )
}
