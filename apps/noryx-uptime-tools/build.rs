mod desktop {
    include!("../../build-support/desktop.rs");
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    desktop::build_desktop(
        "NORYX | Uptime Tools",
        "noryx-uptime-tools.exe",
        std::path::Path::new("../../crates/noryx-ui/assets"),
        "#0792f1",
    )?;
    let output = std::path::PathBuf::from(std::env::var("OUT_DIR")?);
    let mut summary = format!(
        "NORYX | Uptime Tools {}\nFull license texts: https://github.com/mKpwnz/noryx-uptime-tools/releases/download/v{}/noryx-uptime-tools-v{}-licenses.txt\n\n{}",
        std::env::var("CARGO_PKG_VERSION")?,
        std::env::var("CARGO_PKG_VERSION")?,
        std::env::var("CARGO_PKG_VERSION")?,
        std::fs::read_to_string("../../LICENSE")?
    );
    for path in [
        "assets/fonts/OFL.txt",
        "assets/MAP_ICONS_LICENSE.txt",
        "assets/icons/LICENSE.md",
        "NOTICE-LUCIDE",
    ] {
        let source = std::path::Path::new("../../crates/noryx-ui").join(path);
        println!("cargo:rerun-if-changed={}", source.display());
        let text = std::fs::read_to_string(source)?;
        if text.len() > 64 * 1024 {
            return Err("Asset attribution exceeds limit".into());
        }
        summary.push_str(&format!("\n=== {path} ===\n{text}\n"));
    }
    std::fs::write(output.join("license-summary.txt"), summary)?;
    Ok(())
}
