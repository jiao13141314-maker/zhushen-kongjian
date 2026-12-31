// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 12.1 / 13 双槽持久化适配器：唯一临时文件原子写、slot_A / slot_B 轮换、
//! manifest 指向、JSON/schema/校验和验证、固定加载顺序、数据版本锁与槽位恢复。
//! 状态重建只读存档快照，绝不从事件日志反推状态。

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use maingodspace_core::model::{EventEntry, Phase, Rules, SaveSnapshot};
use maingodspace_core::schema::{validate_snapshot, world_source_path, world_source_rel};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const SAVE_SCHEMA_VERSION: u32 = 1;
pub const SLOT_A: &str = "slot_A";
pub const SLOT_B: &str = "slot_B";
pub const MANIFEST_FILE: &str = "manifest.json";
pub const PUBLIC_LOG_FILE: &str = "events.jsonl";
pub const REVIEW_LOG_FILE: &str = "review.jsonl";

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 同一进程内，自动档和两份日志是一次观测。读档、手动存档和画面投影
/// 不穿过这个写入边界。不同存档目录可以同时推进，目录释放后不保留句柄。
/// 此锁只保护文件访问，调用方不得在闭包内再次锁定该目录。
pub fn with_save_files<T>(dir: &Path, work: impl FnOnce() -> T) -> T {
    type Gate = Mutex<()>;
    static GATES: OnceLock<Mutex<BTreeMap<PathBuf, Weak<Gate>>>> = OnceLock::new();
    let gate = {
        let mut gates = GATES.get_or_init(Default::default)
            .lock().unwrap_or_else(|e| e.into_inner());
        gates.retain(|_, g| g.strong_count() > 0);
        if let Some(active) = gates.get(dir).and_then(Weak::upgrade) {
            active
        } else {
            let active = Arc::new(Mutex::new(()));
            gates.insert(dir.to_owned(), Arc::downgrade(&active));
            active
        }
    };
    let _guard = gate.lock().unwrap_or_else(|e| e.into_inner());
    work()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotMeta {
    pub save_seq: u64,
    pub sha256: String,
    pub phase: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveManifest {
    pub schema_version: u32,
    pub save_seq: u64,
    pub active_slot: String,
    pub slots: BTreeMap<String, SlotMeta>,
    pub data_version_lock: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadErrorKind {
    SchemaVersionMismatch,
    ManifestCorrupt,
    ChecksumMismatch,
    SnapshotCorrupt,
    SaveSeqMismatch,
    InvalidPhase,
    VersionLockMismatch,
    NoValidSlot,
    IoError,
}

impl LoadErrorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            LoadErrorKind::SchemaVersionMismatch => "schema_version_mismatch",
            LoadErrorKind::ManifestCorrupt => "manifest_corrupt",
            LoadErrorKind::ChecksumMismatch => "checksum_mismatch",
            LoadErrorKind::SnapshotCorrupt => "snapshot_corrupt",
            LoadErrorKind::SaveSeqMismatch => "save_seq_mismatch",
            LoadErrorKind::InvalidPhase => "invalid_phase",
            LoadErrorKind::VersionLockMismatch => "version_lock_mismatch",
            LoadErrorKind::NoValidSlot => "no_valid_slot",
            LoadErrorKind::IoError => "io_error",
        }
    }
}

/// 12.1 存档损坏提示：必须指出坏在哪个文件、错误类型与可恢复槽位。
#[derive(Debug, Clone)]
pub struct LoadFailure {
    pub file: String,
    pub kind: LoadErrorKind,
    pub detail: String,
    pub recoverable_slot: Option<String>,
}

impl fmt::Display for LoadFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "存档损坏：文件={}，错误类型={}，详情={}", self.file, self.kind.as_str(), self.detail)?;
        match &self.recoverable_slot {
            Some(slot) => write!(f, "；可恢复槽位={}", slot),
            None => write!(f, "；无可用恢复槽位"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SaveReceipt {
    pub slot: String,
    pub save_seq: u64,
    pub sha256: String,
    pub manifest_path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct LoadedSave {
    pub snapshot: SaveSnapshot,
    pub manifest: SaveManifest,
    pub used_slot: String,
}

/// 13 开局锁定的数据版本与文件哈希；任何 data/ JSON 变动都会被检出，绝不静默套用新版。
pub fn data_version_lock(data_dir: &Path, world_id: &str) -> Result<Value, String> {
    let world_rel = world_source_rel(data_dir, world_id)?;
    let world_path = world_source_path(data_dir, world_id)?;
    // Lock every current roster card (1..N) rather than the old fixed three.
    let mut character_files: Vec<String> = fs::read_dir(data_dir.join("characters"))
        .map_err(|e| format!("读取角色文件夹失败：{e}"))?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.to_ascii_lowercase().ends_with(".json"))
        .collect();
    character_files.sort();
    if character_files.is_empty() {
        return Err("characters 文件夹为空，无法生成数据版本锁".into());
    }
    let mut rels = vec![
        "constants.json".to_string(),
        "rules.json".to_string(),
        world_rel.clone(),
    ];
    for name in character_files {
        rels.push(format!("characters/{name}"));
    }
    let mut hashes = BTreeMap::new();
    let mut canonical = String::new();
    for rel in rels {
        let path = data_dir.join(&rel);
        let bytes = fs::read(&path).map_err(|e| format!("版本锁缺失文件 {}：{}", path.display(), e))?;
        let hash = sha256_hex(&bytes);
        canonical.push_str(&rel);
        canonical.push(':');
        canonical.push_str(&hash);
        canonical.push('\n');
        hashes.insert(rel, hash);
    }
    let constants: Value = serde_json::from_str(
        &fs::read_to_string(data_dir.join("constants.json")).map_err(|e| e.to_string())?,
    ).map_err(|e| e.to_string())?;
    let rules: Value = serde_json::from_str(
        &fs::read_to_string(data_dir.join("rules.json")).map_err(|e| e.to_string())?,
    ).map_err(|e| e.to_string())?;
    let world: Value = serde_json::from_str(
        &fs::read_to_string(&world_path).map_err(|e| e.to_string())?,
    ).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "world_data_version": world.get("world_data_version").and_then(Value::as_str).unwrap_or(""),
        "rules_version": rules.get("rules_version").and_then(Value::as_str).unwrap_or(""),
        "constants_version": constants.get("constants_version").and_then(Value::as_str).unwrap_or(""),
        "data_hashes": hashes,
        "snapshot_hash": sha256_hex(canonical.as_bytes()),
    }))
}

fn check_version_lock(saved: &Value, current: &Value) -> Result<(), String> {
    for key in ["world_data_version", "rules_version", "constants_version", "snapshot_hash"] {
        let a = saved.get(key).and_then(Value::as_str);
        let b = current.get(key).and_then(Value::as_str);
        if a.is_some() && a != b {
            return Err(format!(
                "开局锁定的数据版本/哈希不匹配（{}：存档={:?}，当前={:?}）；请恢复 data/ 对应版本，禁止自动套用最新版",
                key, a, b
            ));
        }
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn slot_path(dir: &Path, slot: &str) -> PathBuf {
    dir.join(format!("{}.json", slot))
}

fn manifest_path(dir: &Path) -> PathBuf {
    dir.join(MANIFEST_FILE)
}

fn other_slot(slot: &str) -> String {
    if slot == SLOT_A { SLOT_B.into() } else { SLOT_A.into() }
}

/// 玩家可自选目录。没有有效的游戏清单时，不能用自动进度覆盖同名文件。
pub fn check_save_destination(dir: &Path) -> Result<(), String> {
    let manifest = read_manifest(dir).map_err(|e| e.to_string())?;
    if let Some(manifest) = manifest {
        if !manifest.slots.contains_key(&manifest.active_slot) {
            return Err("自动存档清单缺少当前槽的记录，请检查存档目录".into());
        }
        return Ok(());
    }
    for path in [slot_path(dir, SLOT_A), slot_path(dir, SLOT_B),
        dir.join(PUBLIC_LOG_FILE), dir.join(REVIEW_LOG_FILE)]
    {
        if path.try_exists().map_err(|e| e.to_string())? {
            return Err(format!("目录中已有 {}，缺少游戏存档清单。请换用空目录或恢复原存档。", path.display()));
        }
    }
    Ok(())
}

/// 不遍历目录。只有清单登记的自动槽、两个游戏日志和清单本身属于本次重开。
pub fn clear_autosave(dir: &Path) -> Result<(), String> {
    let Some(manifest) = read_manifest(dir).map_err(|e| e.to_string())? else { return Ok(()); };
    if !manifest.slots.contains_key(&manifest.active_slot) {
        return Err("自动存档清单无效，已保留原文件".into());
    }
    let slots = [SLOT_A, SLOT_B].into_iter()
        .filter(|slot| manifest.slots.contains_key(*slot)).map(|slot| slot_path(dir, slot));
    for path in slots.chain([dir.join(PUBLIC_LOG_FILE), dir.join(REVIEW_LOG_FILE), manifest_path(dir)]) {
        if let Err(e) = fs::remove_file(&path) {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(format!("清理自动进度 {} 失败：{e}", path.display()));
            }
        }
    }
    Ok(())
}

/// 唯一临时文件 + flush/close + sync_all + rename 覆盖；禁止直接截断目标文件。
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("创建存档目录 {} 失败：{}", parent.display(), e))?;
    let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(
        "{}.{}.{}.json.tmp",
        path.file_name().and_then(|s| s.to_str()).unwrap_or("save"),
        std::process::id(),
        n
    ));
    {
        let mut f = File::create(&tmp).map_err(|e| format!("创建临时文件 {} 失败：{}", tmp.display(), e))?;
        f.write_all(bytes).map_err(|e| format!("写入临时文件 {} 失败：{}", tmp.display(), e))?;
        f.flush().map_err(|e| format!("flush {} 失败：{}", tmp.display(), e))?;
        f.sync_all().map_err(|e| format!("sync_all {} 失败：{}", tmp.display(), e))?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("rename {} → {} 失败：{}", tmp.display(), path.display(), e)
    })?;
    Ok(())
}

fn read_manifest(dir: &Path) -> Result<Option<SaveManifest>, LoadFailure> {
    let path = manifest_path(dir);
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::IoError,
        detail: e.to_string(),
        recoverable_slot: None,
    })?;
    let value: Value = serde_json::from_str(&text).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::ManifestCorrupt,
        detail: format!("manifest JSON 解析失败：{}", e),
        recoverable_slot: None,
    })?;
    // 加载校验顺序第 1 步：schema_version
    if value.get("schema_version").and_then(Value::as_u64) != Some(u64::from(SAVE_SCHEMA_VERSION)) {
        return Err(LoadFailure {
            file: path.display().to_string(),
            kind: LoadErrorKind::SchemaVersionMismatch,
            detail: "manifest 首个字段 schema_version 不符，拒绝加载且不猜字段迁移".into(),
            recoverable_slot: None,
        });
    }
    let manifest: SaveManifest = serde_json::from_value(value).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::ManifestCorrupt,
        detail: format!("manifest schema 校验失败：{}", e),
        recoverable_slot: None,
    })?;
    if manifest.active_slot != SLOT_A && manifest.active_slot != SLOT_B {
        return Err(LoadFailure {
            file: path.display().to_string(),
            kind: LoadErrorKind::ManifestCorrupt,
            detail: format!("manifest.active_slot 非法：{}", manifest.active_slot),
            recoverable_slot: None,
        });
    }
    Ok(Some(manifest))
}

/// 12.1 固定加载校验顺序：schema_version → manifest 指向的槽 → 快照 JSON 与校验和
/// → save_seq（正整数且与 manifest 一致）→ phase 枚举（3.4）。
fn validate_slot(
    dir: &Path,
    slot: &str,
    manifest: &SaveManifest,
    rules: &Rules,
) -> Result<SaveSnapshot, LoadFailure> {
    let path = slot_path(dir, slot);
    let bytes = fs::read(&path).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::IoError,
        detail: e.to_string(),
        recoverable_slot: None,
    })?;
    let text = String::from_utf8(bytes.clone()).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::SnapshotCorrupt,
        detail: format!("快照非 UTF-8：{}", e),
        recoverable_slot: None,
    })?;
    // 首个字段必须是 schema_version
    let trimmed = text.trim_start();
    if !trimmed.starts_with("{\"schema_version\":") {
        return Err(LoadFailure {
            file: path.display().to_string(),
            kind: LoadErrorKind::SchemaVersionMismatch,
            detail: "快照首个字段不是 schema_version，拒绝加载".into(),
            recoverable_slot: None,
        });
    }
    let value: Value = serde_json::from_str(&text).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::SnapshotCorrupt,
        detail: format!("快照 JSON 解析失败：{}", e),
        recoverable_slot: None,
    })?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(u64::from(SAVE_SCHEMA_VERSION)) {
        return Err(LoadFailure {
            file: path.display().to_string(),
            kind: LoadErrorKind::SchemaVersionMismatch,
            detail: format!("快照 schema_version={:?}，仅支持 {}，禁止自动迁移",
                value.get("schema_version"), SAVE_SCHEMA_VERSION),
            recoverable_slot: None,
        });
    }
    let expected = manifest.slots.get(slot).map(|m| m.sha256.as_str());
    if let Some(expected_hash) = expected {
        if sha256_hex(&bytes) != expected_hash {
            return Err(LoadFailure {
                file: path.display().to_string(),
                kind: LoadErrorKind::ChecksumMismatch,
                detail: "槽文件内容校验和与 manifest 记录不一致".into(),
                recoverable_slot: None,
            });
        }
    }
    // 加载校验顺序第 5 步：phase 枚举（3.4 的 8 个值，不得另起别名）。
    if let Some(phase) = value.get("phase").and_then(Value::as_str) {
        if !Phase::ALL.iter().any(|p| p.as_str() == phase) {
            return Err(LoadFailure {
                file: path.display().to_string(),
                kind: LoadErrorKind::InvalidPhase,
                detail: format!("快照 phase={} 不在 3.4 的 8 个枚举值内", phase),
                recoverable_slot: None,
            });
        }
    }
    let snapshot: SaveSnapshot = serde_json::from_value(value).map_err(|e| LoadFailure {
        file: path.display().to_string(),
        kind: LoadErrorKind::SnapshotCorrupt,
        detail: format!("快照 schema 校验失败：{}", e),
        recoverable_slot: None,
    })?;
    let expected_seq = manifest.slots.get(slot)
        .map(|m| m.save_seq)
        .unwrap_or(manifest.save_seq);
    let active_seq_ok = slot != manifest.active_slot || snapshot.save_seq == manifest.save_seq;
    if snapshot.save_seq == 0 || snapshot.save_seq != expected_seq || !active_seq_ok {
        return Err(LoadFailure {
            file: path.display().to_string(),
            kind: LoadErrorKind::SaveSeqMismatch,
            detail: format!("快照 save_seq={} 与槽元数据 save_seq={} / manifest save_seq={} 不一致或不是正整数",
                snapshot.save_seq, expected_seq, manifest.save_seq),
            recoverable_slot: None,
        });
    }
    let errs = validate_snapshot(&snapshot, rules);
    if !errs.is_empty() {
        return Err(LoadFailure {
            file: path.display().to_string(),
            kind: LoadErrorKind::SnapshotCorrupt,
            detail: errs.join("；"),
            recoverable_slot: None,
        });
    }
    Ok(snapshot)
}

fn with_recovery_hint(dir: &Path, mut failure: LoadFailure, manifest: &SaveManifest, rules: &Rules) -> LoadFailure {
    let backup = other_slot(&manifest.active_slot);
    if validate_slot(dir, &backup, manifest, rules).is_ok() {
        failure.recoverable_slot = Some(backup);
    }
    failure
}

/// 写入新快照到非当前有效槽；验证通过才更新 manifest 指向新槽。
/// 资产状态（金库/本局可用/已花/干预次数/永久成长/记忆体/继承/进度计数器）
/// 全部在单份 SaveSnapshot 内，禁止拆文件。
pub fn save_snapshot(
    dir: &Path,
    snapshot: &SaveSnapshot,
    rules: &Rules,
    data_version_lock: &Value,
) -> Result<SaveReceipt, String> {
    let errs = validate_snapshot(snapshot, rules);
    if !errs.is_empty() {
        return Err(format!("拒绝写入非法快照：{}", errs.join("；")));
    }
    let manifest = read_manifest(dir).map_err(|e| e.to_string())?;
    let active = manifest.as_ref().map(|m| m.active_slot.as_str());
    // 若 manifest 指向 slot_A 写 slot_B，否则写 slot_A；首写落 slot_A，保留 slot_B 作为备份。
    let target = if active == Some(SLOT_A) { SLOT_B } else { SLOT_A };
    let bytes = serde_json::to_vec(snapshot).map_err(|e| e.to_string())?;
    let hash = sha256_hex(&bytes);
    atomic_write(&slot_path(dir, target), &bytes)?;

    // 新槽写完后执行 JSON/schema/校验和验证，验证通过才更新 manifest。
    let mut probe_manifest = manifest.clone().unwrap_or(SaveManifest {
        schema_version: SAVE_SCHEMA_VERSION,
        save_seq: snapshot.save_seq,
        active_slot: target.into(),
        slots: BTreeMap::new(),
        data_version_lock: data_version_lock.clone(),
    });
    probe_manifest.save_seq = snapshot.save_seq;
    probe_manifest.slots.insert(target.into(), SlotMeta {
        save_seq: snapshot.save_seq,
        sha256: hash.clone(),
        phase: snapshot.phase.as_str().into(),
    });
    validate_slot(dir, target, &probe_manifest, rules).map_err(|e| format!("新槽验证失败：{}", e))?;

    probe_manifest.active_slot = target.into();
    probe_manifest.data_version_lock = data_version_lock.clone();
    let manifest_bytes = serde_json::to_vec_pretty(&probe_manifest).map_err(|e| e.to_string())?;
    atomic_write(&manifest_path(dir), &manifest_bytes)?;
    Ok(SaveReceipt {
        slot: target.into(),
        save_seq: snapshot.save_seq,
        sha256: hash,
        manifest_path: manifest_path(dir),
    })
}

/// 加载存档：严格按 schema_version → manifest → 槽 JSON/校验和 → save_seq → phase 枚举校验，
/// 再核对开局数据版本锁。active 槽损坏时不静默重置，明确指出可恢复槽位。
pub fn load_snapshot(
    dir: &Path,
    rules: &Rules,
    current_data_version_lock: &Value,
) -> Result<LoadedSave, LoadFailure> {
    let manifest = read_manifest(dir)?.ok_or_else(|| LoadFailure {
        file: manifest_path(dir).display().to_string(),
        kind: LoadErrorKind::ManifestCorrupt,
        detail: "manifest.json 不存在，无法启动存档（禁止静默重置）".into(),
        recoverable_slot: None,
    })?;
    let slot = manifest.active_slot.clone();
    let snapshot = match validate_slot(dir, &slot, &manifest, rules) {
        Ok(s) => s,
        Err(f) => return Err(with_recovery_hint(dir, f, &manifest, rules)),
    };
    if let Err(detail) = check_version_lock(&manifest.data_version_lock, current_data_version_lock) {
        return Err(LoadFailure {
            file: manifest_path(dir).display().to_string(),
            kind: LoadErrorKind::VersionLockMismatch,
            detail,
            recoverable_slot: None,
        });
    }
    if let Err(detail) = check_version_lock(&snapshot.data_version_lock, current_data_version_lock) {
        return Err(LoadFailure {
            file: slot_path(dir, &slot).display().to_string(),
            kind: LoadErrorKind::VersionLockMismatch,
            detail,
            recoverable_slot: None,
        });
    }
    Ok(LoadedSave { snapshot, manifest, used_slot: slot })
}

/// 读取当前活动槽所处的 world_id，仅用于选择对应世界的数据版本锁（D-012）。
/// 不构成绕过：随后 load_snapshot 仍以该世界的锁完整校验 manifest 与快照。
pub fn active_world_id(save_dir: &Path) -> Result<String, String> {
    let manifest = read_manifest(save_dir).map_err(|e| e.to_string())?
        .ok_or_else(|| "manifest.json 不存在，无法判定当前世界".to_string())?;
    let text = fs::read_to_string(slot_path(save_dir, &manifest.active_slot))
        .map_err(|e| format!("读取活动槽失败：{}", e))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| format!("解析活动槽失败：{}", e))?;
    value.get("world_id").and_then(Value::as_str).map(str::to_string)
        .ok_or_else(|| "活动槽缺少 world_id 字段".to_string())
}

/// 显式从指定有效槽恢复，重写 manifest 指向该槽；绝不覆盖槽文件本身。
pub fn recover_slot(
    dir: &Path,
    slot: &str,
    rules: &Rules,
    current_data_version_lock: &Value,
) -> Result<LoadedSave, LoadFailure> {
    let manifest = read_manifest(dir)?.ok_or_else(|| LoadFailure {
        file: manifest_path(dir).display().to_string(),
        kind: LoadErrorKind::ManifestCorrupt,
        detail: "manifest.json 不存在，无法恢复".into(),
        recoverable_slot: None,
    })?;
    if slot != SLOT_A && slot != SLOT_B {
        return Err(LoadFailure {
            file: slot_path(dir, slot).display().to_string(),
            kind: LoadErrorKind::NoValidSlot,
            detail: format!("槽位 {} 不存在（仅 slot_A / slot_B）", slot),
            recoverable_slot: None,
        });
    }
    let mut candidate = manifest.clone();
    // 恢复场景下允许按槽自身 save_seq 重建 manifest 的 save_seq（manifest 可能已损坏）。
    candidate.save_seq = manifest.slots.get(slot).map(|m| m.save_seq).unwrap_or(0);
    if candidate.save_seq == 0 {
        return Err(LoadFailure {
            file: slot_path(dir, slot).display().to_string(),
            kind: LoadErrorKind::NoValidSlot,
            detail: format!("槽位 {} 在 manifest 中无有效元数据", slot),
            recoverable_slot: None,
        });
    }
    let snapshot = validate_slot(dir, slot, &candidate, rules).map_err(|f| with_recovery_hint(dir, f, &manifest, rules))?;
    if let Err(detail) = check_version_lock(&snapshot.data_version_lock, current_data_version_lock) {
        return Err(LoadFailure {
            file: slot_path(dir, slot).display().to_string(),
            kind: LoadErrorKind::VersionLockMismatch,
            detail,
            recoverable_slot: None,
        });
    }
    candidate.active_slot = slot.into();
    candidate.save_seq = snapshot.save_seq;
    candidate.data_version_lock = snapshot.data_version_lock.clone();
    let bytes = serde_json::to_vec_pretty(&candidate).map_err(|e| LoadFailure {
        file: manifest_path(dir).display().to_string(),
        kind: LoadErrorKind::IoError,
        detail: e.to_string(),
        recoverable_slot: None,
    })?;
    atomic_write(&manifest_path(dir), &bytes).map_err(|detail| LoadFailure {
        file: manifest_path(dir).display().to_string(),
        kind: LoadErrorKind::IoError,
        detail,
        recoverable_slot: None,
    })?;
    Ok(LoadedSave { snapshot, manifest: candidate, used_slot: slot.into() })
}

/// 原子写日志（公开日志绝不含 private；复盘日志仅主神视图）。
pub fn write_logs(dir: &Path, public_jsonl: &str, review_jsonl: &str) -> Result<(), String> {
    atomic_write(&dir.join(PUBLIC_LOG_FILE), public_jsonl.as_bytes())?;
    atomic_write(&dir.join(REVIEW_LOG_FILE), review_jsonl.as_bytes())
}

/// 12.1 / 12.2 加载事件日志并截断到存档 save_seq；日志缺行不构成拒载理由。
/// 返回被截断的行数与截断前的最大 save_seq，由调用方写 LogTailTruncated。
pub fn load_logs_truncated(
    dir: &Path,
    snapshot_save_seq: u64,
) -> Result<(Vec<EventEntry>, usize, u64), String> {
    // 从复盘日志恢复完整审计事件（含 private/main_god_only 供主神复盘）；
    // 公开日志导出仍经 EventBuilder::to_jsonl() 过滤，私聊正文绝不泄漏。
    let path = dir.join(REVIEW_LOG_FILE);
    if !path.exists() {
        return Ok((Vec::new(), 0, 0));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败：{}", path.display(), e))?;
    let mut entries = Vec::new();
    let mut truncated = 0usize;
    let mut max_seq = 0u64;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        match serde_json::from_str::<EventEntry>(line) {
            Ok(e) => {
                max_seq = max_seq.max(e.save_seq);
                if e.save_seq <= snapshot_save_seq {
                    entries.push(e);
                } else {
                    truncated += 1;
                }
            }
            Err(_) => truncated += 1,
        }
    }
    Ok((entries, truncated, max_seq))
}
