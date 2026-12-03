mod desktop {
    include!("../../build-support/desktop.rs");
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    desktop::build_desktop(
        "NORYX | Component Lab",
        "noryx-component-lab.exe",
        std::path::Path::new("../../crates/noryx-ui/assets"),
        "#A1FB1A",
    )
}
