//! Development-only launcher. Never included in release downloads.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::{io, path::PathBuf, process::Command};

fn launch() -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let target = executable
        .parent()
        .and_then(|folder| folder.parent())
        .ok_or_else(|| io::Error::other("Test launcher must be in target/update-test"))?;
    let app: PathBuf = if cfg!(windows) {
        target.join("release/noryx-uptime-tools.exe")
    } else {
        target.join("linux/release/noryx-uptime-tools-linux-x64")
    };
    if !app.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Build the app before the test launcher",
        ));
    }
    let mut command = Command::new(app);
    command.arg("--update-test");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    if !command.status()?.success() {
        return Err(io::Error::other("Could not start the isolated update test"));
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let result = launch();
    if let Err(error) = &result
        && let Ok(executable) = std::env::current_exe()
    {
        let _ = std::fs::write(executable.with_extension("error.txt"), error.to_string());
    }
    result
}
