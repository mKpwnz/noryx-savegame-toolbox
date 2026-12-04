use super::*;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    os::windows::fs::OpenOptionsExt,
    time::Instant,
};

pub(super) fn memory_worker(shared: Shared, cancel: Arc<AtomicBool>, identity: process::Identity) {
    if identity.hash != memory::PROFILE_HASH {
        update(&shared, |s| {
            s.sources[0] = Source::new(
                "Unsupported build",
                format!(
                    "No RAM profile for {}. REST and file remain available.",
                    identity.hash
                ),
            )
        });
        return;
    }
    let result = identity.verify();
    let reader = match result {
        Ok(reader) => reader,
        Err(error) => {
            update(&shared, |s| {
                s.sources[0] = Source::new("Unavailable", error.to_string())
            });
            return;
        }
    };
    let mut scan = reader.discover(&cancel);
    let mut cursors = BTreeMap::<String, u64>::new();
    let mut rediscovery = Instant::now();
    let mut epoch = 0u64;
    let mut needs_discovery = false;
    let mut old_confirmed = std::collections::BTreeSet::<String>::new();
    update(&shared, |s| {
        s.notice(format!(
            "RAM discovery: {} bytes, {} ms, {} candidate owner(s), coverage {}",
            scan.bytes,
            scan.elapsed_ms,
            scan.rings.len(),
            if scan.complete {
                "complete"
            } else {
                "limited; candidates not accepted"
            }
        ))
    });
    if !scan.complete {
        scan.rings.clear();
    }
    for _ in 0..172800 {
        if !wait(&cancel, Duration::from_millis(750)) {
            return;
        }
        if reader.creation_time().ok() != Some(identity.started) || identity.verify().is_err() {
            update(&shared, |s| {
                s.sources[0] = Source::new(
                    "Disconnected",
                    "Selected process exited or identity changed. Choose a new session.",
                )
            });
            return;
        }
        let (rows, _) = reader.advance(&mut scan.rings);
        let confirmed = scan.rings.iter().filter(|ring| ring.confirmed).count();
        let confirmed_ids: std::collections::BTreeSet<_> = scan
            .rings
            .iter()
            .filter(|ring| ring.confirmed)
            .map(|ring| ring.rows[0].mod_id.clone())
            .collect();
        let lost = old_confirmed
            .difference(&confirmed_ids)
            .cloned()
            .collect::<Vec<_>>();
        if !lost.is_empty() {
            needs_discovery = true;
            epoch += 1;
            for id in &lost {
                cursors.remove(id);
            }
            update(&shared, |s| {
                s.notice(format!(
                    "RAM ownership lost/reset for {}; epoch {epoch}; potential gap",
                    lost.join(", ")
                ))
            });
        }
        old_confirmed = confirmed_ids;
        update(&shared, |s| {
            s.sources[0] = Source::new(
                if confirmed > 0 {
                    "Connected"
                } else {
                    "Waiting for new logs"
                },
                format!(
                    "{confirmed} confirmed ring(s). Developer Mode and naturally advancing logs required; no game commands are sent."
                ),
            );
            let mut first_by_mod = std::collections::BTreeSet::new();
            for record in rows {
                if first_by_mod.insert(record.mod_id.clone())
                    && let Some(cursor) = cursors.get(&record.mod_id).filter(|c| **c > 0)
                    && !scan
                        .rings
                        .iter()
                        .filter(|ring| ring.confirmed && ring.rows[0].mod_id == record.mod_id)
                        .any(|ring| ring.rows.iter().any(|r| r.seq == *cursor))
                {
                    s.notice(format!(
                        "{} ring no longer contains prior cursor; potential log gap",
                        record.mod_id
                    ));
                }
                let cursor = cursors.entry(record.mod_id.clone()).or_default();
                if record.seq <= *cursor {
                    continue;
                }
                // Sequence is global in this build: numeric gaps per mod are not loss proof.
                *cursor = record.seq;
                s.push(Line {
                    session: format!("{}:epoch:{epoch}", identity.key()),
                    received: now(),
                    record,
                });
            }
        });
        if rediscovery.elapsed() >= Duration::from_secs(30) && (confirmed == 0 || needs_discovery) {
            update(&shared, |s| {
                s.sources[0] = Source::new(
                    "Reconnecting",
                    "Bounded owner discovery; previous history remains historical",
                )
            });
            scan = reader.discover(&cancel);
            if !scan.complete {
                scan.rings.clear();
            }
            cursors.clear();
            old_confirmed.clear();
            needs_discovery = false;
            epoch += 1;
            rediscovery = Instant::now();
            update(&shared, |s| {
                s.notice("RAM owner/session reset: cursors cleared; potential log gap")
            });
        }
    }
    update(&shared, |s| {
        s.sources[0] = Source::new(
            "Disconnected",
            "Polling limit reached; reconnect to continue",
        )
    });
}

pub(super) fn fetch(client: &http::blocking::Client, port: u16) -> Result<Value> {
    let response = client
        .get(format!("http://127.0.0.1:{port}/api/v1/diagnostics"))
        .send()?
        .error_for_status()?;
    ensure!(
        response.status().is_success(),
        "Unexpected REST status {}",
        response.status()
    );
    ensure!(
        response
            .content_length()
            .is_none_or(|n| n <= 8 * 1024 * 1024),
        "REST response exceeds 8 MiB"
    );
    let mut bytes = Vec::new();
    response.take(8 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= 8 * 1024 * 1024,
        "REST response exceeds 8 MiB"
    );
    let value: Value = serde_json::from_slice(&bytes)?;
    ensure!(
        value.is_object() && value["meta"].is_object(),
        "Unsupported diagnostic payload (meta unavailable)"
    );
    Ok(value)
}

pub(super) fn rest_worker(shared: Shared, cancel: Arc<AtomicBool>, port: u16) {
    let client = match http::blocking::Client::builder()
        .no_proxy()
        .redirect(http::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(1))
        .timeout(Duration::from_secs(3))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            update(&shared, |s| {
                s.sources[1] = Source::new("Unavailable", error.to_string())
            });
            return;
        }
    };
    let mut last_publish = None;
    let mut last_sim = None;
    let mut changed = Instant::now();
    for _ in 0..172800 {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let result = fetch(&client, port);
        update(&shared, |s| match result {
            Ok(data) => {
                let publish = data["meta"]["publish_seq"].as_u64();
                let sim = data["meta"]["sim_time_ns"].as_u64();
                if publish != last_publish {
                    changed = Instant::now();
                }
                if sim.zip(last_sim).is_some_and(|(new, old)| new < old) {
                    s.notice("REST simulation time moved backwards: possible world/session switch. REST is not bound to the selected PID or save.");
                }
                last_publish = publish;
                last_sim = sim;
                let stale = data["meta"]["age_ms"].as_u64().is_some_and(|n| n > 5000)
                    || changed.elapsed() > Duration::from_secs(5);
                let state = if publish.is_none() || data["meta"]["age_ms"].as_u64().is_none() {
                    "Freshness unknown"
                } else if stale {
                    "Stale"
                } else {
                    "Connected"
                };
                s.sources[1] = Source::new(
                    state,
                    format!(
                        "Loopback port {port}; PID/save association unconfirmed. age_ms={} · publish_seq={}",
                        data["meta"]["age_ms"], data["meta"]["publish_seq"]
                    ),
                );
                s.findings = analyze::live(&data);
                s.rest = data;
            }
            Err(error) => {
                s.sources[1] = Source::new(
                    "Disconnected",
                    format!("{error:#}. Enable the game's read-only HTTP API and verify the port."),
                )
            }
        });
        if !wait(&cancel, Duration::from_secs(1)) {
            return;
        }
    }
    update(&shared, |s| {
        s.sources[1] = Source::new(
            "Disconnected",
            "Polling limit reached; reconnect to continue",
        )
    });
}

#[derive(Default)]
struct Follower {
    identity: Option<(u32, u32, u32)>,
    offset: u64,
    pending: Vec<u8>,
    sequence: u64,
    epoch: u64,
    anchor: Vec<u8>,
    skip_fragment: bool,
}

fn file_identity(file: &File) -> Result<(u32, u32, u32)> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: valid read-only file handle and exclusive correctly sized output record.
    ensure!(
        unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } != 0,
        "Cannot identify game log"
    );
    Ok((
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
    ))
}

impl Follower {
    fn poll(&mut self, path: &Path) -> Result<(Vec<Line>, Option<String>)> {
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1 | 2 | 4)
            .open(path)?;
        let identity = file_identity(&file)?;
        let length = file.metadata()?.len();
        let mut notice = None;
        let mut overwritten = false;
        if self.identity == Some(identity) && !self.anchor.is_empty() && length >= self.offset {
            file.seek(SeekFrom::Start(
                self.offset.saturating_sub(self.anchor.len() as u64),
            ))?;
            let mut observed = vec![0; self.anchor.len()];
            overwritten = file.read_exact(&mut observed).is_err() || observed != self.anchor;
        }
        if self.identity != Some(identity) || length < self.offset || overwritten {
            self.offset = length.saturating_sub(256 * 1024);
            self.pending.clear();
            self.anchor.clear();
            self.skip_fragment = self.offset > 0;
            self.epoch += 1;
            notice = Some(format!(
                "Game log opened/rotated/truncated (epoch {}); initial tail limited to 256 KiB",
                self.epoch
            ));
            self.identity = Some(identity);
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut chunk = Vec::new();
        std::io::Read::by_ref(&mut file)
            .take(64 * 1024)
            .read_to_end(&mut chunk)?;
        self.offset += chunk.len() as u64;
        if self.offset > 0 {
            let length = 32u64.min(self.offset) as usize;
            file.seek(SeekFrom::Start(self.offset - length as u64))?;
            self.anchor = vec![0; length];
            file.read_exact(&mut self.anchor)?;
        }
        self.pending.extend(chunk);
        let mut rows = Vec::new();
        let mut consumed = 0;
        for (index, byte) in self.pending.iter().enumerate().take(128 * 1024) {
            if *byte != b'\n' {
                continue;
            }
            if self.skip_fragment {
                self.skip_fragment = false;
                consumed = index + 1;
                continue;
            }
            let text = String::from_utf8_lossy(&self.pending[consumed..index])
                .trim_end_matches('\r')
                .to_owned();
            self.sequence += 1;
            rows.push(Line {
                session: format!("game-log:{}", self.epoch),
                received: now(),
                record: memory::Record {
                    mod_id: String::new(),
                    source: "game-file".into(),
                    level: "unclassified".into(),
                    text,
                    seq: self.sequence,
                    quantum: 0,
                },
            });
            consumed = index + 1;
        }
        self.pending.drain(..consumed);
        if self.pending.len() > 65536 {
            self.pending.clear();
            notice = Some("Game log line exceeded 64 KiB; incomplete line discarded (gap)".into());
        }
        Ok((rows, notice))
    }
}

pub(super) fn file_worker(shared: Shared, cancel: Arc<AtomicBool>, path: PathBuf) {
    let mut follower = Follower::default();
    for _ in 0..172800 {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let result = follower.poll(&path);
        update(&shared, |s| match result {
            Ok((rows, notice)) => {
                s.sources[2] = Source::new(
                    "Following",
                    "Shared game/frontend file; stdout may be buffered; not a script ModLog source",
                );
                if let Some(notice) = notice {
                    s.notice(notice);
                }
                for row in rows {
                    s.push(row);
                }
            }
            Err(error) => s.sources[2] = Source::new("Unavailable", format!("Game log: {error:#}")),
        });
        if !wait(&cancel, Duration::from_millis(750)) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follower_preserves_repeats_partial_utf8_and_truncation() {
        let path = std::env::temp_dir().join(format!("noryx-log-{}.txt", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"repeat\nrepeat\npart").unwrap();
        let mut follower = Follower::default();
        let (rows, _) = follower.poll(&path).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].record.text, rows[1].record.text);
        use std::io::Write;
        let mut writer = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        writer.write_all(b"ial\n").unwrap();
        assert_eq!(follower.poll(&path).unwrap().0[0].record.text, "partial");
        writer.write_all(&[0xE2]).unwrap();
        assert!(follower.poll(&path).unwrap().0.is_empty());
        writer.write_all(&[0x82, 0xAC, b'\n']).unwrap();
        assert_eq!(follower.poll(&path).unwrap().0[0].record.text, "€");
        drop(writer);
        std::fs::write(&path, b"new\n").unwrap();
        assert_eq!(follower.poll(&path).unwrap().0[0].record.text, "new");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn rest_adapter_never_follows_redirects_and_rejects_bad_payloads() {
        use std::{io::Write, net::TcpListener};
        for (status, body) in [
            ("302 Found", "{\"meta\":{}}"),
            ("200 OK", "{}"),
            ("200 OK", "{\"meta\":{\"age_ms\":1,\"publish_seq\":2}}"),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = [0; 4096];
                let read = socket.read(&mut request).unwrap();
                assert!(
                    String::from_utf8_lossy(&request[..read])
                        .starts_with("GET /api/v1/diagnostics ")
                );
                write!(socket, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nLocation: http://192.0.2.1/forbidden\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            });
            let client = http::blocking::Client::builder()
                .no_proxy()
                .redirect(http::redirect::Policy::none())
                .timeout(Duration::from_secs(3))
                .build()
                .unwrap();
            assert_eq!(
                fetch(&client, port).is_ok(),
                status == "200 OK" && body.contains("publish_seq")
            );
            server.join().unwrap();
        }
    }

    #[test]
    fn cancellation_does_not_wait_for_the_poll_interval() {
        let cancelled = AtomicBool::new(true);
        let before = Instant::now();
        assert!(!wait(&cancelled, Duration::from_secs(3)));
        assert!(before.elapsed() < Duration::from_millis(100));
    }
}
