//! Complete notices are embedded in official standalone builds.
use anyhow::{Context, Result};
use std::{io::Write, path::PathBuf};
pub const NOTICES: &str = include_str!(concat!(env!("OUT_DIR"), "/licenses.txt"));

pub fn export() -> Result<PathBuf> {
    let directory = crate::platform::cache_home()
        .context("Application cache directory unavailable")?
        .join("NORYX/UptimeTools/licenses");
    std::fs::create_dir_all(&directory)?;
    crate::save::regular_path(&directory)?;
    let path = directory.join(format!(
        "licenses-{}-{}.txt",
        env!("CARGO_PKG_VERSION"),
        uuid::Uuid::new_v4()
    ));
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    file.write_all(NOTICES.as_bytes())?;
    file.sync_all()?;
    Ok(path)
}
