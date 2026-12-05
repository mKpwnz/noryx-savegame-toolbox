use anyhow::Result;
use gpui::*;
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if let Some(bytes) = crate::icons::load(path) {
            return Ok(Some(std::borrow::Cow::Borrowed(bytes)));
        }
        let bytes: &[u8] = match path {
            "noryx-symbol-accent.svg" => include_bytes!("../assets/noryx-symbol-accent.svg"),
            "noryx-symbol-light.svg" => include_bytes!("../assets/noryx-symbol-light.svg"),
            "noryx-wordmark.svg" => include_bytes!("../assets/noryx-wordmark.svg"),
            "noryx-lettering.svg" => include_bytes!("../assets/noryx-lettering.svg"),
            _ => return Ok(None),
        };
        Ok(Some(std::borrow::Cow::Borrowed(bytes)))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths: Vec<SharedString> = [
            "noryx-symbol-accent.svg",
            "noryx-symbol-light.svg",
            "noryx-wordmark.svg",
            "filter.svg",
            "refresh.svg",
            "home.svg",
            "noryx-lettering.svg",
            "window-min.svg",
            "window-max.svg",
            "window-restore.svg",
            "window-close.svg",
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
        .filter(|item| item.starts_with(path))
        .map(Into::into)
        .collect();
        paths.extend(crate::icons::paths(path));
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
