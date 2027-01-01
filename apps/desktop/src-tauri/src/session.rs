// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 桌面会话：直接链接 maingodspace-engine，不另起进程、不走 localhost（验收 27）。
//! UI 视图由 P6 双槽存档 + 复盘日志只读重建，UI 不做状态合并、不缓存推断值。

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use maingodspace_ai::gateway::GatewayConfig;
use maingodspace_ai::ProviderKind;
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::ai_source::{AiDecisionSource, RoutedAiSource as RoutedDesktopSource};
use maingodspace_engine::command::{
    default_script_for_world, DecisionSource,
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
    apply_progression_command_to_save, ProgressionCommand, ProgressionCommandSink, ProgressionOutcome,
};
use maingodspace_engine::schedule::{RequestClock, VirtualClock, WallClock};
use maingodspace_engine::state::EngineState;
use maingodspace_engine::keeper::{KeeperCandidate, KeeperContext};
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};
use serde::{Deserialize, Serialize};

#[path = "session_poll.rs"]
mod poll;
pub type SessionPoll = poll::SessionPoll;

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
    pub party: maingodspace_engine::party::PartySize,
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

/// 第六版存档与旧剧情分开，旧版手动槽和自动进度保持原样。
fn default_save_dir() -> PathBuf {
    match std::env::var("APPDATA") {
        Ok(appdata) if !appdata.trim().is_empty() => {
            PathBuf::from(appdata).join("MainGodSpace").join("save06")
        }
        _ => PathBuf::from(".mgs_save06"),
    }
}

#[derive(Default)]
pub struct SessionInner {
    pub running: bool,
    pub must_finish: bool,
    /// Presentation-only delay. Zero for CLI playthroughs and clients that do not opt in.
    pub observation_delay_ms: u64,
    /// 声画仍有内容时由播放端续约。窗口异常退出后不会留下永久锁。
    pub playback_until: Option<Instant>,
    pub skip_playback: bool,
    /// 用户暂停：下一个阶段边界起不再推进新回合；仍可手动存档或读档。
    pub paused: bool,
    /// 读档或重开只让当前工作线程在快照边界退出，不代表玩家主动弃局。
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
    // 读档、重开、局间消费等变更操作不能交错。工作线程从不获取这把锁。
    operation: Arc<Mutex<()>>,
    projection: Arc<Mutex<poll::ViewCache>>,
}

impl SessionState {
    pub fn data_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("MGS_DATA_DIR") {
            return PathBuf::from(dir);
        }
        // A shipped executable and the desktop build both carry the assembled stories.
        // Do not silently substitute the archived v1 worlds in a developer checkout.
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let beside=dir.join("data");
                if beside.join("constants.json").is_file() {return beside}
            }
        }
        let here=std::env::current_dir().unwrap_or_default();
        for root in here.ancestors().take(5) {
            let data=root.join("target/season06/data");
            if data.join("constants.json").is_file() {return data}
        }
        here.join("data")
    }

    fn begin_operation(&self) -> Result<std::sync::MutexGuard<'_, ()>, String> {
        self.operation.try_lock().map_err(|_| "上一项操作仍在进行，请稍后再试".into())
    }

    fn suspend_worker(&self, require_paused: bool) -> Result<(), String> {
        {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            if !inner.running { return Ok(()); }
            if require_paused && !inner.paused {
                return Err("正在进行游戏，请先暂停再读取存档或重开".into());
            }
            inner.stop_requested = true;
        }
        let until = Instant::now() + Duration::from_secs(65);
        loop {
            {
                let inner = self.inner.lock().map_err(|e| e.to_string())?;
                if !inner.running {
                    if let Some(error) = &inner.last_error { return Err(error.clone()); }
                    return Ok(());
                }
            }
            if Instant::now() >= until {
                return Err("当前阶段仍在等待 AI 返回，自动进度和手动存档均未替换，请稍后重试".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 先看进行中的线程，再看落盘快照。首次落盘前、暂停中及冷启动均要拦截。
    fn protect_run(&self, target: Option<&Path>, resume: bool, manual: bool) -> Result<(), String> {
        const BUSY:&str="副本中不能撤退、替换队伍或另开一局。请继续当前副本。";
        let (running,locked,current)={
            let inner=self.inner.lock().map_err(|e| e.to_string())?;
            (inner.running,inner.must_finish,inner.save_dir.clone())
        };
        if running && locked {return Err(BUSY.into())}
        let mut dirs=Vec::new();
        if let Some(ref d)=current {dirs.push(d.clone())}
        if let Some(d)=target {
            if !dirs.iter().any(|x|x==d){dirs.push(d.to_path_buf())}
        }
        if dirs.is_empty(){dirs.push(default_save_dir())}
        let dir=Self::data_dir();
        let data=load_data_dir(&dir).map_err(|e|e.join("；"))?;
        if !data.worlds.iter().any(maingodspace_engine::state::requires_completion){return Ok(())}
        if manual {return Err("本版只续当前自动进度，不能用手动档撤销生死结果。".into())}
        for d in dirs {
            if !d.join(maingodspace_engine::persistence::MANIFEST_FILE).try_exists().map_err(|e|e.to_string())?{continue}
            let id=active_world_id(&d)?;
            let world=data.worlds.iter().find(|w| w.world_id==id).ok_or("无法识别当前副本，请保留原存档。")?;
            if !maingodspace_engine::state::requires_completion(world){continue}
            let lock=data_version_lock(&dir,&id)?;
            let stored=load_snapshot(&d,&data.rules,&lock).map_err(|e|e.to_string())?;
            if stored.snapshot.phase.as_str()!="world_end" && !(resume&&target==Some(d.as_path())){
                return Err(BUSY.into());
            }
        }
        Ok(())
    }

    pub fn start(&self, options: StartOptions) -> Result<(), String> {
        let _operation = self.begin_operation()?;
        self.start_inner(options)
    }

    fn start_inner(&self, options: StartOptions) -> Result<(), String> {
        // 默认存档放到 %APPDATA%/MainGodSpace/save06，避免相对 cwd 落到只读目录。
        let save_dir = if options.save_dir.trim().is_empty() {
            default_save_dir()
        } else {
            PathBuf::from(&options.save_dir)
        };
        self.protect_run(Some(&save_dir),options.resume,options.from_manual||options.manual_slot.is_some())?;
        let resume_now = options.resume || options.from_manual;
        let data_dir = Self::data_dir();
        // 先验证要读的槽。空槽、损坏槽和非法选择都不能破坏当前暂停中的游戏。
        let world_id = if options.from_manual {
            match options.manual_slot {
                Some(slot) => manual_save::info_slot(&save_dir, &data_dir, slot)?,
                None => manual_save::info(&save_dir, &data_dir)?,
            }.ok_or_else(|| "该手动存档槽为空".to_string())?.world_id
        } else if resume_now {
            let info = self.autosave_info(Some(save_dir.to_string_lossy().into_owned()))?
                .ok_or_else(|| "还没有自动存档，请先开启一局游戏".to_string())?;
            if options.world_id.as_ref().is_some_and(|id| id != &info.world_id) {
                return Err(format!("自动存档属于《{}》，与指定剧本不同", info.world_name));
            }
            info.world_id
        } else {
            let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
            let world = match &options.world_id {
                Some(id) => data.worlds.iter().find(|w| &w.world_id == id)
                    .ok_or_else(|| format!("找不到剧本《{id}》"))?,
                None => data.worlds.first().ok_or_else(|| "剧本文件夹里没有可读剧本".to_string())?,
            };
            EngineState::new(data.constants, data.rules, world.clone(), data.characters)
                .party_for(&world.world_id, options.participant_ids.as_deref())?;
            world.world_id.clone()
        };
        let must_finish=load_data_dir(&data_dir).map_err(|e|e.join("；"))?.worlds.iter()
            .any(|w| w.world_id==world_id && maingodspace_engine::state::requires_completion(w));
        if must_finish && resume_now && options.participant_ids.is_some() {
            return Err("继续副本时沿用原出战名单，不能重新选人。".into());
        }
        std::fs::create_dir_all(&save_dir).map_err(|e| format!("创建存档目录失败：{e}"))?;
        maingodspace_engine::persistence::check_save_destination(&save_dir)?;
        self.suspend_worker(true)?;
        if options.from_manual {
            match options.manual_slot {
                Some(slot) => { manual_save::restore_slot(&save_dir, &data_dir, slot)?; }
                None => { manual_save::restore(&save_dir, &data_dir)?; }
            }
        }
        {
            let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
            inner.playback_until = None;
            inner.skip_playback = false;
            inner.running = true;
            inner.must_finish = must_finish;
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
        std::thread::spawn(move || {
            let intervention_source = DesktopSource { inner: shared.clone() };
            let commands = DesktopCommands { inner: shared.clone() };
            let reroll = DesktopReroll { inner: shared.clone() };
            let progression = DesktopProgression { inner: shared.clone() };
            let setup = build_desktop_ai_source(&data_dir, &world_id);
            let (source, clock): (Box<dyn DecisionSource>, Arc<dyn RequestClock>) = match setup {
                Ok(Some(source)) => (source, Arc::new(WallClock)),
                Ok(None) => (Box::new(default_script_for_world(&world_id)), Arc::new(VirtualClock::new())),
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
                clock,
            };
            let run_options = RunOptions {
                save_dir: Some(save_dir),
                intervention: Some(Box::new(intervention_source)),
                resume: resume_now,
                player_intervention: Some(Box::new(reroll)),
                player_commands: Some(Box::new(commands)),
                progression_commands: Some(Box::new(progression)),
                initial_lineup: options.participant_ids.clone(),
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
        let _operation = self.begin_operation()?;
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
        // 没有待答倒计时时不重写双槽，否则可能把刚完成的回合覆盖为旧快照。
        let (Some(dir), Some(remaining)) = (save_dir, remaining) else { return Ok(()); };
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
        let inner = self.inner.lock().map_err(|e| e.to_string())?;
        if snap.pending_prompts.is_empty() || inner.prompt_deadline.is_none() || inner.stop_requested {
            return Ok(());
        }
        snap.clocks.intervention_clock_remaining = Some(remaining);
        save_snapshot(&dir, &snap, &data.rules, &lock)?;
        Ok(())
    }

    /// D-029：每次启动程序都重新扫描 data/worlds/*.json，全部进入「起始世界」下拉。
    pub fn scenario_preview(&self) -> Result<Vec<ScenarioOption>, String> {
        let data = load_data_dir(&Self::data_dir()).map_err(|e| e.join("；"))?;
        Ok(data.worlds.into_iter().map(|w| ScenarioOption {
            party: if maingodspace_engine::state::requires_completion(&w) && w.world_id=="偷天换日" {
                maingodspace_engine::party::PartySize{ recommended:2,..maingodspace_engine::party::party_size(&w.world_id) }
            }else{ maingodspace_engine::party::party_size(&w.world_id) },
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

    /// Show the exact automatic slot about to be resumed or replaced, without writing.
    pub fn autosave_info(&self, save_dir: Option<String>) -> Result<Option<ManualSaveInfo>, String> {
        let dir = match save_dir {
            Some(path) if path.trim().is_empty() => default_save_dir(),
            other => self.resolve_save_dir(other)?,
        };
        if !dir.join(maingodspace_engine::persistence::MANIFEST_FILE).try_exists()
            .map_err(|e| e.to_string())? { return Ok(None); }
        let data_dir = Self::data_dir();
        let data = load_data_dir(&data_dir).map_err(|e| e.join("；"))?;
        let world_id = active_world_id(&dir)?;
        let world = data.worlds.iter().find(|w| w.world_id == world_id)
            .ok_or_else(|| format!("找不到存档剧本「{}」", world_id))?;
        let lock = data_version_lock(&data_dir, &world_id)?;
        let snap = load_snapshot(&dir, &data.rules, &lock).map_err(|e| e.to_string())?.snapshot;
        Ok(Some(ManualSaveInfo {
            world_id,
            world_name: world.name.clone(),
            round: snap.round,
            phase: snap.phase.as_str().into(),
            save_seq: snap.save_seq,
        }))
    }

    pub fn has_ai_config(&self) -> bool {
        if offline() { return false; }
        if sol_mode() { return true; }
        std::fs::read_to_string(ai_config_path()).ok()
            .and_then(|text| serde_json::from_str::<DesktopAiFile>(&text).ok())
            .is_some_and(|cfg| cfg.players.values().chain(cfg.kp.iter()).any(AiProviderFile::ready))
    }

    pub fn set_playback_busy(&self, busy: bool) -> Result<(), String> {
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        inner.playback_until = (busy && inner.running).then(|| Instant::now() + Duration::from_secs(7));
        Ok(())
    }

    pub fn skip_playback(&self) -> Result<(), String> {
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if !inner.running || inner.paused || inner.prompt_deadline.is_some() {
            return Err("当前不能跳过本回合".into());
        }
        inner.skip_playback = true;
        inner.playback_until = None;
        Ok(())
    }

    pub fn set_observation_delay(&self, delay_ms: u64) -> Result<(), String> {
        self.inner.lock().map_err(|e| e.to_string())?.observation_delay_ms = delay_ms.min(30_000);
        Ok(())
    }

    /// D-030：启动前（或运行中）读取手动存档的只读摘要，不修改任何文件。
    pub fn manual_save_info(&self, save_dir: Option<String>) -> Result<Option<ManualSaveInfo>, String> {
        let dir = self.resolve_save_dir(save_dir)?;
        manual_save::info(&dir, &Self::data_dir())
    }

    /// D-030：主动存档——冻结当前自动存档有效快照到 `<save_dir>/manual/`。
    pub fn manual_save(&self) -> Result<ManualSaveInfo, String> {
        let _operation = self.begin_operation()?;
        let (dir, remaining) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            let remaining = inner.prompt_deadline.map(|(started, base)| {
                (base - started.elapsed().as_secs_f64()).max(0.0)
            });
            (inner.save_dir.clone(), remaining)
        };
        let dir = dir.ok_or_else(|| "尚未启动会话，无法主动存档".to_string())?;
        self.protect_run(Some(&dir), false, true)?;
        manual_save::save(&dir, &Self::data_dir(), remaining)
    }

    /// D-034：三个固定手动槽的摘要（空槽为 None），不修改任何文件。
    pub fn manual_slots(&self, save_dir: Option<String>) -> Result<Vec<Option<ManualSaveInfo>>, String> {
        // 显式空路径与 start 一致。未传参数仍表示当前会话目录。
        let dir = match save_dir {
            Some(path) if path.trim().is_empty() => default_save_dir(),
            other => self.resolve_save_dir(other)?,
        };
        let data_dir = Self::data_dir();
        (1..=manual_save::MANUAL_SLOTS)
            .map(|slot| manual_save::info_slot(&dir, &data_dir, slot))
            .collect()
    }

    pub fn manual_save_slot(&self, slot: u32) -> Result<ManualSaveInfo, String> {
        let _operation = self.begin_operation()?;
        let (dir, remaining) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            let remaining = inner.prompt_deadline.map(|(started, base)| {
                (base - started.elapsed().as_secs_f64()).max(0.0)
            });
            (inner.save_dir.clone(), remaining)
        };
        let dir = dir.ok_or_else(|| "尚未启动会话，无法主动存档".to_string())?;
        self.protect_run(Some(&dir), false, true)?;
        manual_save::save_slot(&dir, &Self::data_dir(), slot, remaining)
    }

    /// 删除一个手动槽；只删该槽，不影响自动存档、其它槽和角色配置。
    pub fn delete_manual_slot(&self, save_dir: Option<String>, slot: u32) -> Result<(), String> {
        let dir = match save_dir {
            Some(path) if path.trim().is_empty() => default_save_dir(),
            other => self.resolve_save_dir(other)?,
        };
        manual_save::delete_slot(&dir, slot)
    }

    /// 删除自动存档；仅移除自动进度文件，不碰手动槽、角色卡与 API 配置。
    pub fn delete_autosave(&self, save_dir: Option<String>) -> Result<(), String> {
        let dir = match save_dir {
            Some(path) if path.trim().is_empty() => default_save_dir(),
            other => self.resolve_save_dir(other)?,
        };
        if self.inner.lock().map_err(|e| e.to_string())?.running {
            return Err("游戏进行中，请先回到主菜单再删除自动存档。".into());
        }
        maingodspace_engine::persistence::clear_autosave(&dir)
    }

    /// 原地恢复。旧线程只在已经可续跑的位置交还控制权，无需复制或回滚整个目录。
    pub fn reload_autosave(&self) -> Result<(), String> {
        let _operation = self.begin_operation()?;
        let dir = self.inner.lock().map_err(|e| e.to_string())?.save_dir.clone()
            .ok_or_else(|| "还没有可读取的自动存档".to_string())?;
        self.start_inner(StartOptions {
            seed: 0, save_dir: dir.to_string_lossy().into_owned(), resume: true,
            world_id: None, participant_ids: None, from_manual: false, manual_slot: None,
        })
    }

    /// 重头开始只清理本游戏托管的自动进度，手动槽和同目录的其他文件均保留。
    pub fn reset_for_new_game(&self) -> Result<(), String> {
        self.reset_for_new_game_at(None)
    }

    // 网页重启后，第一条消息可能就是重开，此时 inner.save_dir 尚未设置。
    // 只接收宿主进程固定的自动槽，绝不使用页面传进来的目录。
    pub(crate) fn reset_for_new_game_at(&self, host_save: Option<&Path>) -> Result<(), String> {
        let _operation = self.begin_operation()?;
        self.protect_run(host_save, false, false)?;
        self.suspend_worker(false)?;
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if let Some(dir) = &inner.save_dir {
            maingodspace_engine::persistence::clear_autosave(dir)?;
        }
        *inner = SessionInner {
            observation_delay_ms: inner.observation_delay_ms,
            save_dir: inner.save_dir.clone(),
            ..Default::default()
        };
        Ok(())
    }

    /// D-033：购物之后由模型从“本小队尚未跑过”的剧本书名里投票选下一本，
    /// 返回合法的候选 ID，前端确认序章后再选本。
    pub fn vote_for_lineup(&self, participant_ids: Option<Vec<String>>) -> Result<String, String> {
        let _operation = self.begin_operation()?;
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
        let voters = participant_ids.unwrap_or_else(|| state.alive_character_ids());
        if voters.is_empty() { return Err("请先选出存活的出战队员".into()); }
        let candidates: Vec<&maingodspace_core::model::WorldData> = data.worlds.iter()
            .filter(|w| state.team_wipe_pending || !state.scenarios_played.contains(&w.world_id))
            .filter(|w| state.party_for(&w.world_id, Some(&voters)).is_ok_and(|v| v.len()==voters.len()))
            .collect();
        if candidates.is_empty() { return Err("没有符合当前出战人数的可选新剧本，请调整阵容。".into()); }
        if offline() { return Err("离线模式下请直接选择下一剧本".into()); }
        let votes = if sol_mode() {
            // 复用已经按人数和履历筛选过的候选。Sol 不读取普通 API 配置，彼此不能先看选票。
            let mut source = RoutedDesktopSource::sol(&data_dir, &world_id)?;
            let titles = candidates.iter().map(|w| w.world_id.clone()).collect::<Vec<_>>();
            maingodspace_engine::ai_source::vote_worlds(&state, &mut source, &voters, &titles)
        } else {
            // 读取与桌面真实 AI 同一份配置
            let path = ai_config_path();
            let cfg: DesktopAiFile = serde_json::from_str(
                &std::fs::read_to_string(&path).map_err(|e| format!("AI 配置 {}：{}", path.display(), e))?
            ).map_err(|e| format!("AI 配置 {}：{}", path.display(), e))?;
            let ctx = KeeperContext {
                round: state.round,
                world_id: world.world_id.clone(),
                world_data_version: world.world_data_version.clone(),
                rules_version: state.rules.rules_version.clone(),
                mode: "opening".into(), script_brief: String::new(),
recent: Vec::new(),
                summary: format!("购物已完成。请从下列尚未跑过的剧本里选下一本。只能选候选里的 beat_id；不要编造。候选：{}",
                    candidates.iter().map(|w| w.name.as_str()).collect::<Vec<_>>().join("、")),
                candidates: candidates.iter().map(|w| KeeperCandidate {
                    beat_id: w.world_id.clone(),
                    title: w.name.clone(),
                    instruction: format!("{}：{}（{} 个场景、{} 个目标）", w.name, w.description,
                        w.scenes.len(), w.objectives.len()),
                    has_local: false,
                    kp_decide: false,
                    local_preview: String::new(),
                }).collect(),
            };
            let ids: Vec<String> = ctx.candidates.iter().map(|c| c.beat_id.clone()).collect();
            let mut votes: BTreeMap<String, u32> = BTreeMap::new();
            let mut asked = 0usize;
            for (role_id, spec) in &cfg.players {
                if !voters.contains(role_id) { continue; }
                // 缺少密钥或配置不完整的角色弃票，其余成员仍可投出合法候选。
                let Ok(mut source) = build_gateway_source(&data_dir, spec, &cfg) else { continue };
                asked += 1;
                if let Ok(Some(choice)) = source.decide_keeper(&ctx) {
                    if ids.iter().any(|id| id == &choice.beat_id) {
                        *votes.entry(choice.beat_id).or_default() += 1;
                    }
                }
            }
            if asked == 0 { return Err("当前出战名单没有任何已配置 API 的玩家 AI".into()); }
            votes
        };
        let chosen = votes.into_iter().max_by_key(|(_, n)| *n).map(|(id, _)| id)
            .ok_or_else(|| "玩家 AI 没有给出合法候选".to_string())?;
        // 投票只是决定要读哪一篇。玩家确认完序章后才提交 SelectWorld 和新一局。
        // 返回组队、取消或关掉页面时，原来的结算档保持不动。
        Ok(chosen)
    }

    /// 新开局前的只读候选名册（来自 data.characters），供主神勾选出战名单。
    /// 不读取、不修改任何存档；已有的周目/存档恢复走 ui_view 的 lineup。
    pub fn roster_preview(&self) -> Result<Vec<serde_json::Value>, String> {
        let characters = maingodspace_core::schema::load_roster(&Self::data_dir()).map_err(|e| e.join("；"))?;
        Ok(characters.iter().map(|c| serde_json::json!({
            "id": c.id,
            "name": c.name,
            "innate_talent": maingodspace_engine::innate::preview(c),
            "inborn_talent": maingodspace_engine::innate::inborn_preview(c),
            "hp": c.status.hp,
            "max_hp": c.status.max_hp,
            "attributes": c.attributes,
            "skills": c.skills,
            "motivation": c.motivation,
            "personality": c.personality,
            "current_goal": c.current_goal,
            "personal_points": c.personal_points
        })).collect())
    }

    // 写操作的前置检查绕过界面缓存。最终接受与扣费仍由引擎在阶段边界裁定。
    fn validation_view(&self) -> Result<UiView, String> {
        let dir = self.inner.lock().map_err(|e| e.to_string())?.save_dir.clone()
            .ok_or_else(|| "尚未启动会话".to_string())?;
        maingodspace_engine::persistence::with_save_files(&dir, || Self::load_view(&dir, &Self::data_dir()))
    }

    fn load_view(dir: &Path, data_dir: &Path) -> Result<UiView, String> {
        let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
        let world_id = active_world_id(dir)?;
        let world = data.worlds.into_iter().find(|w| w.world_id == world_id)
            .ok_or_else(|| format!("世界 {world_id} 不存在"))?;
        let lock = data_version_lock(data_dir, &world_id)?;
        let loaded = load_snapshot(dir, &data.rules, &lock).map_err(|f| f.to_string())?;
        let mut state = EngineState::from_snapshot(&loaded.snapshot, data.constants, data.rules, world)?;
        // 引擎读的是本次安装的剧集。观众看见的敌人与机关窗口必须使用同一套数据。
        state.keeper_catalog = maingodspace_engine::keeper::load_keeper_catalog(data_dir)
            .map_err(|e| e.join("；"))?;
        state.combat_catalog = maingodspace_engine::combat::load_combat_catalog(data_dir)
            .map_err(|e| e.join("；"))?;
        let (logs, _, _) = load_logs_truncated(dir, loaded.snapshot.save_seq)?;
        Ok(project_ui(&state, &EventBuilder::from_entries(logs)))
    }

    pub fn submit_command(&self, command: PlayerCommand) -> Result<SubmitOutcome, String> {
        let _operation = self.begin_operation()?;
        if matches!(&command,PlayerCommand::AbortWorld{..}) && self.inner.lock().map_err(|e|e.to_string())?.must_finish {
            return Ok(SubmitOutcome{accepted:false,message:"只有通关的生还者能返回主神空间。".into()});
        }
        let view = self.validation_view()?;
        if !intervention_available_for_view(&view) {
            return Ok(SubmitOutcome {
                accepted: false,
                message: "干预入口已置灰或免死弹窗待答，无法提交干预".into(),
            });
        }
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if !inner.running || inner.stop_requested {
            return Ok(SubmitOutcome { accepted: false, message: "当前已停止接收干预指令".into() });
        }
        inner.pending_commands.push_back(command);
        Ok(SubmitOutcome { accepted: true, message: "指令已提交，等待 Engine 在阶段边界裁定".into() })
    }

    pub fn submit_death_choice(
        &self,
        decision_id: String,
        character_id: String,
        choice: InterventionChoice,
    ) -> Result<SubmitOutcome, String> {
        let _operation = self.begin_operation()?;
        let view = self.validation_view()?;
        let Some(prompt) = &view.prompt else {
            return Ok(SubmitOutcome { accepted: false, message: "当前没有待答免死弹窗".into() });
        };
        if prompt.decision_id != decision_id || prompt.character_id != character_id {
            return Ok(SubmitOutcome { accepted: false, message: "决策 ID 或角色与当前弹窗不匹配".into() });
        }
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if !inner.running || inner.stop_requested || inner.prompt_deadline.is_none()
            || inner.pending_choices.iter().any(|d| d.decision_id == decision_id)
        {
            return Ok(SubmitOutcome { accepted: false, message: "该救援决定已提交或已过期".into() });
        }
        inner.pending_choices.push_back(InterventionDecision { decision_id, character_id, choice });
        inner.prompt_deadline = None;
        Ok(SubmitOutcome { accepted: true, message: "已提交，等待 Engine 记录裁定".into() })
    }

    /// P8 永久成长指令：运行中入队由阶段边界裁定；世界结束后走 Engine 局间裁定并原子落盘。
    pub fn submit_progression_command(
        &self,
        command: ProgressionCommand,
    ) -> Result<SubmitOutcome, String> {
        let _operation = self.begin_operation()?;
        let (save_dir, running) = {
            let inner = self.inner.lock().map_err(|e| e.to_string())?;
            (inner.save_dir.clone(), inner.running)
        };
        let dir = save_dir.ok_or_else(|| "尚未启动会话".to_string())?;
        if running {
            if self.inner.lock().map_err(|e|e.to_string())?.must_finish{
                return Err("出战队员仍在副本中，结算前不能调整名单或进入主神空间。".into())
            }
            if matches!(&command, ProgressionCommand::ResolveInnateChoices) {
                return Err("剧本进行中，返回主神空间后轮回者才会安排印记".into());
            }
            // 这两条命令的调用方会根据 accepted 立即启动下一步，不能把排队当成落盘。
            if matches!(&command, ProgressionCommand::AutoShop { .. } | ProgressionCommand::ResolveShopping | ProgressionCommand::SelectWorld { .. }) {
                return Err("请等本局结算完成后再采购或选择剧本".into());
            }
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
        let mut deadline = Instant::now() + Duration::from_secs_f64(remaining_seconds.max(0.0));
        let mut checked=Instant::now();
        loop {
            {
                if let Ok(mut inner) = self.inner.lock() {
                    if inner.stop_requested {
                        let remaining_seconds = deadline.saturating_duration_since(Instant::now()).as_secs_f64();
                        inner.prompt_deadline = None;
                        return InterventionResponse::Suspend { remaining_seconds };
                    }
                    // 暂停或关掉网页只冻结原局，不能消耗救援倒计时。
                    let now=Instant::now();
                    if inner.must_finish && inner.paused && inner.pending_choices.is_empty() {
                        deadline+=now.saturating_duration_since(checked);
                        inner.prompt_deadline=Some((now,deadline.saturating_duration_since(now).as_secs_f64()));
                        checked=now;
                        drop(inner);
                        std::thread::sleep(Duration::from_millis(25));
                        continue
                    }
                    checked=now;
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
    fn before_round_end(&mut self) {
        // 只对正在观看的时间计时。手动暂停不消耗阅读时间，不跳过暂停前的半句话。
        let mut elapsed = Duration::ZERO;
        let mut last = Instant::now();
        loop {
            let Ok(mut i) = self.inner.lock() else { break; };
            let now = Instant::now();
            if i.stop_requested { break; }
            if !i.paused {
                elapsed += now - last;
                let reading = i.observation_delay_ms >= 6500 && i.playback_until.is_some_and(|until| until > now);
                if i.skip_playback || !i.pending_commands.is_empty() || !i.pending_progression_commands.is_empty()
                    || (!reading && elapsed >= Duration::from_millis(i.observation_delay_ms)) {
                    i.skip_playback = false;
                    i.playback_until = None;
                    break;
                }
            }
            last = now;
            drop(i);
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    fn should_suspend(&mut self) -> bool {
        loop {
            {
                let Ok(inner) = self.inner.lock() else { return true };
                if inner.stop_requested { return true; }
                if !inner.paused { return false; }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    fn next_command(&mut self) -> Option<PlayerCommand> {
        let mut inner = self.inner.lock().ok()?;
        if inner.paused || inner.stop_requested { return None; }
        inner.pending_commands.pop_front()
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
    #[serde(default)]
    base_url: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    api_key_env: Option<String>,
}

#[derive(Deserialize)]
struct DesktopAiFile {
    #[serde(default)]
    players: BTreeMap<String, AiProviderFile>,
    #[serde(default)]
    kp: Option<AiProviderFile>,
    #[serde(default)]
    max_tokens: Option<u32>,
    #[serde(default)]
    timeout_seconds: Option<u32>,
    #[serde(default)]
    temperature: Option<f64>,
}

impl AiProviderFile {
    fn ready(&self) -> bool {
        self.valid_endpoint() && self.key().is_ok()
    }

    fn valid_endpoint(&self) -> bool {
        let url = self.base_url.trim();
        !self.model.trim().is_empty() && !url.chars().any(char::is_control)
            && url.split_once("://").is_some_and(|(scheme, host)| {
                matches!(scheme, "http" | "https") && !host.is_empty() && !host.starts_with('/')
            })
    }

    fn key(&self) -> Result<String, String> {
        if let Some(k) = self.api_key.as_ref().filter(|k| !k.trim().is_empty()) {
            return Ok(k.trim().to_string());
        }
        if let Some(env) = self.api_key_env.as_ref().filter(|e| !e.trim().is_empty()) {
            return std::env::var(env.trim()).ok().filter(|k| !k.trim().is_empty())
                .map(|k| k.trim().to_string()).ok_or_else(|| "AI 密钥环境变量未设置".into());
        }
        Err("AI provider 缺少 api_key / api_key_env".into())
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
    gateway.base_url = spec.base_url.trim().to_string();
    gateway.model_name = spec.model.trim().to_string();
    if !spec.valid_endpoint() {
        return Err("AI provider 的 base_url / model 无效".into());
    }
    gateway.api_key = spec.key()?;
    gateway.max_tokens = cfg.max_tokens.unwrap_or(1800).max(1);
    gateway.timeout_seconds = cfg.timeout_seconds.unwrap_or(gateway.timeout_seconds)
        .min(gateway.timeout_seconds).max(1);
    gateway.model_parameters = serde_json::json!({"temperature": cfg.temperature.unwrap_or(0.55)});
    AiDecisionSource::new(data_dir.to_path_buf(), gateway)
}

fn offline() -> bool {
    std::env::var_os("MGS_OFFLINE").as_deref() == Some(std::ffi::OsStr::new("1"))
}

fn sol_mode() -> bool {
    std::env::var_os("MGS_ROLE_AI").as_deref() == Some(std::ffi::OsStr::new("codex-sol"))
}

fn ai_config_path() -> PathBuf {
    std::env::var("MGS_AI_CONFIG").ok().filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| default_save_dir().parent().unwrap_or(Path::new(".")).join("ai_config.json"))
}

/// 配置优先读 `MGS_AI_CONFIG`，否则读 `%APPDATA%/MainGodSpace/ai_config.json`。
/// 文件不存在 = 继续使用默认 fixture 脚本（不改变断网默认行为）。
/// 配置中的 `players` 是角色ID→provider，`kp` 是独立 provider；至少支持任意数量角色。
fn build_desktop_ai_source(
    data_dir: &Path,
    world_id: &str,
) -> Result<Option<Box<dyn DecisionSource>>, String> {
    if offline() { return Ok(None); }
    if sol_mode() {
        return Ok(Some(Box::new(RoutedDesktopSource::sol(data_dir, world_id)?)));
    }
    let path = ai_config_path();
    if !path.is_file() { return Ok(None); }
    let cfg: DesktopAiFile = serde_json::from_str(
        &std::fs::read_to_string(&path).map_err(|e| format!("{}：{}", path.display(), e))?
    ).map_err(|e| format!("{}：{}", path.display(), e))?;
    Ok(desktop_ai_from_config(data_dir, world_id, &cfg))
}

/// 单个成员缺少配置或密钥时由本地剧本接手，未配置 KP 时使用剧本旁白。
fn desktop_ai_from_config(
    data_dir: &Path, world_id: &str, cfg: &DesktopAiFile,
) -> Option<Box<dyn DecisionSource>> {
    let mut players = BTreeMap::new();
    for (role_id, spec) in &cfg.players {
        if let Ok(source) = build_gateway_source(data_dir, spec, cfg) {
            players.insert(role_id.clone(), source);
        }
    }
    let kp = cfg.kp.as_ref().and_then(|spec| build_gateway_source(data_dir, spec, cfg).ok());
    if players.is_empty() && kp.is_none() { return None }
    Some(Box::new(RoutedDesktopSource::new(world_id, players, kp)))
}

#[cfg(test)]
#[path = "session_ai_tests.rs"]
mod ai_tests;
