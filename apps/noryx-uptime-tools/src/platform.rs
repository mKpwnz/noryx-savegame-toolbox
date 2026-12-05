//! Desktop platform definitions. macOS paths/backends are prepared, not release-certified.
use std::path::{Path, PathBuf};
mod display;
pub use display::display_path;
#[cfg(target_os = "linux")]
pub(crate) mod launcher;

#[derive(Clone, Copy)]
pub enum DesktopOs {
    Windows,
    Linux,
    MacOs,
}
pub fn host() -> DesktopOs {
    match std::env::consts::OS {
        "windows" => DesktopOs::Windows,
        "macos" => DesktopOs::MacOs,
        _ => DesktopOs::Linux,
    }
}
struct Layout {
    label: &'static str,
    data: &'static str,
    cache: &'static str,
    validator: &'static str,
    runners: &'static [&'static str],
    frontends: &'static [&'static str],
    steam: &'static [&'static str],
}
fn layout(os: DesktopOs) -> Layout {
    match os {
        DesktopOs::Windows => Layout {
            label: "Windows 64-bit",
            data: "AppData/Roaming",
            cache: "AppData/Local",
            validator: "ModSDK/bin/uptime-mod.exe",
            runners: &["bin/x86_64-pc-windows-gnu/sim-runner.exe"],
            frontends: &["Uptime.exe"],
            steam: &[],
        },
        DesktopOs::Linux => Layout {
            label: "Linux 64-bit",
            data: ".local/share",
            cache: ".cache",
            validator: "ModSDK/bin/uptime-mod",
            runners: &[
                "bin/x86_64-unknown-linux-gnu/sim-runner",
                "bin/x86_64-unknown-linux-musl/sim-runner",
                "bin/sim-runner",
                "sim-runner",
            ],
            frontends: &["Uptime", "Uptime.x86_64", "uptime"],
            steam: &[
                ".steam/steam",
                ".local/share/Steam",
                ".var/app/com.valvesoftware.Steam/.local/share/Steam",
            ],
        },
        DesktopOs::MacOs => Layout {
            label: "macOS",
            data: "Library/Application Support",
            cache: "Library/Caches",
            validator: "ModSDK/bin/uptime-mod",
            runners: &[
                "bin/aarch64-apple-darwin/sim-runner",
                "bin/x86_64-apple-darwin/sim-runner",
                "Contents/MacOS/sim-runner",
            ],
            frontends: &["Uptime.app/Contents/MacOS/Uptime", "Contents/MacOS/Uptime"],
            steam: &["Library/Application Support/Steam"],
        },
    }
}
fn home() -> PathBuf {
    PathBuf::from(
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .unwrap_or_default(),
    )
}
pub fn data_home() -> PathBuf {
    if let Some(path) = std::env::var_os("APPDATA") {
        return PathBuf::from(path);
    }
    if matches!(host(), DesktopOs::Linux)
        && let Some(path) = std::env::var_os("XDG_DATA_HOME")
    {
        return PathBuf::from(path);
    }
    home().join(layout(host()).data)
}
pub fn cache_home() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("LOCALAPPDATA") {
        return Some(PathBuf::from(path));
    }
    if matches!(host(), DesktopOs::Linux)
        && let Some(path) = std::env::var_os("XDG_CACHE_HOME")
    {
        return Some(PathBuf::from(path));
    }
    Some(home().join(layout(host()).cache))
}
pub fn validator(game: &Path) -> PathBuf {
    game.join(layout(host()).validator)
}
pub fn runner(game: &Path) -> PathBuf {
    let paths = layout(host()).runners;
    paths
        .iter()
        .map(|name| game.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| game.join(paths[0]))
}
pub fn game_present(game: &Path) -> bool {
    layout(host())
        .frontends
        .iter()
        .any(|name| game.join(name).is_file())
}
pub fn steam_roots() -> Vec<PathBuf> {
    layout(host())
        .steam
        .iter()
        .map(|name| home().join(name))
        .collect()
}
pub fn platform_label() -> &'static str {
    layout(host()).label
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_layouts_keep_macos_separate_from_linux() {
        let mac = layout(DesktopOs::MacOs);
        assert_eq!(mac.data, "Library/Application Support");
        assert_eq!(mac.cache, "Library/Caches");
        assert!(
            mac.runners
                .iter()
                .all(|p| !p.contains("linux") && !p.ends_with(".exe"))
        );
        assert_eq!(
            layout(DesktopOs::Windows).validator,
            "ModSDK/bin/uptime-mod.exe"
        );
        assert_eq!(layout(DesktopOs::Linux).validator, "ModSDK/bin/uptime-mod");
    }
}
