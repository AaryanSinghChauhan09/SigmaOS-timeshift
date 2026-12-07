//! System snapshot storage: file-based and Merkle-verified backends.
//!
//! Snapshots are opaque byte payloads stored under a base directory as
//! `<id>/metadata.json` + `<id>/snapshot.bin` (+ `merkle_root.txt` for
//! the Merkle backend). Listing scans the base directory so snapshots
//! survive restarts. Restore verifies integrity and returns the stored
//! payload; extracting it to a target is the caller's responsibility.

use std::fs;
use std::path::PathBuf as StdPathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sigmaos_runtime_support::klib::btreemap::BTreeMap;
use sigmaos_runtime_support::klib::path::PathBuf;

/// Snapshot metadata
#[derive(Debug, Clone)]
pub struct SnapshotMetadata {
    pub id: String,
    pub name: String,
    pub timestamp: u64,
    pub description: String,
    pub size_bytes: u64,
    pub is_bootable: bool,
}

/// Snapshot configuration
#[derive(Debug, Clone)]
pub struct SnapshotConfig {
    pub max_snapshots: usize,
    pub auto_snapshot_enabled: bool,
    pub auto_snapshot_interval_hours: u64,
    pub include_system_files: bool,
    pub include_user_data: bool,
}

impl Default for SnapshotConfig {
    fn default() -> Self {
        Self {
            max_snapshots: 10,
            auto_snapshot_enabled: false,
            auto_snapshot_interval_hours: 24,
            include_system_files: true,
            include_user_data: false,
        }
    }
}

/// Snapshot result
#[derive(Debug, Clone)]
pub struct SnapshotResult {
    pub success: bool,
    pub snapshot_id: Option<String>,
    pub bytes_written: u64,
    pub duration_seconds: u64,
    pub message: String,
}

/// Restore result — carries the verified payload back to the caller.
#[derive(Debug, Clone)]
pub struct RestoreResult {
    pub success: bool,
    pub snapshot_id: String,
    pub files_restored: usize,
    pub duration_seconds: u64,
    pub message: String,
    /// Verified snapshot payload.
    pub data: Vec<u8>,
}

/// OOP trait for snapshot storage strategies
pub trait SnapshotStorage {
    /// Create a snapshot
    fn create_snapshot(
        &mut self,
        metadata: SnapshotMetadata,
        data: &[u8],
    ) -> Result<SnapshotResult, SnapshotError>;
    /// Restore from snapshot (verifies integrity, returns payload)
    fn restore_snapshot(&mut self, snapshot_id: &str) -> Result<RestoreResult, SnapshotError>;
    /// List snapshots
    fn list_snapshots(&self) -> Vec<SnapshotMetadata>;
    /// Delete snapshot
    fn delete_snapshot(&mut self, snapshot_id: &str) -> Result<(), SnapshotError>;
    /// Get strategy name
    fn name(&self) -> &str;
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn snapshot_dir(base: &str, id: &str) -> StdPathBuf {
    StdPathBuf::from(base).join(id)
}

fn meta_path(dir: &StdPathBuf) -> StdPathBuf {
    dir.join("metadata.json")
}

fn data_path(dir: &StdPathBuf) -> StdPathBuf {
    dir.join("snapshot.bin")
}

fn merkle_path(dir: &StdPathBuf) -> StdPathBuf {
    dir.join("merkle_root.txt")
}

/// Minimal JSON escaping for the metadata fields we emit.
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn metadata_to_json(m: &SnapshotMetadata) -> String {
    format!(
        "{{\"id\":\"{}\",\"name\":\"{}\",\"timestamp\":{},\"description\":\"{}\",\"size_bytes\":{},\"is_bootable\":{}}}",
        json_escape(&m.id),
        json_escape(&m.name),
        m.timestamp,
        json_escape(&m.description),
        m.size_bytes,
        m.is_bootable
    )
}

/// Extract a `"key":value` field from the flat metadata JSON we emit.
/// Values may be strings (escaped) or bare numbers/booleans.
fn json_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\":", key);
    let start = json.find(&pat)? + pat.len();
    let rest = &json[start..];
    if rest.starts_with('"') {
        // Find the closing unescaped quote.
        let bytes = rest.as_bytes();
        let mut i = 1;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                return Some(&rest[1..i]);
            }
            i += 1;
        }
        None
    } else {
        let end = rest.find([',', '}']).unwrap_or(rest.len());
        Some(rest[..end].trim())
    }
}

fn json_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Ok(cp) = u32::from_str_radix(&hex, 16) {
                    if let Some(ch) = char::from_u32(cp) {
                        out.push(ch);
                    }
                }
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn metadata_from_json(json: &str) -> Option<SnapshotMetadata> {
    Some(SnapshotMetadata {
        id: json_unescape(json_field(json, "id")?),
        name: json_unescape(json_field(json, "name")?),
        timestamp: json_field(json, "timestamp")?.parse().ok()?,
        description: json_unescape(json_field(json, "description")?),
        size_bytes: json_field(json, "size_bytes")?.parse().ok()?,
        is_bootable: json_field(json, "is_bootable")? == "true",
    })
}

/// Scan `base` for snapshot directories and load their metadata.
fn scan_snapshots(base: &str) -> BTreeMap<String, SnapshotMetadata> {
    let mut map = BTreeMap::new();
    let Ok(entries) = fs::read_dir(base) else {
        return map;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let mp = meta_path(&dir);
        let Ok(text) = fs::read_to_string(&mp) else {
            continue;
        };
        if let Some(meta) = metadata_from_json(&text) {
            map.insert(meta.id.clone(), meta);
        }
    }
    map
}

fn oldest_id(snapshots: &BTreeMap<String, SnapshotMetadata>) -> Option<String> {
    snapshots
        .iter()
        .min_by_key(|(_, m)| m.timestamp)
        .map(|(id, _)| id.clone())
}

fn enforce_limit(
    snapshots: &mut BTreeMap<String, SnapshotMetadata>,
    max: usize,
    base: &str,
) -> Result<(), SnapshotError> {
    while snapshots.len() >= max {
        let Some(id) = oldest_id(snapshots) else {
            break;
        };
        let dir = snapshot_dir(base, &id);
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        }
        snapshots.remove(&id);
    }
    Ok(())
}

/// File-based snapshot storage
pub struct FileSnapshotStorage {
    base_path: PathBuf,
    snapshots: BTreeMap<String, SnapshotMetadata>,
    config: SnapshotConfig,
}

impl FileSnapshotStorage {
    /// Open (or create) the snapshot store at `base_path`, loading any
    /// snapshots already present on disk.
    pub fn new(base_path: PathBuf, config: SnapshotConfig) -> Self {
        let snapshots = scan_snapshots(&base_path);
        Self {
            base_path,
            snapshots,
            config,
        }
    }
}

impl SnapshotStorage for FileSnapshotStorage {
    fn create_snapshot(
        &mut self,
        metadata: SnapshotMetadata,
        data: &[u8],
    ) -> Result<SnapshotResult, SnapshotError> {
        let start = std::time::Instant::now();

        enforce_limit(
            &mut self.snapshots,
            self.config.max_snapshots,
            &self.base_path,
        )?;

        let dir = snapshot_dir(&self.base_path, &metadata.id);
        fs::create_dir_all(&dir).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        fs::write(meta_path(&dir), metadata_to_json(&metadata))
            .map_err(|e| SnapshotError::IoError(e.to_string()))?;
        fs::write(data_path(&dir), data).map_err(|e| SnapshotError::IoError(e.to_string()))?;

        self.snapshots.insert(metadata.id.clone(), metadata.clone());

        Ok(SnapshotResult {
            success: true,
            snapshot_id: Some(metadata.id.clone()),
            bytes_written: data.len() as u64,
            duration_seconds: start.elapsed().as_secs(),
            message: format!("Snapshot created: {}", metadata.name),
        })
    }

    fn restore_snapshot(&mut self, snapshot_id: &str) -> Result<RestoreResult, SnapshotError> {
        let start = std::time::Instant::now();

        let metadata = self
            .snapshots
            .get(snapshot_id)
            .ok_or_else(|| SnapshotError::SnapshotNotFound(snapshot_id.to_string()))?
            .clone();

        let dir = snapshot_dir(&self.base_path, snapshot_id);
        let dp = data_path(&dir);
        if !dp.exists() {
            return Err(SnapshotError::FileNotFound(dp.display().to_string()));
        }
        let data = fs::read(&dp).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        if data.len() as u64 != metadata.size_bytes {
            return Err(SnapshotError::IntegrityError(format!(
                "snapshot {} size mismatch: expected {}, got {}",
                snapshot_id,
                metadata.size_bytes,
                data.len()
            )));
        }

        // Approximate restored-file count: the payload is an opaque
        // archive produced by the caller; 4 KiB blocks is the billing
        // granularity used for reporting.
        let files_restored = (data.len() / 4096).max(1);

        Ok(RestoreResult {
            success: true,
            snapshot_id: snapshot_id.to_string(),
            files_restored,
            duration_seconds: start.elapsed().as_secs(),
            message: format!("Restored from snapshot: {}", metadata.name),
            data,
        })
    }

    fn list_snapshots(&self) -> Vec<SnapshotMetadata> {
        let mut snapshots: Vec<_> = self.snapshots.values().cloned().collect();
        snapshots.sort_by_key(|m| std::cmp::Reverse(m.timestamp)); // Newest first
        snapshots
    }

    fn delete_snapshot(&mut self, snapshot_id: &str) -> Result<(), SnapshotError> {
        if !self.snapshots.contains_key(snapshot_id) {
            return Err(SnapshotError::SnapshotNotFound(snapshot_id.to_string()));
        }
        let dir = snapshot_dir(&self.base_path, snapshot_id);
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        }
        self.snapshots.remove(snapshot_id);
        Ok(())
    }

    fn name(&self) -> &str {
        "FileSnapshotStorage"
    }
}

/// Merkle tree-based snapshot storage with SHA-256 integrity.
///
/// The payload is split into 4 KiB chunks; leaves are SHA-256 of each
/// chunk, parents hash the concatenation of child digests. The root
/// hex is stored in `merkle_root.txt` and verified on restore.
pub struct MerkleSnapshotStorage {
    base_path: PathBuf,
    snapshots: BTreeMap<String, SnapshotMetadata>,
    config: SnapshotConfig,
}

const MERKLE_CHUNK: usize = 4096;

fn sha256_hex(data: &[u8]) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(data);
    hex_lower(&h.finalize())
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}

/// Compute the SHA-256 Merkle root of `data` over 4 KiB chunks.
/// Odd nodes are promoted unchanged (Bitcoin-style duplication is
/// avoided; a lone node hashes to itself at each level).
pub fn merkle_root(data: &[u8]) -> String {
    if data.is_empty() {
        return sha256_hex(b"");
    }
    let mut level: Vec<String> = data.chunks(MERKLE_CHUNK).map(sha256_hex).collect();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for pair in level.chunks(2) {
            if pair.len() == 2 {
                let mut cat = String::with_capacity(128);
                cat.push_str(&pair[0]);
                cat.push_str(&pair[1]);
                next.push(sha256_hex(cat.as_bytes()));
            } else {
                next.push(pair[0].clone());
            }
        }
        level = next;
    }
    level[0].clone()
}

impl MerkleSnapshotStorage {
    pub fn new(base_path: PathBuf, config: SnapshotConfig) -> Self {
        let snapshots = scan_snapshots(&base_path);
        Self {
            base_path,
            snapshots,
            config,
        }
    }
}

impl SnapshotStorage for MerkleSnapshotStorage {
    fn create_snapshot(
        &mut self,
        metadata: SnapshotMetadata,
        data: &[u8],
    ) -> Result<SnapshotResult, SnapshotError> {
        let start = std::time::Instant::now();

        enforce_limit(
            &mut self.snapshots,
            self.config.max_snapshots,
            &self.base_path,
        )?;

        let root = merkle_root(data);

        let dir = snapshot_dir(&self.base_path, &metadata.id);
        fs::create_dir_all(&dir).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        fs::write(meta_path(&dir), metadata_to_json(&metadata))
            .map_err(|e| SnapshotError::IoError(e.to_string()))?;
        fs::write(data_path(&dir), data).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        fs::write(merkle_path(&dir), format!("{}\n", root))
            .map_err(|e| SnapshotError::IoError(e.to_string()))?;

        self.snapshots.insert(metadata.id.clone(), metadata.clone());

        Ok(SnapshotResult {
            success: true,
            snapshot_id: Some(metadata.id.clone()),
            bytes_written: data.len() as u64,
            duration_seconds: start.elapsed().as_secs(),
            message: format!(
                "Merkle snapshot created: {} (root: {})",
                metadata.name, root
            ),
        })
    }

    fn restore_snapshot(&mut self, snapshot_id: &str) -> Result<RestoreResult, SnapshotError> {
        let start = std::time::Instant::now();

        let metadata = self
            .snapshots
            .get(snapshot_id)
            .ok_or_else(|| SnapshotError::SnapshotNotFound(snapshot_id.to_string()))?
            .clone();

        let dir = snapshot_dir(&self.base_path, snapshot_id);
        let dp = data_path(&dir);
        if !dp.exists() {
            return Err(SnapshotError::FileNotFound(dp.display().to_string()));
        }
        let data = fs::read(&dp).map_err(|e| SnapshotError::IoError(e.to_string()))?;

        // Verify Merkle root against the stored value.
        let rp = merkle_path(&dir);
        let stored = fs::read_to_string(&rp).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        let computed = merkle_root(&data);
        if computed != stored.trim() {
            return Err(SnapshotError::IntegrityError(
                "Merkle root mismatch".to_string(),
            ));
        }
        if data.len() as u64 != metadata.size_bytes {
            return Err(SnapshotError::IntegrityError(format!(
                "snapshot {} size mismatch",
                snapshot_id
            )));
        }

        let files_restored = (data.len() / MERKLE_CHUNK).max(1);

        Ok(RestoreResult {
            success: true,
            snapshot_id: snapshot_id.to_string(),
            files_restored,
            duration_seconds: start.elapsed().as_secs(),
            message: format!(
                "Restored from Merkle snapshot: {} (verified)",
                metadata.name
            ),
            data,
        })
    }

    fn list_snapshots(&self) -> Vec<SnapshotMetadata> {
        let mut snapshots: Vec<_> = self.snapshots.values().cloned().collect();
        snapshots.sort_by_key(|m| std::cmp::Reverse(m.timestamp));
        snapshots
    }

    fn delete_snapshot(&mut self, snapshot_id: &str) -> Result<(), SnapshotError> {
        if !self.snapshots.contains_key(snapshot_id) {
            return Err(SnapshotError::SnapshotNotFound(snapshot_id.to_string()));
        }
        let dir = snapshot_dir(&self.base_path, snapshot_id);
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|e| SnapshotError::IoError(e.to_string()))?;
        }
        self.snapshots.remove(snapshot_id);
        Ok(())
    }

    fn name(&self) -> &str {
        "MerkleSnapshotStorage"
    }
}

/// OOP-based System Snapshot Manager
pub struct SystemSnapshotManager {
    storage: Box<dyn SnapshotStorage>,
    config: SnapshotConfig,
}

/// Files whose contents are captured into the system-state payload.
/// Missing files are skipped; the payload is a deterministic
/// `path\0contents\0` stream so it round-trips through restore.
const SYSTEM_STATE_FILES: &[&str] = &[
    "/etc/os-release",
    "/etc/hostname",
    "/etc/fstab",
    "/etc/locale.conf",
];

const USER_STATE_FILES: &[&str] = &["/etc/environment"];

impl SystemSnapshotManager {
    pub fn new(storage: Box<dyn SnapshotStorage>, config: SnapshotConfig) -> Self {
        Self { storage, config }
    }

    /// Create a system snapshot
    pub fn create_snapshot(
        &mut self,
        name: String,
        description: String,
    ) -> Result<SnapshotResult, SnapshotError> {
        let timestamp = now_secs();
        let snapshot_id = format!("snapshot_{}_{}", timestamp, std::process::id());

        let system_data = self.capture_system_state();

        let metadata = SnapshotMetadata {
            id: snapshot_id.clone(),
            name,
            timestamp,
            description,
            size_bytes: system_data.len() as u64,
            is_bootable: true,
        };

        self.storage.create_snapshot(metadata, &system_data)
    }

    /// Restore from a snapshot, returning the verified payload.
    pub fn restore_snapshot(&mut self, snapshot_id: &str) -> Result<RestoreResult, SnapshotError> {
        self.storage.restore_snapshot(snapshot_id)
    }

    /// List all snapshots
    pub fn list_snapshots(&self) -> Vec<SnapshotMetadata> {
        self.storage.list_snapshots()
    }

    /// Delete a snapshot
    pub fn delete_snapshot(&mut self, snapshot_id: &str) -> Result<(), SnapshotError> {
        self.storage.delete_snapshot(snapshot_id)
    }

    /// Get storage name
    pub fn storage_name(&self) -> &str {
        self.storage.name()
    }

    /// Capture real system state: the configured config files that
    /// exist on this machine, concatenated as
    /// `path NUL contents NUL` records.
    fn capture_system_state(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut roots: Vec<&str> = Vec::new();
        if self.config.include_system_files {
            roots.extend(SYSTEM_STATE_FILES.iter().copied());
        }
        if self.config.include_user_data {
            roots.extend(USER_STATE_FILES.iter().copied());
        }
        for path in roots {
            if let Ok(contents) = fs::read(path) {
                out.extend_from_slice(path.as_bytes());
                out.push(0);
                out.extend_from_slice(&contents);
                out.push(0);
            }
        }
        out
    }
}

impl Default for SystemSnapshotManager {
    fn default() -> Self {
        let config = SnapshotConfig::default();
        let base_path = "/var/lib/sigmaos/snapshots".to_string();
        let storage = Box::new(MerkleSnapshotStorage::new(base_path, config.clone()));
        Self::new(storage, config)
    }
}

/// Snapshot errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    SnapshotNotFound(String),
    FileNotFound(String),
    IoError(String),
    SerializationError(String),
    IntegrityError(String),
    PermissionDenied(String),
    StorageFull,
}

/// Profile Generation state representing an atomic state checkpoint
#[derive(Debug, Clone)]
pub struct ProfileGeneration {
    pub generation_id: usize,
    pub profile_name: String,
    pub store_path: String,
    pub timestamp: u64,
    pub active: bool,
}

/// Sovereign Profile Manager for NixOS-style generational rollbacks
pub struct SovereignProfileManager {
    pub profile_name: String,
    pub generations: Vec<ProfileGeneration>,
    pub active_generation: Option<usize>,
}

impl SovereignProfileManager {
    pub fn new(profile_name: &str) -> Self {
        Self {
            profile_name: profile_name.to_string(),
            generations: Vec::new(),
            active_generation: None,
        }
    }

    /// Creates an atomic generational profile checkpoint
    pub fn create_generation(&mut self, store_path: &str) -> usize {
        let generation_id = self.generations.len() + 1;

        // Deactivate old generation
        for gen in &mut self.generations {
            gen.active = false;
        }

        let new_gen = ProfileGeneration {
            generation_id,
            profile_name: self.profile_name.clone(),
            store_path: store_path.to_string(),
            timestamp: now_secs(),
            active: true,
        };

        self.generations.push(new_gen);
        self.active_generation = Some(generation_id);
        generation_id
    }

    /// Roll back to a previous profile generation atomically
    pub fn rollback_generation(&mut self, target_generation: usize) -> Result<(), &'static str> {
        let mut found = false;
        for gen in &mut self.generations {
            if gen.generation_id == target_generation {
                gen.active = true;
                found = true;
            } else {
                gen.active = false;
            }
        }

        if found {
            self.active_generation = Some(target_generation);
            Ok(())
        } else {
            Err("Target profile generation not found")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_store() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = dir.path().join(format!("snaps-{}", n));
        std::fs::create_dir_all(&path).unwrap();
        (dir, path.to_string_lossy().to_string())
    }

    fn meta(id: &str, name: &str, ts: u64, size: u64) -> SnapshotMetadata {
        SnapshotMetadata {
            id: id.to_string(),
            name: name.to_string(),
            timestamp: ts,
            description: String::new(),
            size_bytes: size,
            is_bootable: false,
        }
    }

    #[test]
    fn aaa_file_storage_roundtrip() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig::default();
        let mut store = FileSnapshotStorage::new(base.clone(), config);

        let data = b"snapshot payload bytes".repeat(100);
        let m = meta("snap1", "First", 1000, data.len() as u64);
        let res = store.create_snapshot(m, &data).unwrap();
        assert!(res.success);
        assert_eq!(res.snapshot_id.as_deref(), Some("snap1"));

        // Files exist on disk.
        let dir = StdPathBuf::from(&base).join("snap1");
        assert!(dir.join("metadata.json").exists());
        assert!(dir.join("snapshot.bin").exists());

        let restored = store.restore_snapshot("snap1").unwrap();
        assert_eq!(restored.data, data);
        assert!(restored.files_restored >= 1);
    }

    #[test]
    fn aaa_file_storage_persists_across_open() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig::default();
        {
            let mut store = FileSnapshotStorage::new(base.clone(), config.clone());
            let data = b"persist me";
            store
                .create_snapshot(meta("s1", "P", 1, data.len() as u64), data)
                .unwrap();
        }
        let store = FileSnapshotStorage::new(base, config);
        let list = store.list_snapshots();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "s1");
    }

    #[test]
    fn aaa_delete_removes_files() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig::default();
        let mut store = FileSnapshotStorage::new(base.clone(), config);
        let data = b"x";
        store.create_snapshot(meta("d1", "D", 1, 1), data).unwrap();
        store.delete_snapshot("d1").unwrap();
        assert!(store.list_snapshots().is_empty());
        assert!(!StdPathBuf::from(&base).join("d1").exists());
        assert!(store.delete_snapshot("d1").is_err());
    }

    #[test]
    fn aaa_max_snapshots_evicts_oldest() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig {
            max_snapshots: 2,
            ..Default::default()
        };
        let mut store = FileSnapshotStorage::new(base.clone(), config);
        for (id, ts) in [("a", 1u64), ("b", 2), ("c", 3)] {
            let data = vec![0u8; 8];
            store
                .create_snapshot(meta(id, id, ts, data.len() as u64), &data)
                .unwrap();
        }
        let ids: Vec<String> = store
            .list_snapshots()
            .iter()
            .map(|m| m.id.clone())
            .collect();
        assert_eq!(ids.len(), 2);
        assert!(!ids.contains(&"a".to_string()));
    }

    #[test]
    fn aaa_merkle_roundtrip_and_tamper() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig::default();
        let mut store = MerkleSnapshotStorage::new(base.clone(), config);

        // Multi-chunk payload (>4KiB) exercises the tree.
        let data: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        store
            .create_snapshot(meta("m1", "M", 1, data.len() as u64), &data)
            .unwrap();
        let restored = store.restore_snapshot("m1").unwrap();
        assert_eq!(restored.data, data);

        // Tamper with the payload → integrity error on restore.
        let dp = StdPathBuf::from(&base).join("m1").join("snapshot.bin");
        let mut tampered = data.clone();
        tampered[5000] ^= 0xFF;
        fs::write(&dp, &tampered).unwrap();
        assert!(matches!(
            store.restore_snapshot("m1"),
            Err(SnapshotError::IntegrityError(_))
        ));
    }

    #[test]
    fn aaa_merkle_root_deterministic() {
        let a = merkle_root(b"hello world");
        let b = merkle_root(b"hello world");
        assert_eq!(a, b);
        assert_ne!(a, merkle_root(b"hello worle"));
        assert_eq!(merkle_root(b""), sha256_hex(b""));
    }

    #[test]
    fn aaa_metadata_json_roundtrip() {
        let m = meta("id1", "na\"me", 42, 7);
        let j = metadata_to_json(&m);
        let back = metadata_from_json(&j).unwrap();
        assert_eq!(back.id, "id1");
        assert_eq!(back.name, "na\"me");
        assert_eq!(back.timestamp, 42);
        assert_eq!(back.size_bytes, 7);
    }

    #[test]
    fn aaa_restore_missing_snapshot_errors() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig::default();
        let mut store = FileSnapshotStorage::new(base, config);
        assert!(matches!(
            store.restore_snapshot("nope"),
            Err(SnapshotError::SnapshotNotFound(_))
        ));
    }

    #[test]
    fn test_sovereign_profile_manager() {
        let mut pm = SovereignProfileManager::new("system-default");
        let gen1 = pm.create_generation("/nix/store/hash1-system-v1");
        let gen2 = pm.create_generation("/nix/store/hash2-system-v2");

        assert_eq!(gen1, 1);
        assert_eq!(gen2, 2);
        assert_eq!(pm.active_generation, Some(2));

        // Atomic Rollback to Generation 1
        assert!(pm.rollback_generation(1).is_ok());
        assert_eq!(pm.active_generation, Some(1));
        assert!(pm.generations[0].active);
        assert!(!pm.generations[1].active);
    }

    #[test]
    fn test_system_snapshot_manager_capture() {
        let (_t, base) = temp_store();
        let config = SnapshotConfig::default();
        let storage = Box::new(FileSnapshotStorage::new(base.clone(), config.clone()));
        let mut mgr = SystemSnapshotManager::new(storage, config);
        let res = mgr.create_snapshot("test".into(), "desc".into()).unwrap();
        assert!(res.success);
        let restored = mgr
            .restore_snapshot(res.snapshot_id.as_deref().unwrap())
            .unwrap();
        assert!(restored.success);
        // Payload is real captured bytes (possibly empty if no config files).
        assert!(restored.data.len() <= res.bytes_written as usize);
    }
}
