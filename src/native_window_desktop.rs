//! Unix desktop platforms use GPUI window operations; macOS packaging remains unverified.
use anyhow::Result;
use gpui::Window;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Minimize,
    ToggleMaximize,
    Close,
}
pub fn configure(_: &Window) -> Result<()> {
    Ok(())
}
pub fn appearance(_: &Window, _: bool, _: u32, _: u32) -> Result<()> {
    Ok(())
}
pub fn request_move(window: &Window) -> Result<()> {
    window.start_window_move();
    Ok(())
}
pub fn request_action(window: &mut Window, action: Action) -> Result<()> {
    match action {
        Action::Minimize => window.minimize_window(),
        Action::ToggleMaximize => window.zoom_window(),
        Action::Close => window.remove_window(),
    }
    Ok(())
}
pub fn asset_report() -> Result<serde_json::Value> {
    Ok(
        serde_json::json!({"product":"NORYX | Uptime Tools", "version":env!("CARGO_PKG_VERSION"),
        "platform":std::env::consts::OS, "preview_tools":cfg!(feature="preview-tools"),
        "embedded_notices":crate::licensing::NOTICES.contains("MIT License")}),
    )
}
