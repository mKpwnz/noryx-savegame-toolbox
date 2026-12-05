#[path = "../../../apps/noryx-uptime-tools/src/platform/launcher.rs"]
mod launcher;
// Initialize exactly GPUI's Vulkan context without connecting to a desktop or creating a window.
struct Logger;
static LOGGER: Logger = Logger;
impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }
    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            eprintln!("[graphics] {}", record.args());
        }
    }
    fn flush(&self) {}
}
fn main() {
    launcher::restore_environment();
    eprintln!(
        "Launcher environment restored: {}",
        launcher::environment_restored()
    );
    if let Err(error) = log::set_logger(&LOGGER) {
        eprintln!("Cannot initialize logger: {error}");
        std::process::exit(2);
    }
    log::set_max_level(log::LevelFilter::Info);
    // SAFETY: this isolated main-thread probe owns the context until process exit and never creates a surface or submits work.
    let result = unsafe {
        blade_graphics::Context::init(blade_graphics::ContextDesc {
            presentation: true,
            validation: false,
            device_id: 0,
            ..Default::default()
        })
    };
    match result {
        Ok(_) => println!("GPUI-compatible Vulkan context initialized successfully"),
        Err(error) => {
            eprintln!("GPUI-compatible Vulkan initialization failed: {error:?}");
            std::process::exit(1);
        }
    }
}
