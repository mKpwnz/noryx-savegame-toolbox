//! Presentation only: keep native PathBuf values unchanged for filesystem/SDK calls.
use std::path::Path;
pub fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    if matches!(super::host(), super::DesktopOs::Windows) {
        windows_display(&text)
    } else {
        text.into_owned()
    }
}
fn windows_display(text: &str) -> String {
    let native = text.replace('/', "\\");
    if let Some(unc) = native.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    if let Some(disk) = native.strip_prefix(r"\\?\") {
        let bytes = disk.as_bytes();
        if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1..3] == *b":\\" {
            return disk.to_owned();
        }
    }
    native
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_paths_display_native_separators_without_changing_the_access_path() {
        for (raw, expected) in [
            (
                r"D:\Games\Steam/steamapps/common/Uptime",
                r"D:\Games\Steam\steamapps\common\Uptime",
            ),
            (
                r"\\?\D:\Games\Uptime/ModSDK/bin/uptime-mod.exe",
                r"D:\Games\Uptime\ModSDK\bin\uptime-mod.exe",
            ),
            (r"\\?\UNC\server\share/Uptime", r"\\server\share\Uptime"),
            (r"\\server\share/Uptime", r"\\server\share\Uptime"),
            (
                r"C:/Users/Example/My Saves/世界",
                r"C:\Users\Example\My Saves\世界",
            ),
            (r"\\?\Volume{123}\data", r"\\?\Volume{123}\data"),
        ] {
            assert_eq!(windows_display(raw), expected);
        }
        let path = Path::new(r"D:\Games\Uptime/mods");
        let original = path.to_path_buf();
        let _ = display_path(path);
        assert_eq!(path, original);
    }
    #[cfg(windows)]
    #[test]
    fn mixed_and_verbatim_paths_reach_the_same_owned_file() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures")
            .join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(root.join("My Saves/世界")).unwrap();
        let native = root
            .canonicalize()
            .unwrap()
            .join("My Saves/世界/snapshot.save");
        std::fs::write(&native, b"owned synthetic path fixture").unwrap();
        let visible = display_path(&native);
        assert!(!visible.contains('/') && !visible.starts_with(r"\\?\"));
        assert_eq!(
            std::fs::read(&native).unwrap(),
            std::fs::read(&visible).unwrap()
        );
        std::fs::remove_file(&native).unwrap();
        std::fs::remove_dir(native.parent().unwrap()).unwrap();
        std::fs::remove_dir(native.parent().unwrap().parent().unwrap()).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[cfg(not(windows))]
    #[test]
    fn unix_display_preserves_backslashes_in_actual_filenames() {
        assert_eq!(
            display_path(Path::new(r"/home/user/my\save")),
            r"/home/user/my\save"
        );
    }
}
