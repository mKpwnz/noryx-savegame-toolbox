//! Restore the caller environment after the dynamic loader has selected compatible libraries.
use std::sync::atomic::{AtomicBool, Ordering};
static RESTORED: AtomicBool = AtomicBool::new(false);

/// Must be the first application call in main, before creating any application threads.
pub(crate) fn restore_environment() {
    if std::env::var_os("NORYX_APPIMAGE_BOOTSTRAP").as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    let original = match std::env::var("NORYX_ORIGINAL_LD_PATH_SET").as_deref() {
        Ok("1") => Some(std::env::var_os("NORYX_ORIGINAL_LD_PATH").unwrap_or_default()),
        _ => None,
    };
    // SAFETY: invoked first in main, before app executors, GUI initialization or application threads.
    unsafe {
        match &original {
            Some(value) => std::env::set_var("LD_LIBRARY_PATH", value),
            None => std::env::remove_var("LD_LIBRARY_PATH"),
        }
        for name in [
            "NORYX_APPIMAGE_BOOTSTRAP",
            "NORYX_ORIGINAL_LD_PATH_SET",
            "NORYX_ORIGINAL_LD_PATH",
        ] {
            std::env::remove_var(name);
        }
    }
    RESTORED.store(
        std::env::var_os("LD_LIBRARY_PATH") == original,
        Ordering::Relaxed,
    );
}
pub(crate) fn environment_restored() -> bool {
    RESTORED.load(Ordering::Relaxed)
}
