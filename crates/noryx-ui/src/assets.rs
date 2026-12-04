use anyhow::Result;
use gpui::*;
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let bytes: &[u8] = match path {
            "noryx-symbol-accent.svg" => include_bytes!("../assets/noryx-symbol-accent.svg"),
            "noryx-symbol-light.svg" => include_bytes!("../assets/noryx-symbol-light.svg"),
            "noryx-wordmark.svg" => include_bytes!("../assets/noryx-wordmark.svg"),
            "refresh.svg" => include_bytes!("../assets/refresh.svg"),
            "home.svg" => include_bytes!("../assets/home.svg"),
            "noryx-lettering.svg" => include_bytes!("../assets/noryx-lettering.svg"),
            "minimize.svg" => include_bytes!("../assets/minimize.svg"),
            "maximize.svg" => include_bytes!("../assets/maximize.svg"),
            "restore.svg" => include_bytes!("../assets/restore.svg"),
            "close.svg" => include_bytes!("../assets/close.svg"),
            "shield.svg" => include_bytes!("../assets/shield.svg"),
            "info.svg" => include_bytes!("../assets/info.svg"),
            "check.svg" => include_bytes!("../assets/check.svg"),
            "chevron-right.svg" => include_bytes!("../assets/chevron-right.svg"),
            "chevron-down.svg" => include_bytes!("../assets/chevron-down.svg"),
            "mods.svg" => include_bytes!("../assets/mods.svg"),
            "settings.svg" => include_bytes!("../assets/settings.svg"),
            "map-colocation.svg" => include_bytes!("../assets/map-colocation.svg"),
            "map-campus.svg" => include_bytes!("../assets/map-campus.svg"),
            "map-garage.svg" => include_bytes!("../assets/map-garage.svg"),
            "map-basement.svg" => include_bytes!("../assets/map-basement.svg"),
            "spinner.svg" => include_bytes!("../assets/spinner.svg"),
            _ => return Ok(None),
        };
        Ok(Some(std::borrow::Cow::Borrowed(bytes)))
    }
    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok([
            "noryx-symbol-accent.svg",
            "noryx-symbol-light.svg",
            "noryx-wordmark.svg",
            "refresh.svg",
            "home.svg",
            "noryx-lettering.svg",
            "minimize.svg",
            "maximize.svg",
            "restore.svg",
            "close.svg",
            "shield.svg",
            "info.svg",
            "chevron-down.svg",
            "chevron-right.svg",
            "check.svg",
            "mods.svg",
            "settings.svg",
            "map-colocation.svg",
            "map-campus.svg",
            "map-garage.svg",
            "map-basement.svg",
            "spinner.svg",
        ]
        .into_iter()
        .map(Into::into)
        .collect())
    }
}
