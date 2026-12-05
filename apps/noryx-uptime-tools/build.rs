mod desktop {
    include!("../../build-support/desktop.rs");
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    desktop::build_desktop(
        "NORYX | Uptime Tools",
        "noryx-uptime-tools.exe",
        std::path::Path::new("../../crates/noryx-ui/assets"),
        "#0792f1",
    )
}
