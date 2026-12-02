//! Local read-only diagnostics. The live session and selected snapshot are separate identities.
pub mod analyze;
pub mod memory;
pub mod process;
mod sources;
use anyhow::{Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const HISTORY: usize = 10000;
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub level: String,
    pub title: String,
    pub evidence: Value,
}
#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub session: String,
    pub received: u64,
    #[serde(flatten)]
    pub record: memory::Record,
}
#[derive(Clone, Debug, Serialize)]
pub struct Source {
    pub state: String,
    pub detail: String,
    pub updated: Option<u64>,
}
impl Source {
    fn new(state: &str, detail: impl Into<String>) -> Self {
        Self {
            state: state.into(),
            detail: detail.into(),
            updated: Some(now()),
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub identity: process::Identity,
    pub endpoint: String,
    pub sources: [Source; 3],
    pub rest: Value,
    pub findings: Vec<Finding>,
    pub lines: VecDeque<Line>,
    pub evicted: u64,
    pub retained_bytes: usize,
    pub notices: VecDeque<String>,
}
impl Snapshot {
    fn push(&mut self, line: Line) {
        let size = line.record.text.len() + line.record.mod_id.len() + 256;
        for _ in 0..HISTORY {
            if self.lines.len() < HISTORY && self.retained_bytes + size <= 8 * 1024 * 1024 {
                break;
            }
            if let Some(old) = self.lines.pop_front() {
                self.retained_bytes = self
                    .retained_bytes
                    .saturating_sub(old.record.text.len() + old.record.mod_id.len() + 256);
                self.evicted += 1;
            }
        }
        self.retained_bytes += size;
        self.lines.push_back(line);
    }
    fn notice(&mut self, message: impl Into<String>) {
        if self.notices.len() >= 64 {
            self.notices.pop_front();
        }
        self.notices.push_back(message.into());
    }
}

pub struct Connection {
    shared: Arc<Mutex<Snapshot>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Connection {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Connection {
    pub fn start(identity: process::Identity, port: u16, log: PathBuf) -> Result<Self> {
        ensure!(port != 0, "API port must be between 1 and 65535");
        identity.verify_identity()?;
        let shared = Arc::new(Mutex::new(Snapshot {
            identity: identity.clone(),
            endpoint: format!("http://127.0.0.1:{port}/api/v1/diagnostics"),
            sources: [
                Source::new("Discovering", "Validating current ring owners"),
                Source::new(
                    "Connecting",
                    "Loopback REST; association with selected PID is unconfirmed",
                ),
                Source::new(
                    "Connecting",
                    "Shared game log; not proof of process identity",
                ),
            ],
            rest: Value::Null,
            findings: Vec::new(),
            lines: VecDeque::new(),
            evicted: 0,
            retained_bytes: 0,
            notices: VecDeque::new(),
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        for kind in 0..3 {
            let (shared, cancel, identity, log) = (
                shared.clone(),
                cancel.clone(),
                identity.clone(),
                log.clone(),
            );
            let controller = cancel.clone();
            let worker = std::thread::Builder::new()
                .name(format!("diagnostics-{kind}"))
                .spawn(move || match kind {
                    0 => sources::memory_worker(shared, cancel, identity),
                    1 => sources::rest_worker(shared, cancel, port),
                    _ => sources::file_worker(shared, cancel, log),
                });
            if let Err(error) = worker {
                controller.store(true, Ordering::Relaxed);
                return Err(error.into());
            }
        }
        Ok(Self { shared, cancel })
    }
    pub fn snapshot_reader(&self) -> impl FnOnce() -> Option<Snapshot> + Send + 'static {
        let shared = self.shared.clone();
        move || shared.lock().ok().map(|state| state.clone())
    }
}

type Shared = Arc<Mutex<Snapshot>>;
fn update(shared: &Shared, action: impl FnOnce(&mut Snapshot)) {
    if let Ok(mut state) = shared.lock() {
        action(&mut state);
    }
}
fn wait(cancel: &AtomicBool, duration: Duration) -> bool {
    for _ in 0..duration.as_millis().div_ceil(50).min(200) {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    !cancel.load(Ordering::Relaxed)
}

#[derive(Clone, Debug, Serialize)]
pub struct SavedReport {
    pub source: String,
    pub path: PathBuf,
    pub read_at: u64,
    pub modified_at: Option<u64>,
    pub sha256: String,
    pub metrics: Value,
    pub findings: Vec<Finding>,
    pub mods: Vec<crate::save::ActivePack>,
}
pub fn saved_report(path: &Path) -> Result<SavedReport> {
    let before = std::fs::metadata(path)?;
    let saved = crate::save::read(path)?;
    let after = std::fs::metadata(path)?;
    ensure!(
        before.len() == after.len()
            && after.len() == saved.raw.len() as u64
            && before.modified().ok() == after.modified().ok(),
        "Snapshot changed while reading; analyze again"
    );
    let root = rmpv::decode::read_value(&mut std::io::Cursor::new(&saved.raw[5..]))?;
    let (metrics, findings) = analyze::offline(&root);
    let modified_at = std::fs::metadata(path)?
        .modified()
        .ok()
        .and_then(|v| v.duration_since(UNIX_EPOCH).ok())
        .map(|v| v.as_secs());
    Ok(SavedReport {
        source: "Selected save (offline; never loaded in game)".into(),
        path: path.into(),
        read_at: now(),
        modified_at,
        sha256: crate::save::hash(&saved.raw),
        metrics,
        findings,
        mods: saved.active,
    })
}

pub fn export(
    directory: &Path,
    snapshot: Option<&Snapshot>,
    saved: Option<&SavedReport>,
    scope: &str,
    metadata: &[Value],
) -> Result<PathBuf> {
    ensure!(
        directory.is_absolute() && ["all", "mod-logs", "game-log", "save"].contains(&scope),
        "Invalid export request"
    );
    std::fs::create_dir_all(directory)?;
    crate::save::regular_path(directory)?;
    let data = json!({"application":"NORYX | Uptime Tools", "version":env!("CARGO_PKG_VERSION"), "exported_at":now(), "scope":scope, "package_metadata":if scope == "all" { Some(metadata) } else { None },
        "live":if scope == "all" { snapshot.map(|v| json!(v)) } else { None },
        "logs":snapshot.filter(|_| scope == "mod-logs" || scope == "game-log").map(|v| v.lines.iter().filter(|l| (l.record.source == "game-file") == (scope == "game-log")).collect::<Vec<_>>()),
        "selected_save":if scope == "all" || scope == "save" { saved } else { None }});
    let path = directory.join(format!(
        "noryx-diagnostics-{}-{}.json",
        now(),
        uuid::Uuid::new_v4()
    ));
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(&serde_json::to_vec_pretty(&data)?)?;
    file.sync_all()?;
    Ok(path)
}

/// One bounded read-only sample, also used by the headless verifier.
pub fn rest_sample(port: u16) -> Result<Value> {
    ensure!(port > 0, "Invalid loopback API port");
    let client = http::blocking::Client::builder()
        .no_proxy()
        .redirect(http::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(1))
        .timeout(Duration::from_secs(3))
        .build()?;
    let raw = sources::fetch(&client, port)?;
    Ok(
        json!({"source":"Loopback REST (PID/save association unconfirmed)","findings":analyze::live(&raw),"raw":raw}),
    )
}
