//! Read-only, hash-gated adapter for the observed 0.1.87 x64 Developer ModLog layout.
//! No addresses or unstructured memory are exported. Discovery is bounded and not a poll.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{Diagnostics::Debug::ReadProcessMemory, Memory::*, Threading::*},
};

pub const PROFILE_HASH: &str =
    "sha256:67e8ca339b6707b4228fa36eb89234e1ca6348d02524343246410509c3b213f1";
const STRIDE: usize = 112;
const CHUNK: usize = 1024 * 1024;
const MAX_SCAN: usize = 512 * CHUNK;
const MAX_RINGS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub mod_id: String,
    pub source: String,
    pub level: String,
    pub text: String,
    pub seq: u64,
    pub quantum: u64,
}

pub struct Reader(HANDLE);
impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: exactly one owner closes the query/read handle.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[derive(Clone)]
pub struct Ring {
    address: usize,
    header: Vec<u8>,
    pub rows: Vec<Record>,
    pub confirmed: bool,
}

pub struct Scan {
    pub rings: Vec<Ring>,
    pub bytes: usize,
    pub complete: bool,
    pub elapsed_ms: u128,
}

fn word(bytes: &[u8], index: usize) -> Option<usize> {
    let start = index.checked_mul(8)?;
    usize::try_from(u64::from_le_bytes(
        bytes.get(start..start.checked_add(8)?)?.try_into().ok()?,
    ))
    .ok()
}

fn shape(header: &[u8]) -> Option<(usize, usize, usize, usize)> {
    let (cap, pointer, head, len) = (
        word(header, 0)?,
        word(header, 1)?,
        word(header, 2)?,
        word(header, 3)?,
    );
    if cap != 256
        || pointer < 65536
        || !pointer.is_multiple_of(8)
        || head >= cap
        || len == 0
        || len > cap
    {
        return None;
    }
    pointer.checked_add(cap.checked_mul(STRIDE)?)?;
    Some((cap, pointer, head, len))
}

impl Reader {
    /// Caller verifies executable hash and process creation time before using this handle.
    pub fn open(pid: u32) -> Result<Self> {
        ensure!(
            usize::BITS == 64 && pid != 0,
            "Reader requires a nonzero x64 process"
        );
        // SAFETY: OS validates PID; deliberately no write/operation/thread/debug rights.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid) };
        ensure!(
            !handle.is_null(),
            "Read-only process access: {}",
            std::io::Error::last_os_error()
        );
        Ok(Self(handle))
    }

    pub fn creation_time(&self) -> Result<u64> {
        let mut times = [windows_sys::Win32::Foundation::FILETIME::default(); 4];
        // SAFETY: four distinct properly sized output records.
        let ok = unsafe {
            GetProcessTimes(
                self.0,
                &mut times[0],
                &mut times[1],
                &mut times[2],
                &mut times[3],
            )
        };
        ensure!(ok != 0, "Cannot verify process start time");
        Ok(((times[0].dwHighDateTime as u64) << 32) | times[0].dwLowDateTime as u64)
    }

    fn read(&self, address: usize, length: usize) -> Option<Vec<u8>> {
        if address < 65536 || length == 0 || length > CHUNK || address.checked_add(length).is_none()
        {
            return None;
        }
        let mut bytes = vec![0; length];
        let mut actual = 0;
        // SAFETY: OS reads remote bytes into a local allocation of the specified size.
        let ok = unsafe {
            ReadProcessMemory(
                self.0,
                address as _,
                bytes.as_mut_ptr().cast(),
                length,
                &mut actual,
            )
        };
        (ok != 0 && actual == length).then_some(bytes)
    }

    fn string(
        &self,
        record: &[u8],
        offset: usize,
        maximum: usize,
        allow_empty: bool,
    ) -> Option<String> {
        let (cap, ptr, len) = (
            word(record, offset)?,
            word(record, offset + 1)?,
            word(record, offset + 2)?,
        );
        if len > maximum || cap < len || cap > CHUNK || (!allow_empty && len == 0) {
            return None;
        }
        if len == 0 {
            return Some(String::new());
        }
        String::from_utf8(self.read(ptr, len)?).ok()
    }

    fn record(&self, bytes: &[u8]) -> Option<Record> {
        let row = Record {
            mod_id: self.string(bytes, 0, 256, false)?,
            source: self.string(bytes, 3, 8, false)?,
            level: self.string(bytes, 6, 8, false)?,
            text: self.string(bytes, 9, 512, true)?,
            seq: word(bytes, 12)? as u64,
            quantum: word(bytes, 13)? as u64,
        };
        if row.seq == 0
            || !row
                .mod_id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            || !matches!(row.source.as_str(), "host" | "guest")
            || !matches!(row.level.as_str(), "debug" | "info" | "warn" | "error")
        {
            return None;
        }
        Some(row)
    }

    /// Double reads include strings, the entire ring buffer and owner metadata.
    /// Racing or ambiguous data is discarded; the target is never suspended.
    pub fn snapshot(&self, address: usize) -> Option<Ring> {
        for _ in 0..3 {
            let header = self.read(address, 32)?;
            let (cap, ptr, head, len) = shape(&header)?;
            let bytes = self.read(ptr, cap * STRIDE)?;
            let mut rows = Vec::with_capacity(len);
            for index in 0..len {
                let slot = (head + index) % cap * STRIDE;
                let Some(row) = self.record(bytes.get(slot..slot + STRIDE)?) else {
                    break;
                };
                if rows
                    .last()
                    .is_some_and(|last: &Record| last.mod_id != row.mod_id || last.seq >= row.seq)
                {
                    break;
                }
                rows.push(row);
            }
            if rows.len() != len {
                continue;
            }
            let mut stable = self.read(ptr, cap * STRIDE).as_ref() == Some(&bytes);
            for (index, row) in rows.iter().enumerate() {
                let slot = (head + index) % cap * STRIDE;
                stable &= self.record(&bytes[slot..slot + STRIDE]).as_ref() == Some(row);
                if !stable {
                    break;
                }
            }
            if stable && self.read(address, 32).as_ref() == Some(&header) {
                return Some(Ring {
                    address,
                    header,
                    rows,
                    confirmed: false,
                });
            }
        }
        None
    }

    pub fn discover(&self, cancel: &AtomicBool) -> Scan {
        let started = Instant::now();
        let mut result = Scan {
            rings: Vec::new(),
            bytes: 0,
            complete: true,
            elapsed_ms: 0,
        };
        let mut address = 0usize;
        for region_index in 0..32768 {
            if cancel.load(Ordering::Relaxed) || started.elapsed() > Duration::from_secs(8) {
                result.complete = false;
                break;
            }
            let mut region = MEMORY_BASIC_INFORMATION::default();
            // SAFETY: a correctly typed output record; query never writes to the target.
            let size = unsafe {
                VirtualQueryEx(
                    self.0,
                    address as _,
                    &mut region,
                    std::mem::size_of_val(&region),
                )
            };
            if size == 0 {
                break;
            }
            if size != std::mem::size_of_val(&region) || region.RegionSize == 0 {
                result.complete = false;
                break;
            }
            if region.State == MEM_COMMIT
                && region.Type == MEM_PRIVATE
                && region.Protect & (PAGE_GUARD | PAGE_NOACCESS) == 0
                && region.Protect & 0xEE != 0
            {
                self.scan_region(
                    region.BaseAddress as usize,
                    region.RegionSize,
                    &mut result,
                    cancel,
                    started,
                );
            }
            if !result.complete {
                break;
            }
            let Some(next) = (region.BaseAddress as usize).checked_add(region.RegionSize) else {
                result.complete = false;
                break;
            };
            if next <= address {
                result.complete = false;
                break;
            }
            address = next;
            if region_index == 32767 {
                result.complete = false;
            }
        }
        result.elapsed_ms = started.elapsed().as_millis();
        result
    }

    fn scan_region(
        &self,
        base: usize,
        length: usize,
        result: &mut Scan,
        cancel: &AtomicBool,
        started: Instant,
    ) {
        // 32-byte overlap includes a header straddling a chunk boundary, aligned to 8 bytes.
        for offset in (0..length.min(MAX_SCAN)).step_by(CHUNK - 32) {
            if result.bytes >= MAX_SCAN
                || result.rings.len() >= MAX_RINGS
                || cancel.load(Ordering::Relaxed)
                || started.elapsed() > Duration::from_secs(8)
            {
                result.complete = false;
                return;
            }
            let size = CHUNK.min(length - offset).min(MAX_SCAN - result.bytes);
            result.bytes += size;
            let Some(bytes) = self.read(base + offset, size) else {
                result.complete = false;
                continue;
            };
            for at in (0..bytes.len().saturating_sub(31)).step_by(8) {
                if shape(&bytes[at..at + 32]).is_some()
                    && let Some(ring) = self.snapshot(base + offset + at)
                    && !result.rings.iter().any(|r| r.address == ring.address)
                {
                    result.rings.push(ring);
                    if result.rings.len() >= MAX_RINGS {
                        result.complete = false;
                        return;
                    }
                }
            }
        }
        if length > MAX_SCAN {
            result.complete = false;
        }
    }

    /// Confirms ownership only after metadata AND sequence advance. Never selects by max seq.
    pub fn advance(&self, rings: &mut Vec<Ring>) -> (Vec<Record>, bool) {
        let mut next = Vec::new();
        let mut changed = false;
        for old in rings.iter().take(MAX_RINGS) {
            let Some(mut new) = self.snapshot(old.address) else {
                continue;
            };
            let Some((_, old_ptr, _, _)) = shape(&old.header) else {
                continue;
            };
            let Some((_, new_ptr, _, _)) = shape(&new.header) else {
                continue;
            };
            let same = old_ptr == new_ptr && old.rows[0].mod_id == new.rows[0].mod_id;
            let tail_advanced = new.rows.last().map(|r| r.seq) > old.rows.last().map(|r| r.seq);
            let monotonic = new.rows.last().map(|r| r.seq) >= old.rows.last().map(|r| r.seq);
            new.confirmed =
                same && monotonic && (old.confirmed || (tail_advanced && old.header != new.header));
            changed |= new.confirmed && !old.confirmed;
            next.push(new);
        }
        let mut counts = BTreeMap::<String, usize>::new();
        for ring in &next {
            if ring.confirmed {
                *counts.entry(ring.rows[0].mod_id.clone()).or_default() += 1;
            }
        }
        let mut rows = Vec::new();
        for ring in &mut next {
            if counts.get(&ring.rows[0].mod_id).copied().unwrap_or(0) != 1 {
                ring.confirmed = false;
            }
            if ring.confirmed {
                rows.extend(ring.rows.iter().cloned());
            }
        }
        rows.sort_by(|a, b| a.seq.cmp(&b.seq).then(a.mod_id.cmp(&b.mod_id)));
        *rings = next;
        (rows, changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_and_overflowing_headers() {
        let header = |words: [u64; 4]| {
            words
                .into_iter()
                .flat_map(u64::to_le_bytes)
                .collect::<Vec<_>>()
        };
        assert!(shape(&header([256, 65536, 255, 256])).is_some());
        for words in [
            [0, 65536, 0, 1],
            [257, 65536, 0, 1],
            [256, 1, 0, 1],
            [256, 65536, 256, 1],
            [256, 65536, 0, 257],
            [256, u64::MAX - 7, 0, 1],
        ] {
            assert!(shape(&header(words)).is_none());
        }
    }
    #[test]
    fn stale_owner_copies_are_not_confirmed_and_wrap_uses_active_header() {
        // A modeled profile in this test process; no other process is opened.
        let reader = Reader::open(std::process::id()).unwrap();
        let (id, source, level, text) = ("test.mod", "guest", "info", "repeated text");
        let string = |v: &str| [v.len() as u64, v.as_ptr() as u64, v.len() as u64];
        let mut buffer = vec![[0u64; 14]; 256];
        for (index, record) in buffer.iter_mut().enumerate() {
            record[..3].copy_from_slice(&string(id));
            record[3..6].copy_from_slice(&string(source));
            record[6..9].copy_from_slice(&string(level));
            record[9..12].copy_from_slice(&string(text));
            record[12] = index as u64 + 1;
        }
        let mut active = [256u64, buffer.as_ptr() as u64, 0, 256];
        let stale = active;
        let mut rings = vec![
            reader.snapshot(active.as_ptr() as usize).unwrap(),
            reader.snapshot(stale.as_ptr() as usize).unwrap(),
        ];
        assert!(reader.advance(&mut rings).0.is_empty());
        buffer[0][12] = 257;
        active[2] = 1;
        let (rows, confirmed) = reader.advance(&mut rings);
        assert!(confirmed);
        assert_eq!(rows.len(), 256);
        assert_eq!(rows.first().unwrap().seq, 2);
        assert_eq!(rows.last().unwrap().seq, 257);
        assert_eq!(rings.iter().filter(|r| r.confirmed).count(), 1);
        // A sequence reset invalidates confirmation even at the same address.
        for (index, record) in buffer.iter_mut().enumerate() {
            record[12] = index as u64 + 1;
        }
        active[2] = 0;
        assert!(reader.advance(&mut rings).0.is_empty());
        std::hint::black_box(active);
    }
}
