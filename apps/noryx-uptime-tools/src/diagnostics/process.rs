//! Windows process inventory and identity checks. No process is started or modified here.
use super::memory;
use anyhow::{Result, ensure};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Diagnostics::ToolHelp::*, Threading::*},
};

#[derive(Clone, Debug, Serialize)]
pub struct Identity {
    pub pid: u32,
    pub started: u64,
    pub path: PathBuf,
    pub hash: String,
}
impl Identity {
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.pid, self.started, self.hash)
    }
    pub fn verify_identity(&self) -> Result<()> {
        let (path, started) = query(self.pid)?;
        ensure!(
            path == self.path && started == self.started,
            "Process identity changed; reconnect"
        );
        Ok(())
    }

    pub fn verify(&self) -> Result<memory::Reader> {
        ensure!(
            query(self.pid)?.0 == self.path,
            "Process executable changed"
        );
        let reader = memory::Reader::open(self.pid)?;
        ensure!(
            reader.creation_time()? == self.started,
            "Process identity changed; reconnect"
        );
        Ok(reader)
    }
}

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: sole owner of an OS handle.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

fn query(pid: u32) -> Result<(PathBuf, u64)> {
    // SAFETY: process query only; OS validates PID and output buffers.
    let handle = Handle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) });
    ensure!(
        !handle.0.is_null(),
        "Process unavailable or query permission denied"
    );
    let mut buffer = vec![0u16; 32768];
    let mut length = buffer.len() as u32;
    let mut times = [FILETIME::default(); 4];
    // SAFETY: buffers have the documented sizes and are exclusive.
    unsafe {
        ensure!(
            QueryFullProcessImageNameW(handle.0, 0, buffer.as_mut_ptr(), &mut length) != 0,
            "Cannot read process path"
        );
        ensure!(
            GetProcessTimes(
                handle.0,
                &mut times[0],
                &mut times[1],
                &mut times[2],
                &mut times[3]
            ) != 0,
            "Cannot read process start time"
        );
    }
    let path = PathBuf::from(String::from_utf16(&buffer[..length as usize])?).canonicalize()?;
    Ok((
        path,
        ((times[0].dwHighDateTime as u64) << 32) | times[0].dwLowDateTime as u64,
    ))
}

fn inventory() -> Result<BTreeMap<u32, (u32, String)>> {
    // SAFETY: snapshot creation uses scalar constants and returns an owned handle.
    let handle = Handle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) });
    ensure!(
        handle.0 != INVALID_HANDLE_VALUE,
        "Cannot enumerate processes"
    );
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut rows = BTreeMap::new();
    // SAFETY: initialized correctly sized output record.
    let mut available = unsafe { Process32FirstW(handle.0, &mut entry) } != 0;
    for _ in 0..32768 {
        if !available {
            return Ok(rows);
        }
        let len = entry
            .szExeFile
            .iter()
            .position(|v| *v == 0)
            .unwrap_or(entry.szExeFile.len());
        rows.insert(
            entry.th32ProcessID,
            (
                entry.th32ParentProcessID,
                String::from_utf16_lossy(&entry.szExeFile[..len]),
            ),
        );
        // SAFETY: same correctly sized output buffer and live snapshot handle.
        available = unsafe { Process32NextW(handle.0, &mut entry) } != 0;
    }
    anyhow::bail!("Process inventory exceeds its limit")
}

fn belongs_to_game(pid: u32, rows: &BTreeMap<u32, (u32, String)>, game: &Path) -> bool {
    let mut parent = pid;
    let mut found = false;
    for _ in 0..32 {
        if parent == std::process::id() {
            return false;
        }
        let Some((next, name)) = rows.get(&parent) else {
            break;
        };
        if name.to_ascii_lowercase().starts_with("noryx-")
            || name.eq_ignore_ascii_case("uptime-observability-probe.exe")
        {
            return false;
        }
        if name.eq_ignore_ascii_case("Uptime.exe")
            && let Ok((path, _)) = query(parent)
            && path.starts_with(game)
        {
            found = true;
        }
        if *next == parent || *next == 0 {
            break;
        }
        parent = *next;
    }
    found
}

pub fn discover(game: &Path) -> Result<Vec<Identity>> {
    let game = game.canonicalize()?;
    let expected = game
        .join("bin/x86_64-pc-windows-gnu/sim-runner.exe")
        .canonicalize()?;
    let hash = crate::save::hash(&crate::save::bounded_read(&expected, 256 * 1024 * 1024)?);
    let rows = inventory()?;
    let mut result = Vec::new();
    for (&pid, (_, name)) in rows.iter().take(32768) {
        if !name.eq_ignore_ascii_case("sim-runner.exe") || !belongs_to_game(pid, &rows, &game) {
            continue;
        }
        if let Ok((path, started)) = query(pid)
            && path == expected
        {
            result.push(Identity {
                pid,
                started,
                path,
                hash: hash.clone(),
            });
        }
        ensure!(result.len() <= 16, "Too many running game instances");
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changed_creation_time_and_executable_are_refused() {
        let identity = Identity {
            pid: std::process::id(),
            started: 0,
            path: std::env::current_exe().unwrap().canonicalize().unwrap(),
            hash: "test".into(),
        };
        assert!(identity.verify().is_err());
        let other = Identity {
            path: identity.path.with_file_name("another.exe"),
            ..identity
        };
        assert!(other.verify().is_err());
    }
}
