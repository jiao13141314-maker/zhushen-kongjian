// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 桌面会话：直接链接 maingodspace-engine，不另起进程、不走 localhost（验收 27）。
//! UI 视图由 P6 双槽存档 + 复盘日志只读重建，UI 不做状态合并、不缓存推断值。

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use maingodspace_ai::gateway::GatewayConfig;
use maingodspace_ai::ProviderKind;
use maingodspace_core::model::CharacterCard;
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::ai_source::AiDecisionSource;
use maingodspace_engine::command::{
    default_script_for_world, DecisionSource, RoleContext, ScriptPayload,
};
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::intervention::{InterventionChoice, InterventionDecision, InterventionResponse, InterventionSource};
use maingodspace_engine::manual_save::{self, ManualSaveInfo};
use maingodspace_engine::persistence::{active_world_id, data_version_lock, load_logs_truncated, load_snapshot, save_snapshot};
use maingodspace_engine::player_intervention::{
    project_ui, CommandOutcome, PlayerCommand, PlayerCommandSink,
    PlayerInterventionHook, RerollContext, UiView,
};
use maingodspace_engine::progression::{
    apply_progression_command_to_save, load_progression_config, ProgressionCommand, ProgressionCommandSink, ProgressionOutcome,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::keeper::{KeeperCandidate, KeeperChoice, KeeperContext};
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartOptions {
    pub seed: u64,
    pub save_dir: String,
    #[serde(default)]
    pub resume: bool,
    /// 指定开局/续跑世界（D-012）；续跑省略时从当前活动槽读取。
    #[serde(default)]
    pub world_id: Option<String>,
    /// 新开局时主神选择的出战名单；None / 续跑时使用快照里的 lineup 或全员。
    #[serde(default)]
    pub participant_ids: Option<Vec<String>>,
    /// D-030：先从 `<save_dir>/manual/` 恢复手动存档到自动槽，再按 resume 启动。
    #[serde(default)]
    pub from_manual: bool,
    /// 读取哪个手动存档槽（1..=MANUAL_SLOTS）；None 兼容旧的单一 manual 槽。
    #[serde(default)]
    pub manual_slot: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioOption {
    pub world_id: String,
    pub name: String,
    pub description: String,
    pub world_tier: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitOutcome {
    pub accepted: bool,
    pub message: String,
}

/// 默认存档目录：%APPDATA%/MainGodSpace/save；取不到 APPDATA 时退回相对路径。
fn default_save_dir() -> PathBuf {
    match std::env::var("APPDATA") {
        Ok(appdata) if !appdata.trim().is_empty() => {
            PathBuf::from(appdata).join("MainGodSpace").join("save")
        }
        _ => PathBuf::from(".mgs_save"),
    }
}

/// 候选池随永久成长等级变大：L1=5，L2=6，L3=7，L4=8，L5=10。
fn roster_pool_size(progression: &maingodspace_core::progression::ProgressionConfig, level: u32) -> usize {
    let slots = progression.space_levels.iter()
        .find(|l| l.level == level).map(|l| l.character_slots).unwrap_or(3);
    5usize + slots.saturating_sub(3) as usize
}

/// 每名候选的初始天赋数量：L1-2 一条，L3-4 两条，L5 三条。
fn roster_talent_count(level: u32) -> usize {
    if level >= 5 { 3 } else if level >= 3 { 2 } else { 1 }
}

fn roster_roll(seed: u64, index: usize, salt: u64) -> u64 {
    let mut x = seed ^ (index as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15) ^ salt;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

const ROSTER_NAMES: [&str; 12] = [
    "沈九", "大孟", "阿岚", "程霜", "韩昼", "陆离",
    "温言", "白露", "闻舟", "季青", "谢遥", "洛川",
];
const STARTING_TALENTS: [&str; 6] = ["铁骨", "猎手瞳", "暴起", "回光", "临机", "战地缝合"];

/// 开局随机候选：沿用三张底卡的背景/性格做模板，四维在 1..=5 随机偏移，
/// 每人带 1 条（永久成长后更多）随机初始天赋。相同 seed+space_level 始终生成同一批。
fn generate_starting_roster(templates: &[CharacterCard], seed: u64, pool: usize, talent_count: usize) -> Vec<CharacterCard> {
    let mut out = Vec::new();
    if templates.is_empty() { return out; }
    for i in 0..pool {
        let mut c = templates[i % templates.len()].clone();
        c.id = format!("R{:02}", i + 1);
        c.name = ROSTER_NAMES.get(i).copied().unwrap_or("候补轮回者").to_string();
        let bump = |base: i32, salt: u64| -> i32 {
            (base + (roster_roll(seed, i, salt) % 5) as i32 - 2).clamp(1, 5)
        };
        let body = bump(c.attributes.body, 11);
        c.attributes.body = body;
        c.attributes.observation = bump(c.attributes.observation, 12);
        c.attributes.social = bump(c.attributes.social, 13);
        c.attributes.will = bump(c.attributes.will, 14);
        c.status.max_hp = 8 + body;
        c.status.hp = c.status.max_hp;
        c.status.conditions.clear();
        c.personal_points = 0;
        c.personal_talents.clear();
        c.talents.clear();
        let mut pool: Vec<&str> = STARTING_TALENTS.to_vec();
        for t in 0..talent_count.min(pool.len()) {
            let idx = (roster_roll(seed, i, 100 + t as u64) as usize) % pool.len();
            c.talents.push(pool.remove(idx).to_string());
        }
        for (j, b) in c.boundaries.iter_mut().enumerate() {
            b.boundary_id = format!("{}-B{:02}", c.id, j + 1);
        }
        out.push(c);
    }
    out
}

fn renumber_roster_card(c: &mut CharacterCard, index: usize) {
    c.id = format!("R{:02}", index);
    for (j, b) in c.boundaries.iter_mut().enumerate() {
        b.boundary_id = format!("{}-B{:02}", c.id, j + 1);
    }
}

/// 从当前自动存档读永久成长等级（无存档/损坏则按 1 级）。
fn current_space_level(save_dir: &Path) -> u32 {
    let read = || -> Option<u32> {
        let manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(save_dir.join("manifest.json")).ok()?
        ).ok()?;
        let slot = manifest.get("active_slot")?.as_str()?;
        let snap: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(save_dir.join(format!("{slot}.json"))).ok()?
        ).ok()?;
        Some(snap.get("permanent_growth")?.get("space_level")?.as_u64()? as u32)
    };
    read().unwrap_or(1)
}

#[cfg(test)]
mod roster_tests {
    use super::*;

    #[test]
    fn starting_roster_is_random_but_deterministic_and_grows_with_level() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data");
        let data = load_data_dir(&dir).unwrap();
        let progression = load_progression_config(&dir).unwrap();
        assert_eq!(roster_pool_size(&progression, 1), 5);
        assert!(roster_pool_size(&progression, 2) > 5);
        assert_eq!(roster_talent_count(1), 1);
        let a = generate_starting_roster(&data.characters, 5, 5, 1);
        let b = generate_starting_roster(&data.characters, 5, 5, 1);
        let c = generate_starting_roster(&data.characters, 6, 5, 1);
        assert_eq!(a, b, "same seed must reproduce same roster");
        assert_eq!(a.len(), 5);
        assert!(a.iter().all(|card| card.talents.len() == 1));
        assert!(a.iter().all(|card| card.attributes.body >= 1 && card.attributes.body <= 5));
        assert!(a.iter().zip(&c).any(|(x, y)| x.attributes != y.attributes || x.talents != y.talents));
        assert!(generate_starting_roster(&data.characters, 5, 6, 2).iter().all(|card| card.talents.len() == 2));
    }

    #[test]
    fn selected_order_becomes_ai_slot_ids() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data");
        let data = load_data_dir(&dir).unwrap();
        let mut roster = generate_starting_roster(&data.characters, 5, 5, 1);
        let chosen = vec!["R04".to_string(), "R01".to_string()];
        let mut selected: Vec<CharacterCard> = chosen.iter().filter_map(|id| roster.iter().find(|c| &c.id == id).cloned()).collect();
        let mut rest: Vec<CharacterCard> = roster.drain(..).filter(|c| !chosen.contains(&c.id)).collect();
        for (i, c) in selected.iter_mut().enumerate() { renumber_roster_card(c, i + 1); }
        for (j, c) in rest.iter_mut().enumerate() { renumber_roster_card(c, selected.len() + j + 1); }
        selected.extend(rest);
        assert_eq!(selected[0].id, "R01");
        assert_eq!(selected[1].id, "R02");
        assert_eq!(selected[0].name, "程霜");
        assert_eq!(selected[1].name, "沈九");
    }
}

#[derive(Default)]
pub struct SessionInner {
    pub running: bool,
    /// 用户暂停：下一个阶段边界起不再推进新回合；仍可手动存档或读档。
    pub paused: bool,
    /// 为读档/重开而安全中止当前引擎线程（在阶段边界转成 AbortWorld）。
    pub stop_requested: bool,
    pub save_dir: Option<PathBuf>,
    pub pending_commands: VecDeque<PlayerCommand>,
    pub pending_progression_commands: VecDeque<ProgressionCommand>,
    pub pending_choices: VecDeque<InterventionDecision>,
    pub outcomes: Vec<CommandOutcome>,
    pub progression_outcomes: Vec<ProgressionOutcome>,
    pub last_error: Option<String>,
    /// 免死弹窗进入可交互状态的时刻与初始剩余秒数（9.5 倒计时起点）。
    pub prompt_deadline: Option<(Instant, f64)>,
}

#[derive(Clone, Default)]
pub struct SessionState {
    pub inner: Arc<Mutex<SessionInner>>,
}

impl SessionState {
    pub fn data_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("MGS_DATA_DIR") {
            return PathBuf::from(dir);
        }
        let cwd = std::env::current_dir().unwrap_or_default().join("data");
        if cwd.join("constants.json").exists() {
            return cwd;
        }
        if let Ok(exe) = std::env::current_exe() {
            let beside = exe.parent().map(|p| p.join("data")).unwrap_or_default();
            if beside.join("constants.json").exists() {
                return beside;
            }
        }
        PathBuf::from("data")
    }

    pub fn start(&self, options: StartOptions) -> Result<(), String> {
        // 默认存档放到 %APPDATA%/MainGodSpace/save，避免相对 cwd 落到只读目录。
        let save_dir = if options.save_dir.trim().is_empty() {
            default_save_dir()
        } else {
            PathBuf::from(&options.save_dir)
        };
        std::fs::create_dir_all(&save_dir)
            .map_err(|e| format!("创建存档目录失败：{}", e))?;
        // 暂停后点读档/重开：让引擎在阶段边界转成中止，并等旧线程完全退出，
        // 避免两个线程同时写同一个存档目录。
        let stopping = {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            if inner.running && inner.paused {
                inner.stop_requested = true;
                inner.paused = false;
                true
            } else { false }
        };
        if stopping {
            for _ in 0..400 {
                if !self.inner.lock().map_err(|e| e.to_string())?.running { break; }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let resume_now = options.resume || options.from_manual;
        if options.from_manual {
            let running = self.inner.lock().map_err(|e| e.to_string())?.running;
            if running {
                return Err("当前会话仍在运行，不能读取手动存档；请等本局结束后再读取".into());
            }
            match options.manual_slot {
                Some(slot) => { manual_save::restore_slot(&save_dir, &Self::data_dir(), slot)?; }
                None => { manual_save::restore(&save_dir, &Self::data_dir())?; }
            }
        }
        let world_id = if options.from_manual {
            active_world_id(&save_dir)?
        } else { match options.world_id.clone() {
            Some(id) => id,
            None if resume_now => active_world_id(&save_dir)?,
            None => {
                let data = load_data_dir(&Self::data_dir()).map_err(|e| e.join("；"))?;
                data.worlds.first().map(|w| w.world_id.clone())
                    .ok_or_else(|| "剧本文件夹里没有可读剧本".to_string())?
            }
        }};
        {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            if inner.running {
                return Err("当前会话仍在运行，请等待本局结束".into());
            }
            inner.running = true;
            inner.paused = false;
            inner.stop_requested = false;
            inner.save_dir = Some(save_dir.clone());
            inner.last_error = None;
            inner.outcomes.clear();
            inner.progression_outcomes.clear();
            inner.pending_commands.clear();
            inner.pending_progression_commands.clear();
            inner.pending_choices.clear();
            inner.prompt_deadline = None;
        }
        let shared = self.inner.clone();
        let data_dir = Self::data_dir();
        let (roster_characters, initial_lineup) = if resume_now {
            (None, options.participant_ids.clone())
        } else {
            let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
            let progression = load_progression_config(&data_dir).map_err(|e| e.join("；"))?;
            let level = current_space_level(&save_dir);
            let mut candidates = generate_starting_roster(
                &data.characters, options.seed,
                roster_pool_size(&progression, level), roster_talent_count(level),
            );
            // 选人顺序即 AI1/AI2/AI3 席位：把选中的卡按顺序重编号为 R01..，AI 配置
            // 里的 players（R01/R02/R03）今后对应的是席位，不再是写死的人物。
            let mut chosen_ids = options.participant_ids.clone().unwrap_or_default();
            if chosen_ids.is_empty() { chosen_ids = candidates.iter().take(3).map(|c| c.id.clone()).collect(); }
            let selected: Vec<CharacterCard> = chosen_ids.iter().filter_map(|id| {
                candidates.iter().find(|c| &c.id == id).cloned()
            }).collect();
            if selected.is_empty() { return Err("没有选中有效的候选轮回者".into()); }
            let mut rest: Vec<CharacterCard> = candidates.drain(..)
                .filter(|c| !chosen_ids.contains(&c.id)).collect();
            let mut assigned = selected;
            let chosen_count = assigned.len();
            for (i, c) in assigned.iter_mut().enumerate() { renumber_roster_card(c, i + 1); }
            for (j, c) in rest.iter_mut().enumerate() { renumber_roster_card(c, chosen_count + j + 1); }
            assigned.extend(rest);
            (Some(assigned), Some((1..=chosen_count).map(|i| format!("R{:02}", i)).collect::<Vec<_>>()))
        };
        std::thread::spawn(move || {
            let intervention_source = DesktopSource { inner: shared.clone() };
            let commands = DesktopCommands { inner: shared.clone() };
            let reroll = DesktopReroll { inner: shared.clone() };
            let progression = DesktopProgression { inner: shared.clone() };
            let source: Box<dyn DecisionSource> = match build_desktop_ai_source(&data_dir, &world_id) {
                Ok(Some(source)) => source,
                Ok(None) => Box::new(default_script_for_world(&world_id)),
                Err(err) => {
                    if let Ok(mut inner) = shared.lock() {
                        inner.running = false;
                        inner.last_error = Some(format!("AI 配置读取失败：{err}"));
                    }
                    return;
                }
            };
            let request = RunRequest {
                world_id,
                seed: options.seed,
                data_dir,
                source,
                strict: false,
                clock: Arc::new(VirtualClock::new()),
            };
            let run_options = RunOptions {
                save_dir: Some(save_dir),
                intervention: Some(Box::new(intervention_source)),
                resume: resume_now,
                player_intervention: Some(Box::new(reroll)),
                player_commands: Some(Box::new(commands)),
                progression_commands: Some(Box::new(progression)),
                initial_lineup,
                characters: roster_characters,
            };
            if let Err(errs) = run_world_with_options(request, run_options) {
                if let Ok(mut inner) = shared.lock() {
                    inner.last_error = Some(errs.join("；"));
                }
            }
            if let Ok(mut inner) = shared.lock() {
                inner.running = false;
                inner.prompt_deadline = None;
            }
        });
        Ok(())
    }

    pub fn set_paused(&self, paused: bool) -> Result<bool, String> {
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if !inner.running { return Err("当前没有运行中的会话".into()); }
        inner.paused = paused;
        Ok(paused)
    }

    /// 9.5 正常关闭窗口：把当前弹窗剩余秒数写回存档，重开后继续倒计时。
    pub fn save_remaining_clock(&self) -> Result<(), String> {
        let (save_dir, remaining) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            let remaining = inner.prompt_deadline.map(|(started, base)| {
                (base - started.elapsed().as_secs_f64()).max(0.0)
            });
            (inner.save_dir.clone(), remaining)
        };
        let Some(dir) = save_dir else { return Ok(()); };
        let data_dir = Self::data_dir();
        let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
        let world_id = active_world_id(&dir)?;
        if !data.worlds.iter().any(|w| w.world_id == world_id) {
            return Err(format!("世界 {} 不存在", world_id));
        }
        let lock = data_version_lock(&data_dir, &world_id)?;
        let loaded = load_snapshot(&dir, &data.rules, &lock)
            .map_err(|f| f.to_string())?;
        let mut snap = loaded.snapshot;
        if let Some(rem) = remaining {
            snap.clocks.intervention_clock_remaining = Some(rem);
        }
        save_snapshot(&dir, &snap, &data.rules, &lock).map_err(|e| e)?;
        Ok(())
    }

    /// D-029：每次启动程序都重新扫描 data/worlds/*.json，全部进入「起始世界」下拉。
    pub fn scenario_preview(&self) -> Result<Vec<ScenarioOption>, String> {
        let data = load_data_dir(&Self::data_dir()).map_err(|e| e.join("；"))?;
        Ok(data.worlds.into_iter().map(|w| ScenarioOption {
            world_id: w.world_id,
            name: w.name,
            description: w.description,
            world_tier: w.world_tier,
        }).collect())
    }

    fn resolve_save_dir(&self, requested: Option<String>) -> Result<PathBuf, String> {
        if let Some(path) = requested.filter(|p| !p.trim().is_empty()) {
            return Ok(PathBuf::from(path));
        }
        if let Some(dir) = self.inner.lock().map_err(|e| e.to_string())?.save_dir.clone() {
            return Ok(dir);
        }
        Ok(default_save_dir())
    }

    /// D-030：启动前（或运行中）读取手动存档的只读摘要，不修改任何文件。
    pub fn manual_save_info(&self, save_dir: Option<String>) -> Result<Option<ManualSaveInfo>, String> {
        let dir = self.resolve_save_dir(save_dir)?;
        manual_save::info(&dir, &Self::data_dir())
    }

    /// D-030：主动存档——冻结当前自动存档有效快照到 `<save_dir>/manual/`。
    pub fn manual_save(&self) -> Result<ManualSaveInfo, String> {
        let (dir, remaining) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            let remaining = inner.prompt_deadline.map(|(started, base)| {
                (base - started.elapsed().as_secs_f64()).max(0.0)
            });
            (inner.save_dir.clone(), remaining)
        };
        let dir = dir.ok_or_else(|| "尚未启动会话，无法主动存档".to_string())?;
        manual_save::save(&dir, &Self::data_dir(), remaining)
    }

    /// D-034：三个固定手动槽的摘要（空槽为 None），不修改任何文件。
    pub fn manual_slots(&self, save_dir: Option<String>) -> Result<Vec<Option<ManualSaveInfo>>, String> {
        let dir = self.resolve_save_dir(save_dir)?;
        let data_dir = Self::data_dir();
        (1..=manual_save::MANUAL_SLOTS)
            .map(|slot| manual_save::info_slot(&dir, &data_dir, slot))
            .collect()
    }

    pub fn manual_save_slot(&self, slot: u32) -> Result<ManualSaveInfo, String> {
        let (dir, remaining) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            let remaining = inner.prompt_deadline.map(|(started, base)| {
                (base - started.elapsed().as_secs_f64()).max(0.0)
            });
            (inner.save_dir.clone(), remaining)
        };
        let dir = dir.ok_or_else(|| "尚未启动会话，无法主动存档".to_string())?;
        manual_save::save_slot(&dir, &Self::data_dir(), slot, remaining)
    }

    /// 暂停时重新读取自动存档：先给当前自动存档做临时快照，再安全停掉
    /// 暂停中的引擎线程，回滚到快照后以 resume 重新启动。
    pub fn reload_autosave(&self) -> Result<(), String> {
        let (dir, running, paused) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone(), inner.running, inner.paused)
        };
        let dir = dir.ok_or_else(|| "还没有可读取的自动存档".to_string())?;
        if running && !paused { return Err("先点暂停，再读取自动存档".into()); }
        let backup = std::env::temp_dir().join(format!("mgs_reload_auto_{}_{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)));
        std::fs::create_dir_all(&backup).map_err(|e| e.to_string())?;
        let saved_files: Vec<PathBuf> = std::fs::read_dir(&dir).map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        for p in &saved_files {
            if let Some(name) = p.file_name() {
                std::fs::copy(p, backup.join(name)).map_err(|e| e.to_string())?;
            }
        }
        if running {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            inner.stop_requested = true;
            inner.paused = false;
            drop(inner);
            let mut stopped = false;
            for _ in 0..400 {
                if !self.inner.lock().map_err(|e| e.to_string())?.running { stopped = true; break; }
                std::thread::sleep(Duration::from_millis(50));
            }
            if !stopped { return Err("暂停后引擎尚未停在阶段边界，请稍后再读取自动存档".into()); }
        }
        for entry in std::fs::read_dir(&backup).map_err(|e| e.to_string())? {
            if let Ok(entry) = entry {
                std::fs::copy(entry.path(), dir.join(entry.file_name())).map_err(|e| e.to_string())?;
            }
        }
        let _ = std::fs::remove_dir_all(&backup);
        self.start(StartOptions {
            seed: 0,
            save_dir: dir.to_string_lossy().to_string(),
            resume: true,
            world_id: None,
            participant_ids: None,
            from_manual: false,
            manual_slot: None,
        })
    }

    /// “重头开始”：停掉当前引擎，清空自动存档（手动槽保留），回到选人界面。
    pub fn reset_for_new_game(&self) -> Result<(), String> {
        let (dir, running) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone(), inner.running)
        };
        if running {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            inner.stop_requested = true;
            inner.paused = false;
            drop(inner);
            let mut stopped = false;
            for _ in 0..1300 {
                if !self.inner.lock().map_err(|e| e.to_string())?.running { stopped = true; break; }
                std::thread::sleep(Duration::from_millis(50));
            }
            if !stopped { return Err("当前回合还在等 AI 返回，请稍后再重头开始".into()); }
        }
        if let Some(dir) = dir {
            if dir.exists() {
                for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
                    let entry = entry.map_err(|e| e.to_string())?;
                    if entry.file_type().map_err(|e| e.to_string())?.is_file() {
                        std::fs::remove_file(entry.path()).map_err(|e| e.to_string())?;
                    }
                }
            }
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            inner.save_dir = Some(dir);
            inner.paused = false;
            inner.stop_requested = false;
            inner.last_error = None;
            inner.outcomes.clear();
            inner.progression_outcomes.clear();
            inner.pending_commands.clear();
            inner.pending_progression_commands.clear();
            inner.pending_choices.clear();
            inner.prompt_deadline = None;
        }
        Ok(())
    }

    /// D-033：购物之后由模型从“本小队尚未跑过”的剧本书名里投票选下一本，
    /// 再交给 Engine 的 SelectWorld 重新加载剧本并自动 resume。AI 只能选候选内标题。
    pub fn ai_select_next_world(&self) -> Result<String, String> {
        let (save_dir, running) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone(), inner.running)
        };
        if running { return Err("当前会话仍在运行，请等本局结束后再选下一剧本".into()); }
        let dir = save_dir.ok_or_else(|| "尚未启动会话".to_string())?;
        let data_dir = Self::data_dir();
        let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
        let world_id = active_world_id(&dir)?;
        let world = data.worlds.iter().find(|w| w.world_id == world_id).cloned()
            .ok_or_else(|| format!("世界 {} 不存在", world_id))?;
        let lock = data_version_lock(&data_dir, &world_id)?;
        let loaded = load_snapshot(&dir, &data.rules, &lock).map_err(|f| f.to_string())?;
        let state = EngineState::from_snapshot(&loaded.snapshot, data.constants.clone(), data.rules.clone(), world.clone())?;
        if state.world_ended.is_none() { return Err("仅可在周目结束后选择下一剧本".into()); }
        let candidates: Vec<&maingodspace_core::model::WorldData> = data.worlds.iter()
            .filter(|w| state.team_wipe_pending || !state.scenarios_played.contains(&w.world_id))
            .collect();
        if candidates.is_empty() { return Err("本小队已经没有未跑过的剧本；全灭并换新队后才会重置".into()); }
        // 读取与桌面真实 AI 同一份配置
        let path = std::env::var("MGS_AI_CONFIG").ok().filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| default_save_dir().parent().unwrap_or(Path::new(".")).join("ai_config.json"));
        let cfg: DesktopAiFile = serde_json::from_str(
            &std::fs::read_to_string(&path).map_err(|e| format!("AI 配置 {}：{}", path.display(), e))?
        ).map_err(|e| format!("AI 配置 {}：{}", path.display(), e))?;
        let ctx = KeeperContext {
            round: state.round,
            world_id: world.world_id.clone(),
            world_data_version: world.world_data_version.clone(),
            rules_version: state.rules.rules_version.clone(),
            summary: format!("购物已完成。请从下列尚未跑过的剧本里选下一本。只能选候选里的 beat_id；不要编造。候选：{}",
                candidates.iter().map(|w| w.name.as_str()).collect::<Vec<_>>().join("、")),
            candidates: candidates.iter().map(|w| KeeperCandidate {
                beat_id: w.world_id.clone(),
                title: w.name.clone(),
                instruction: format!("{}：{}（{} 个场景、{} 个目标）", w.name, w.description,
                    w.scenes.len(), w.objectives.len()),
            }).collect(),
        };
        let ids: Vec<String> = ctx.candidates.iter().map(|c| c.beat_id.clone()).collect();
        let mut votes: BTreeMap<String, u32> = BTreeMap::new();
        let mut asked = 0usize;
        for (role_id, spec) in &cfg.players {
            if !state.lineup.contains(role_id) { continue; }
            let mut source = build_gateway_source(&data_dir, spec, &cfg)?;
            asked += 1;
            if let Ok(Some(choice)) = source.decide_keeper(&ctx) {
                if ids.iter().any(|id| id == &choice.beat_id) {
                    *votes.entry(choice.beat_id).or_default() += 1;
                }
            }
        }
        if asked == 0 { return Err("当前出战名单没有任何已配置 API 的玩家 AI".into()); }
        let chosen = votes.into_iter().max_by_key(|(_, n)| *n).map(|(id, _)| id)
            .ok_or_else(|| "玩家 AI 没有给出合法候选".to_string())?;
        let chosen_name = data.worlds.iter().find(|w| w.world_id == chosen)
            .map(|w| w.name.clone()).unwrap_or_else(|| chosen.clone());
        let outcome = apply_progression_command_to_save(&dir, &data_dir, &world_id,
            &ProgressionCommand::SelectWorld { world_id: chosen, participant_ids: Some(state.lineup.clone()) })?;
        if !outcome.accepted { return Err(outcome.message); }
        self.start(StartOptions {
            seed: state.seed, save_dir: dir.to_string_lossy().into_owned(), resume: true,
            world_id: None, participant_ids: None, from_manual: false, manual_slot: None,
        })?;
        Ok(format!("AI 投票选出下一剧本「{}」，已开始。", chosen_name))
    }

    /// 新开局前的只读候选名册（来自 data.characters），供主神勾选出战名单。
    /// 不读取、不修改任何存档；已有的周目/存档恢复走 ui_view 的 lineup。
    pub fn roster_preview(&self, seed: Option<u64>) -> Result<Vec<serde_json::Value>, String> {
        let data = load_data_dir(&Self::data_dir()).map_err(|e| e.join("；"))?;
        let progression = load_progression_config(&Self::data_dir()).map_err(|e| e.join("；"))?;
        let (save_dir, _) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone().unwrap_or_else(default_save_dir), inner.running)
        };
        let level = current_space_level(&save_dir);
        let pool = roster_pool_size(&progression, level);
        let talent_count = roster_talent_count(level);
        let candidates = generate_starting_roster(&data.characters, seed.unwrap_or(5), pool, talent_count);
        Ok(candidates.iter().map(|c| serde_json::json!({
            "id": c.id,
            "name": c.name,
            "hp": c.status.hp,
            "max_hp": c.status.max_hp,
            "attributes": c.attributes,
            "skills": c.skills,
            "talents": c.talents,
            "motivation": c.motivation,
            "personality": c.personality,
            "current_goal": c.current_goal,
            "personal_points": c.personal_points
        })).collect())
    }

    /// 从 Engine 落盘快照只读重建三栏与复盘投影。
    pub fn ui_view(&self) -> Result<UiView, String> {
        let (save_dir, prompt_deadline) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone(), inner.prompt_deadline)
        };
        let dir = save_dir.ok_or_else(|| "尚未启动会话".to_string())?;
        let data_dir = Self::data_dir();
        let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
        let world_id = active_world_id(&dir)?;
        let world = data.worlds.iter().find(|w| w.world_id == world_id)
            .ok_or_else(|| format!("世界 {} 不存在", world_id))?;
        let lock = data_version_lock(&data_dir, &world_id)?;
        let loaded = load_snapshot(&dir, &data.rules, &lock)
            .map_err(|f| f.to_string())?;
        let state = EngineState::from_snapshot(
            &loaded.snapshot, data.constants, data.rules, world.clone()
        )?;
        let (logs, _, _) = load_logs_truncated(&dir, loaded.snapshot.save_seq)?;
        let events = EventBuilder::from_entries(logs);
        let mut view = project_ui(&state, &events);
        if let (Some(prompt), Some((started, base))) = (&mut view.prompt, prompt_deadline) {
            prompt.remaining_seconds = (base - started.elapsed().as_secs_f64()).max(0.0);
        }
        view.events = events.review_entries().into_iter().cloned().collect();
        Ok(view)
    }

    pub fn submit_command(&self, command: PlayerCommand) -> Result<SubmitOutcome, String> {
        let view = self.ui_view()?;
        if !intervention_available_for_view(&view) {
            return Ok(SubmitOutcome {
                accepted: false,
                message: "干预入口已置灰或免死弹窗待答，无法提交干预".into(),
            });
        }
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        inner.pending_commands.push_back(command);
        Ok(SubmitOutcome { accepted: true, message: "指令已提交，等待 Engine 在阶段边界裁定".into() })
    }

    pub fn submit_death_choice(
        &self,
        decision_id: String,
        character_id: String,
        choice: InterventionChoice,
    ) -> Result<SubmitOutcome, String> {
        let view = self.ui_view()?;
        let Some(prompt) = &view.prompt else {
            return Ok(SubmitOutcome { accepted: false, message: "当前没有待答免死弹窗".into() });
        };
        if prompt.decision_id != decision_id || prompt.character_id != character_id {
            return Ok(SubmitOutcome { accepted: false, message: "决策 ID 或角色与当前弹窗不匹配".into() });
        }
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        inner.pending_choices.push_back(InterventionDecision { decision_id, character_id, choice });
        inner.prompt_deadline = None;
        Ok(SubmitOutcome { accepted: true, message: "已提交，等待 Engine 记录裁定".into() })
    }

    /// P8 永久成长指令：运行中入队由阶段边界裁定；世界结束后走 Engine 局间裁定并原子落盘。
    pub fn submit_progression_command(
        &self,
        command: ProgressionCommand,
    ) -> Result<SubmitOutcome, String> {
        let (save_dir, running) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone(), inner.running)
        };
        let dir = save_dir.ok_or_else(|| "尚未启动会话".to_string())?;
        if running {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            inner.pending_progression_commands.push_back(command);
            return Ok(SubmitOutcome {
                accepted: true,
                message: "成长指令已提交，等待 Engine 在阶段边界裁定".into(),
            });
        }
        let data_dir = Self::data_dir();
        let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
        let world_id = active_world_id(&dir)?;
        let lock = data_version_lock(&data_dir, &world_id)?;
        let loaded = load_snapshot(&dir, &data.rules, &lock).map_err(|f| f.to_string())?;
        let outcome = apply_progression_command_to_save(
            &dir, &data_dir, &loaded.snapshot.world_id, &command,
        )?;
        if let Ok(mut inner) = self.inner.lock() {
            inner.progression_outcomes.push(outcome.clone());
            if inner.progression_outcomes.len() > 50 {
                inner.progression_outcomes.remove(0);
            }
        }
        Ok(SubmitOutcome { accepted: outcome.accepted, message: outcome.message })
    }

    pub fn recent_outcomes(&self) -> Vec<CommandOutcome> {
        self.inner.lock().map(|i| i.outcomes.clone()).unwrap_or_default()
    }

    pub fn recent_progression_outcomes(&self) -> Vec<ProgressionOutcome> {
        self.inner.lock().map(|i| i.progression_outcomes.clone()).unwrap_or_default()
    }

    pub fn last_error(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|i| i.last_error.clone())
    }
}

fn intervention_available_for_view(view: &UiView) -> bool {
    view.phase != "world_end"
        && view.phase != "awaiting_intervention"
        && view.interventions_remaining > 0
        && view.intervention_entries.iter().any(|e| e.enabled)
}

/// 桌面端免死决策源：从 UI 队列取首个答复，60 秒无应答按不干预。
struct DesktopSource {
    inner: Arc<Mutex<SessionInner>>,
}

impl InterventionSource for DesktopSource {
    fn decide(
        &mut self,
        character_id: &str,
        decision_id: &str,
        remaining_seconds: f64,
    ) -> InterventionResponse {
        {
            if let Ok(mut inner) = self.inner.lock() {
                inner.prompt_deadline = Some((Instant::now(), remaining_seconds));
            }
        }
        let deadline = Instant::now() + Duration::from_secs_f64(remaining_seconds.max(0.0));
        loop {
            {
                if let Ok(mut inner) = self.inner.lock() {
                    if let Some(pos) = inner.pending_choices.iter().position(|d| d.decision_id == decision_id) {
                        if let Some(chosen) = inner.pending_choices.remove(pos) {
                            inner.prompt_deadline = None;
                            return InterventionResponse::Decision(chosen);
                        }
                    }
                }
            }
            let now = Instant::now();
            if now >= deadline {
                if let Ok(mut inner) = self.inner.lock() {
                    inner.prompt_deadline = None;
                }
                let _ = (character_id, decision_id);
                return InterventionResponse::Timeout;
            }
            std::thread::sleep(Duration::from_millis(50).min(deadline - now));
        }
    }
}

/// 阶段边界指令队列：UI 只提交意图，Engine 统一校验、扣费并落盘。
struct DesktopCommands {
    inner: Arc<Mutex<SessionInner>>,
}

impl PlayerCommandSink for DesktopCommands {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        loop {
            let (paused, stop) = {
                let mut inner = self.inner.lock().ok()?;
                let stop = inner.stop_requested;
                if stop { inner.stop_requested = false; }
                (inner.paused, stop)
            };
            if stop {
                return Some(PlayerCommand::AbortWorld { reason: "session_load_or_restart".into() });
            }
            if !paused { break; }
            std::thread::sleep(Duration::from_millis(50));
        }
        self.inner.lock().ok()?.pending_commands.pop_front()
    }

    fn report(&mut self, outcome: &CommandOutcome) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.outcomes.push(outcome.clone());
            if inner.outcomes.len() > 50 {
                inner.outcomes.remove(0);
            }
        }
    }
}

/// 重掷窗口决策源：只在 resolve 的 CheckResolved 之后、下游结算落盘前消费。
struct DesktopReroll {
    inner: Arc<Mutex<SessionInner>>,
}

impl PlayerInterventionHook for DesktopReroll {
    fn reroll_decision(&mut self, context: &RerollContext) -> Option<PlayerCommand> {
        let mut inner = self.inner.lock().ok()?;
        let pos = inner.pending_commands.iter().position(|cmd| {
            matches!(cmd, PlayerCommand::Reroll { character_id, action_id, check_id }
                if character_id == &context.character_id
                    && action_id == &context.action_id
                    && check_id == &context.check_id)
        })?;
        inner.pending_commands.remove(pos)
    }
}

/// P8 阶段边界成长指令队列：与干预队列分离，全部由 Engine 裁定并随存档落盘。
struct DesktopProgression {
    inner: Arc<Mutex<SessionInner>>,
}

impl ProgressionCommandSink for DesktopProgression {
    fn next_command(&self) -> Option<ProgressionCommand> {
        self.inner.lock().ok()?.pending_progression_commands.pop_front()
    }

    fn report(&self, outcome: &ProgressionOutcome) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.progression_outcomes.push(outcome.clone());
            if inner.progression_outcomes.len() > 50 {
                inner.progression_outcomes.remove(0);
            }
        }
    }
}

// ---------- D-033 可配置的多 AI：玩家角色与 KP 各自可配 OpenAI-compatible API ----------

#[derive(Deserialize)]
struct AiProviderFile {
    base_url: String,
    model: String,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    api_key_env: Option<String>,
}

#[derive(Deserialize)]
struct DesktopAiFile {
    players: BTreeMap<String, AiProviderFile>,
    kp: AiProviderFile,
    #[serde(default)]
    max_tokens: Option<u32>,
    #[serde(default)]
    timeout_seconds: Option<u32>,
    #[serde(default)]
    temperature: Option<f64>,
}

impl AiProviderFile {
    fn key(&self) -> Result<String, String> {
        if let Some(k) = self.api_key.as_ref().filter(|k| !k.trim().is_empty()) {
            return Ok(k.clone());
        }
        if let Some(env) = self.api_key_env.as_ref().filter(|e| !e.trim().is_empty()) {
            return std::env::var(env).map_err(|_| format!("环境变量 {env} 未设置"));
        }
        Err("AI provider 缺少 api_key / api_key_env".into())
    }
}

struct RoutedDesktopSource {
    players: BTreeMap<String, AiDecisionSource>,
    kp: AiDecisionSource,
}

impl DecisionSource for RoutedDesktopSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        self.players.get_mut(ctx.character_id)
            .ok_or_else(|| format!("角色 {} 未配置 AI provider", ctx.character_id))?
            .decide(ctx)
    }

    fn decide_keeper(&mut self, ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        self.kp.decide_keeper(ctx)
    }
}

fn build_gateway_source(
    data_dir: &Path,
    spec: &AiProviderFile,
    cfg: &DesktopAiFile,
) -> Result<AiDecisionSource, String> {
    let mut gateway = GatewayConfig::from_constants(&data_dir.join("constants.json"))?;
    gateway.provider = ProviderKind::Live;
    gateway.strict = false;
    gateway.recording_enabled = false;
    gateway.base_url = spec.base_url.clone();
    gateway.model_name = spec.model.clone();
    gateway.api_key = spec.key()?;
    gateway.max_tokens = cfg.max_tokens.unwrap_or(1800);
    gateway.timeout_seconds = cfg.timeout_seconds.unwrap_or(60);
    gateway.model_parameters = serde_json::json!({"temperature": cfg.temperature.unwrap_or(0.55)});
    AiDecisionSource::new(data_dir.to_path_buf(), gateway)
}

/// 配置优先读 `MGS_AI_CONFIG`，否则读 `%APPDATA%/MainGodSpace/ai_config.json`。
/// 文件不存在 = 继续使用默认 fixture 脚本（不改变断网默认行为）。
/// 配置中的 `players` 是角色ID→provider，`kp` 是独立 provider；至少支持任意数量角色。
fn build_desktop_ai_source(
    data_dir: &Path,
    _world_id: &str,
) -> Result<Option<Box<dyn DecisionSource>>, String> {
    let path = if let Ok(path) = std::env::var("MGS_AI_CONFIG") {
        if !path.trim().is_empty() { PathBuf::from(path) } else { default_save_dir().parent().unwrap_or(Path::new(".")).join("ai_config.json") }
    } else {
        default_save_dir().parent().unwrap_or(Path::new(".")).join("ai_config.json")
    };
    if !path.is_file() { return Ok(None); }
    let cfg: DesktopAiFile = serde_json::from_str(
        &std::fs::read_to_string(&path).map_err(|e| format!("{}：{}", path.display(), e))?
    ).map_err(|e| format!("{}：{}", path.display(), e))?;
    if cfg.players.is_empty() { return Err("AI 配置的 players 不能为空".into()); }
    let mut players = BTreeMap::new();
    for (role_id, spec) in &cfg.players {
        players.insert(role_id.clone(), build_gateway_source(data_dir, spec, &cfg)?);
    }
    let kp = build_gateway_source(data_dir, &cfg.kp, &cfg)?;
    Ok(Some(Box::new(RoutedDesktopSource { players, kp })))
}
