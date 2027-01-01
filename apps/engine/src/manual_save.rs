//! D-030：自动存档之外的手动存档位。
//! 手动存档放在 `<save_dir>/manual/`，复用既有的双槽快照、manifest、版本锁与日志格式；
//! 读取时把它原子写回自动存档目录，再由正常的 resume 流程继续（手动存档本身保持不变）。

use std::fs;
use std::path::{Path, PathBuf};

use maingodspace_core::model::SaveSnapshot;
use maingodspace_core::schema::load_data_dir;
use serde::{Deserialize, Serialize};

use crate::persistence::{
    active_world_id, data_version_lock, load_snapshot, save_snapshot, write_logs,
    MANIFEST_FILE, PUBLIC_LOG_FILE, REVIEW_LOG_FILE,
};

pub const MANUAL_DIR: &str = "manual";
/// 手动存档固定三个槽，不会无限增长；新档溢出时用户主动选择覆盖哪个槽。
pub const MANUAL_SLOTS: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualSaveInfo {
    pub world_id: String,
    pub world_name: String,
    pub round: u32,
    pub save_seq: u64,
    pub phase: String,
}

pub fn manual_dir(save_dir: &Path) -> PathBuf {
    save_dir.join(MANUAL_DIR)
}

pub fn slot_dir(save_dir: &Path, slot: u32) -> Result<PathBuf, String> {
    if slot == 0 || slot > MANUAL_SLOTS {
        return Err(format!("手动存档槽只能是 1..{MANUAL_SLOTS}"));
    }
    Ok(save_dir.join(format!("manual_{slot}")))
}

fn info_from(snapshot: &SaveSnapshot, world_name: &str) -> ManualSaveInfo {
    ManualSaveInfo {
        world_id: snapshot.world_id.clone(),
        world_name: world_name.to_string(),
        round: snapshot.round,
        save_seq: snapshot.save_seq,
        phase: snapshot.phase.as_str().to_string(),
    }
}

pub fn info(save_dir: &Path, data_dir: &Path) -> Result<Option<ManualSaveInfo>, String> {
    let dir = manual_dir(save_dir);
    if !dir.join(MANIFEST_FILE).exists() {
        return Ok(None);
    }
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world_id = active_world_id(&dir)?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .ok_or_else(|| format!("手动存档中的世界 {} 不在当前剧本文件夹", world_id))?;
    let lock = data_version_lock(data_dir, &world_id)?;
    let loaded = load_snapshot(&dir, &data.rules, &lock).map_err(|e| e.to_string())?;
    Ok(Some(info_from(&loaded.snapshot, &world.name)))
}

// 先保证源日志可读，避免用空白复盘覆盖有效槽。兼容没有旧版日志的存档。
fn read_logs(src: &Path) -> Result<(String, String), String> {
    let read = |name: &str| match fs::read_to_string(src.join(name)) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("读取存档日志 {name} 失败：{e}")),
    };
    Ok((read(PUBLIC_LOG_FILE)?, read(REVIEW_LOG_FILE)?))
}

/// 从自动存档当前有效快照写一份手动存档；不改变自动存档本身。
/// `remaining_clock` 用于把免死弹窗剩余倒计时一起冻结进手动快照。
pub fn save(
    save_dir: &Path,
    data_dir: &Path,
    remaining_clock: Option<f64>,
) -> Result<ManualSaveInfo, String> {
    crate::persistence::with_save_files(save_dir, || save_locked(save_dir, data_dir, remaining_clock, ))
}

fn save_locked(
    save_dir: &Path,
    data_dir: &Path,
    remaining_clock: Option<f64>,
) -> Result<ManualSaveInfo, String> {
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world_id = active_world_id(save_dir)?;
    let lock = data_version_lock(data_dir, &world_id)?;
    let loaded = load_snapshot(save_dir, &data.rules, &lock).map_err(|e| e.to_string())?;
    let mut snapshot = loaded.snapshot;
    if let Some(remaining) = remaining_clock {
        snapshot.clocks.intervention_clock_remaining = Some(remaining.max(0.0));
    }
    let dir = manual_dir(save_dir);
    fs::create_dir_all(&dir).map_err(|e| format!("创建手动存档目录失败：{e}"))?;
    let (public, review) = read_logs(save_dir)?;
    save_snapshot(&dir, &snapshot, &data.rules, &lock)?;
    write_logs(&dir, &public, &review)?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .ok_or_else(|| format!("世界 {} 不在当前剧本文件夹", world_id))?;
    Ok(info_from(&snapshot, &world.name))
}

/// 读取手动存档：将其原子写回自动存档目录（之后由 start(resume:true) 继续）。
/// 手动存档位不被修改，直到玩家主动再存一次。
pub fn restore(save_dir: &Path, data_dir: &Path) -> Result<ManualSaveInfo, String> {
    crate::persistence::with_save_files(save_dir, || restore_locked(save_dir, data_dir))
}

fn restore_locked(save_dir: &Path, data_dir: &Path) -> Result<ManualSaveInfo, String> {
    let dir = manual_dir(save_dir);
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world_id = active_world_id(&dir).map_err(|e| format!("还没有可读取的手动存档：{e}"))?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .ok_or_else(|| format!("手动存档中的世界 {} 不在当前剧本文件夹", world_id))?;
    let lock = data_version_lock(data_dir, &world_id)?;
    let loaded = load_snapshot(&dir, &data.rules, &lock).map_err(|e| e.to_string())?;
    fs::create_dir_all(save_dir).map_err(|e| format!("创建存档目录失败：{e}"))?;
    let (public, review) = read_logs(&dir)?;
    save_snapshot(save_dir, &loaded.snapshot, &data.rules, &lock)?;
    write_logs(save_dir, &public, &review)?;
    Ok(info_from(&loaded.snapshot, &world.name))
}

pub fn info_slot(save_dir: &Path, data_dir: &Path, slot: u32) -> Result<Option<ManualSaveInfo>, String> {
    let dir = slot_dir(save_dir, slot)?;
    if !dir.join(MANIFEST_FILE).exists() { return Ok(None); }
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world_id = active_world_id(&dir)?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .ok_or_else(|| format!("手动存档中的世界 {} 不在当前剧本文件夹", world_id))?;
    let lock = data_version_lock(data_dir, &world_id)?;
    let loaded = load_snapshot(&dir, &data.rules, &lock).map_err(|e| e.to_string())?;
    Ok(Some(info_from(&loaded.snapshot, &world.name)))
}

pub fn save_slot(save_dir: &Path, data_dir: &Path, slot: u32, remaining_clock: Option<f64>) -> Result<ManualSaveInfo, String> {
    crate::persistence::with_save_files(save_dir, || save_slot_locked(save_dir, data_dir, slot, remaining_clock))
}

fn save_slot_locked(save_dir: &Path, data_dir: &Path, slot: u32, remaining_clock: Option<f64>) -> Result<ManualSaveInfo, String> {
    let dir = slot_dir(save_dir, slot)?;
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world_id = active_world_id(save_dir)?;
    let lock = data_version_lock(data_dir, &world_id)?;
    let loaded = load_snapshot(save_dir, &data.rules, &lock).map_err(|e| e.to_string())?;
    let mut snapshot = loaded.snapshot;
    if let Some(remaining) = remaining_clock {
        snapshot.clocks.intervention_clock_remaining = Some(remaining.max(0.0));
    }
    fs::create_dir_all(&dir).map_err(|e| format!("创建手动存档目录失败：{e}"))?;
    let (public, review) = read_logs(save_dir)?;
    save_snapshot(&dir, &snapshot, &data.rules, &lock)?;
    write_logs(&dir, &public, &review)?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .ok_or_else(|| format!("世界 {} 不在当前剧本文件夹", world_id))?;
    Ok(info_from(&snapshot, &world.name))
}

pub fn restore_slot(save_dir: &Path, data_dir: &Path, slot: u32) -> Result<ManualSaveInfo, String> {
    crate::persistence::with_save_files(save_dir, || restore_slot_locked(save_dir, data_dir, slot))
}

fn restore_slot_locked(save_dir: &Path, data_dir: &Path, slot: u32) -> Result<ManualSaveInfo, String> {
    let dir = slot_dir(save_dir, slot)?;
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world_id = active_world_id(&dir).map_err(|e| format!("该手动存档槽为空：{e}"))?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .ok_or_else(|| format!("手动存档中的世界 {} 不在当前剧本文件夹", world_id))?;
    let lock = data_version_lock(data_dir, &world_id)?;
    let loaded = load_snapshot(&dir, &data.rules, &lock).map_err(|e| e.to_string())?;
    fs::create_dir_all(save_dir).map_err(|e| format!("创建存档目录失败：{e}"))?;
    let (public, review) = read_logs(&dir)?;
    save_snapshot(save_dir, &loaded.snapshot, &data.rules, &lock)?;
    write_logs(save_dir, &public, &review)?;
    Ok(info_from(&loaded.snapshot, &world.name))
}


/// 删除一个手动存档槽。只移除该槽自己的目录，不影响自动存档、其它槽和角色配置。
pub fn delete_slot(save_dir: &Path, slot: u32) -> Result<(), String> {
    let dir = slot_dir(save_dir, slot)?;
    match fs::remove_dir_all(&dir) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("删除手动存档槽 {slot} 失败：{e}")),
    }
}
