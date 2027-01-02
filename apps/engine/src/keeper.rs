//! D-027 的受约束 AI-KP：KP 只能在当前已解锁的剧本 beat 中选一个，并写公开旁白。
//! 它不能直接改 HP/物品/事实；状态变化仍由剧本声明的动作和 Engine 规则完成。

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::events::EventBuilder;
use crate::state::EngineState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeeperCatalog {
    pub schema_version: u32,
    pub keeper_version: String,
    #[serde(default)]
    pub worlds: std::collections::BTreeMap<String, KeeperWorld>,
}

/// 每位现场人物一席。这里只放本人可以知道的身份和答不上时的反应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Witness {
    pub seat: String,
    pub background: String,
    #[serde(default)]
    pub unknown: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeeperWorld {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub witnesses: std::collections::BTreeMap<String, Witness>,

    /// 由同一份序章提取。只告诉角色出发时知道的任务。
    #[serde(default)]
    pub assignment: String,
    /// 只供已上场轮回者本人阅读。不会进入场景、观众事件或 NPC 的见闻。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sealed_assignment: String,
    /// 本地角色必须亲闻这些已播事实才会调整取舍，仅用于夜巡。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub inferences: std::collections::BTreeMap<String, Vec<crate::night_shift::Reason>>,
    /// 离线演出按本人亲历的旧场记接话。未出现的条件永不投给角色。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub recollections: std::collections::BTreeMap<String, Vec<crate::night_shift::Recollection>>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub open_rewrites: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub incidents: Vec<crate::drama::Incident>,
    #[serde(default)]
    pub choices: Vec<Vec<String>>,
    #[serde(default)]
    pub lean: std::collections::BTreeMap<String, crate::drama::Lean>,
    #[serde(default)]
    pub evidence: std::collections::BTreeMap<String, String>,
    /// 对外演出的可见动词短句。只在结算通过后生成，绝不作为模型剧透。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub performance: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub opening_rooms: Vec<String>,
    #[serde(default)]
    pub parallel_rooms: Vec<String>,
    #[serde(default)]
    pub endings_on_failure: Vec<KeeperBeat>,
    #[serde(default)]
    pub fail_when: Vec<Vec<String>>,
    /// 有离线演出的剧本在无 KP 时直接使用已解锁的书面旁白。
    #[serde(default)]
    pub ensemble: bool,
    /// 剧本中一次性的操作。任一条件成立就收起选项，拒绝迟到的改写。
    #[serde(default)]
    pub close_rewrites: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub beats: Vec<KeeperBeat>,
    /// 仅用于通关动作当场结束的剧本。锁定结局后取第一条符合事实的尾声。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub epilogues: Vec<KeeperBeat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeeperBeat {
    /// 本幕实际在场者。音箱、对岸、柜内等只有声音的说话者不占用地面站位。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_present: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stage_exit: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stage_voice: String,
    /// npc 连续演完现场动作，partners 留给同室队员核对彼此的见闻。仅标记已经播出的场景。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub floor: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub memory_key: String,
    #[serde(default)]
    pub chapter: String,
    /// 可选：该剧情拍的插图 key；进入 KeeperBeatPlayed 事件供前端展示。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image_key: String,
    pub beat_id: String,
    pub title: String,
    /// 全部成立才进入候选；支持 objective:/clue:/item:/fact:/enemy_defeated:/
    /// keeper_beat:/all_alive、beat_fired:<beat_id>、missing_beat:<beat_id>
    /// 以及 round_gte:<n>、round_eq:<n>。
    #[serde(default)]
    pub trigger: Vec<String>,
    /// 给 KP 的表演/限制说明；这里的文字会进入模型上下文，所以不得写可泄漏的隐藏秘密。
    pub instruction: String,
    /// 模型超时、返回非法 beat_id 或空旁白时的确定性兜底。
    pub fallback_narration: String,
    /// 本地正文：剧本里写好的完整旁白。非空时引擎直接播出（不调模型写旁白），
    /// KP 只负责在候选里挑拍；为空时才由 KP 现写。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub local_narration: String,
    /// 时机由 KP 拍板：该拍进入候选后即使它是唯一候选也必须询问 KP，
    /// KP 可回 {"beat_id":"none"} 推迟到下回合。
    #[serde(default, skip_serializing_if = "is_false")]
    pub kp_decide: bool,
    /// 本拍播出时一并执行的状态效果（如 fact:S01:raiders_present=true）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<String>,
    /// 离线角色的公开台词与同行时的个人意图，不进入 KP 候选。
    #[serde(default)]
    pub dialogue: std::collections::BTreeMap<String, String>,
    /// 多人时向在场队友发问。答话须等下一回合听到真实的公开提问。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exchange: Option<crate::ensemble::dialogue::Exchange>,
    #[serde(default)]
    pub crossing: std::collections::BTreeMap<String, String>,
    /// 只有本队的剧本履历满足条件，才在这句已解锁的旁白之后读出回声。
    #[serde(default)]
    pub reunion: Option<Reunion>,
    /// 由现场已解锁的证据决定人物说法，未选的台词不进入主持提示和公开事件。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npc: Option<crate::ensemble::npc::Speaker>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reunion {
    pub visited: Vec<String>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeeperCandidate {
    pub beat_id: String,
    pub title: String,
    pub instruction: String,
    /// 该拍已备本地正文：选中后引擎直接播出，KP 无需写 narration。
    pub has_local: bool,
    /// 该拍的时机由 KP 决定，可回 {"beat_id":"none"} 推迟。
    pub kp_decide: bool,
    /// 本地正文预览（仅供 KP 判断是否该播）。
    #[serde(skip_serializing_if = "String::is_empty")]
    pub local_preview: String,
}

fn is_false(b: &bool) -> bool { !*b }

/// 执行剧情拍自带的状态效果。目前支持 fact:<scene>:<fact>=<value>（事实须在剧本中定义且可变）。
fn apply_beat_effects(
    state: &mut EngineState,
    events: &mut EventBuilder,
    beat: &KeeperBeat,
    corr: &str,
) {
    for effect in &beat.effects {
        if let Some(id) = effect.trim().strip_prefix("enemy_flee:") {
            crate::combat::flee_enemy(state, events, id.trim(), corr);
            continue;
        }
        let Some(spec) = effect.trim().strip_prefix("fact:") else { continue };
        let (target, value) = spec.split_once('=').unwrap_or((spec, "true"));
        let (scene_id, fact_id) = target.split_once(':').unwrap_or((target, ""));
        let Some(def) = state.world.scenes.iter()
            .find(|s| s.scene_id == scene_id)
            .and_then(|s| s.facts.iter().find(|f| f.fact_id == fact_id))
            .cloned() else { continue };
        if !def.mutable { continue; }
        let parsed = match value {
            "true" => json!(true),
            "false" => json!(false),
            other => other.parse::<i64>().map(|n| json!(n)).unwrap_or_else(|_| json!(other)),
        };
        if !def.allowed_values.is_empty() && !def.allowed_values.contains(&parsed) { continue; }
        state.facts.insert(format!("{scene_id}:{fact_id}"), parsed.clone());
        events.push("WorldFactChanged", Some("keeper"), None,
            json!({"scene_id": scene_id, "fact_id": fact_id, "fact_type": def.fact_type,
                "new": parsed, "beat_id": beat.beat_id}),
            "public", "program", state.round, corr, state.save_seq);
    }
}

/// 把一个剧情拍包成 KP 候选：本地正文就绪、可推迟、预览摘要都写进候选，供模型判断。
fn candidate_for(beat: &KeeperBeat, rewrite_original: bool) -> KeeperCandidate {
    let local = beat.local_narration.trim();
    let has_local = !local.is_empty();
    let instruction = if has_local {
        format!("[本地正文已备：选中后引擎原样播出，不需要你写旁白] {}", beat.instruction)
    } else if rewrite_original {
        format!("{} 保留原话、姓名、因果和物件，勿替队员行动或添加结果。此刻的公开剧本为「{}」",
            beat.instruction, beat.fallback_narration)
    } else {
        beat.instruction.clone()
    };
    KeeperCandidate {
        beat_id: beat.beat_id.clone(),
        title: beat.title.clone(),
        instruction,
        has_local,
        kp_decide: beat.kp_decide,
        local_preview: if has_local { local.chars().take(60).collect() } else { String::new() },
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct KeeperContext {
    pub round: u32,
    pub world_id: String,
    pub world_data_version: String,
    pub rules_version: String,
    /// opening = 回合开场的剧情拍选择；respond = 队员发言后 KP 决定是否补话。
    #[serde(default)]
    pub mode: String,
    pub summary: String,
    /// 全剧本简报：目标（含暗线）、全部场景、全部剧情拍与剧本概要。KP 是读过剧本的导演。
    #[serde(default)]
    pub script_brief: String,
    /// 本回合内公开事件的紧凑摘要，让 KP 看得见队员的言行再写旁白。
    #[serde(default)]
    pub recent: Vec<String>,
    pub candidates: Vec<KeeperCandidate>,
}

/// KP 回应模式的输出：speak=false 表示保持沉默。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct KeeperRespond {
    #[serde(default)]
    pub speak: bool,
    #[serde(default)]
    pub narration: String,
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeeperChoice {
    pub beat_id: String,
    #[serde(default)]
    pub narration: String,
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
}

pub fn default_keeper_catalog() -> KeeperCatalog {
    serde_json::from_str(include_str!("../../../data/keeper.json"))
        .expect("内置 keeper.json 解析失败")
}

pub fn load_keeper_catalog(data_dir: &Path) -> Result<KeeperCatalog, Vec<String>> {
    let raw = match std::fs::read_to_string(data_dir.join("keeper.json")) {
        Ok(raw) => raw,
        Err(e) => return Err(vec![format!("读取 keeper.json 失败：{e}")]),
    };
    let catalog: KeeperCatalog = serde_json::from_str(&raw)
        .map_err(|e| vec![format!("解析 keeper.json 失败：{e}")])?;
    let mut errs = Vec::new();
    if catalog.schema_version != 1 {
        errs.push("keeper: schema_version 必须为 1".into());
    }
    for (world_id, world) in &catalog.worlds {
        let mut ids = BTreeSet::new();
        let mut seats = BTreeSet::new();
        for (name, speaker) in &world.witnesses {
            if name.trim().is_empty() || speaker.background.trim().is_empty()
                || !speaker.seat.starts_with("witness_") || speaker.seat.len() <= 8
                || !speaker.seat.chars().all(|c|c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit())
                || !seats.insert(&speaker.seat)
                || !world.incidents.iter().any(|i| !i.asked.is_empty() && i.npc.as_ref().is_some_and(|n| &n.name==name))
            {
                errs.push(format!("keeper: {world_id} 的证人身份无效或重名 {name}"));
            }
        }
        for i in &world.incidents {
            if !world.witnesses.is_empty() && !i.asked.is_empty()
                && (i.knows.trim().is_empty() || !i.npc.as_ref().is_some_and(|p|world.witnesses.contains_key(&p.name))) {
                errs.push(format!("keeper: {world_id} 缺少本人的见闻或证人身份 {}", i.beat_id));
            }
            if !i.validate() || !ids.insert(i.beat_id.clone()) {
                errs.push(format!("keeper: {world_id} 的现场事件无效或重复 {}", i.beat_id));
            }
        }
        for beat in world.beats.iter().chain(&world.epilogues).chain(&world.endings_on_failure) {
            if beat.beat_id.trim().is_empty() || !ids.insert(beat.beat_id.clone()) {
                errs.push(format!("keeper: {world_id} 的 beat_id 重复或为空"));
            }
            if beat.trigger.is_empty() {
                errs.push(format!("keeper: {} 的 trigger 不能为空", beat.beat_id));
            }
            if beat.instruction.trim().is_empty() || beat.fallback_narration.trim().is_empty() {
                errs.push(format!("keeper: {} 缺少 instruction/fallback_narration", beat.beat_id));
            }
            if beat.npc.as_ref().is_some_and(|npc| !npc.valid()) {
                errs.push(format!("keeper: {} 的人物姓名、台词或条件为空", beat.beat_id));
            }
            if beat.exchange.as_ref().is_some_and(|e| !e.valid(beat, world)) {
                errs.push(format!("keeper: {} 的问答缺少独行台词、对象或有效答句", beat.beat_id));
            }
        }
        for i in &world.incidents {
            if i.after.as_ref().is_some_and(|id| !ids.contains(id) || id == &i.beat_id) {
                errs.push(format!("keeper: {world_id} 的事件 {} 引用了无效的起始时刻", i.beat_id));
            }
        }
        for (id, notes) in &world.recollections {
            if !world.beats.iter().any(|b| b.beat_id==*id && !b.dialogue.is_empty()) ||
                notes.is_empty() || notes.iter().any(|n| n.line.trim().is_empty() || n.seen.is_empty()
                    || n.seen.iter().any(|v| !ids.contains(v) || v==id)) {
                errs.push(format!("keeper: {world_id} 的个人见闻或答话无效 {id}"));
            }
        }
        let mut actions = BTreeSet::new();
        for group in &world.choices {
            if group.len() < 2 || group.iter().any(|a| a.is_empty() || !actions.insert(a)) {
                errs.push(format!("keeper: {world_id} 的互斥选择缺少动作或重复"));
            }
        }
    }
    if errs.is_empty() { Ok(catalog) } else { Err(errs) }
}

pub fn condition_holds(state: &EngineState, cond: &str) -> bool {
    if let Some(key) = cond.strip_prefix("night:") {
        return crate::night_shift::test(state,key);
    }
    if let Some(choices) = cond.strip_prefix("any:") {
        return choices.split('|').filter(|c| !c.is_empty() && !c.starts_with("any:"))
            .any(|c| condition_holds(state, c));
    }
    if let Some(id) = cond.strip_prefix("missing_beat:") {
        return !id.is_empty() && !state.keeper_fired.iter().any(|b| b == id);
    }
    if let Some(id) = cond.strip_prefix("beat_fired:") {
        return !id.is_empty() && state.keeper_fired.iter().any(|b| b == id);
    }
    if let Some(n) = cond.strip_prefix("round_lt:") {
        return n.parse::<u32>().is_ok_and(|n| state.round < n);
    }
    if let Some(spec) = cond.strip_prefix("elapsed:") {
        let Some((id, span)) = spec.split_once('=') else { return false };
        return crate::drama::elapsed(state, id).zip(span.parse::<u32>().ok())
            .is_some_and(|(r,n)| r >= n);
    }
    if let Some(spec) = cond.strip_prefix("at_least:").or_else(|| cond.strip_prefix("below:")) {
        let Some((key, cutoff))=spec.split_once('=') else {return false};
        let Some((scene, id))=key.split_once(':') else {return false};
        return state.fact_value(scene,id).and_then(serde_json::Value::as_i64)
            .zip(cutoff.parse::<i64>().ok())
            .is_some_and(|(value,cutoff)| if cond.starts_with("below:") {value < cutoff} else {value >= cutoff});
    }
    if let Some(scene) = cond.strip_prefix("all_here:") {
        let mut living = state.active_characters().filter(|c| c.alive).peekable();
        return living.peek().is_some() && living.all(|c| state.scene(&c.id).scene_id == scene);
    }
    if let Some(scene) = cond.strip_prefix("at_scene:") {
        return state.active_characters().any(|c| c.alive && state.scene(&c.id).scene_id == scene);
    }
    if let Some(id) = cond.strip_prefix("missing_clue:") {
        return !id.is_empty() && !state.clues.values().flatten().any(|c| c == id);
    }
    if let Some(id) = cond.strip_prefix("enemy_fled:") {
        return !id.is_empty() && crate::combat::enemy_fled(state, id);
    }
    if let Some(id) = cond.strip_prefix("enemy_alive:")
        .or_else(|| cond.strip_prefix("enemy_defeated:"))
        .or_else(|| cond.strip_prefix("enemy_wounded:"))
    {
        let Some(enemy) = state.combat_catalog.enemies.iter()
            .find(|e| e.enemy_id == id && e.world_id == state.world.world_id) else {
            return false;
        };
        if cond.starts_with("enemy_defeated:") {
            return crate::combat::enemy_current_hp(state, id) <= 0;
        }
        // alive / wounded 只认“已登场”的敌人：未登场的敌人不算在场。
        if !crate::combat::enemy_engaged(state, id) { return false }
        let hp = crate::combat::enemy_current_hp(state, id);
        if cond.starts_with("enemy_wounded:") { return hp < enemy.max_hp; }
        return true;
    }
    if let Some(n) = cond.strip_prefix("round_gte:") {
        return n.parse::<u32>().is_ok_and(|n| state.round >= n);
    }
    if let Some(n) = cond.strip_prefix("round_eq:") {
        return n.parse::<u32>().is_ok_and(|n| state.round == n);
    }
    if let Some(id) = cond.strip_prefix("objective:") {
        return state.objectives_completed.iter().any(|o| o == id);
    }
    state.objective_condition_holds(cond)
}

/// 当前所有可选的 KP beat；空 = 这一回合不调用 KP。
/// KP_FILL 约定：剧本数据里可定义 beat_id 为 KP_FILL 的收尾拍（trigger 用永不成立的条件），
/// 当常规候选为空且本回合尚未播过收尾拍时，引擎自动把它作为唯一候选，保证 KP 每回合都有开口机会。
pub fn context_for(state: &EngineState, cycle: &[maingodspace_core::model::EventEntry]) -> Option<KeeperContext> {
    let world = state.keeper_catalog.worlds.get(&state.world.world_id)?;
    // 中断时可能已经存下本轮旁白；恢复到广播阶段也不得再抢播下一拍。
    if crate::drama::serial(state) && world.beats.iter()
        .any(|b| crate::drama::elapsed(state,&b.beat_id) == Some(0)) {
        return None
    }
    let mut candidates: Vec<KeeperCandidate> = world.beats.iter()
        .filter(|beat| !state.keeper_fired.iter().any(|id| id == &beat.beat_id))
        .filter(|beat| beat.trigger.iter().all(|c| condition_holds(state, c)))
        .map(|beat| candidate_for(beat, world.ensemble || crate::classic::supports(&state.world.world_id)))
        .collect();
    // 自由收尾拍：无常规候选时兜底，让 KP 不再整回合沉默。
    if candidates.is_empty()
        && world.beats.iter().any(|b| b.beat_id == "KP_FILL")
        && !cycle.iter().any(|e| e.event_type == "KeeperBeatPlayed"
            && e.payload["beat_id"] == "KP_FILL")
    {
        if let Some(fill) = world.beats.iter().find(|b| b.beat_id == "KP_FILL") {
            candidates.push(candidate_for(fill, world.ensemble || crate::classic::supports(&state.world.world_id)));
        }
    }
    if candidates.is_empty() { return None; }
    let clues: BTreeSet<String> = state.clues.values().flatten().cloned().collect();
    let mut summary = format!(
        "第 {} 回合，当前世界「{}」。已完成目标：{:?}。已发现线索：{:?}。",
        state.round, state.world.name, state.objectives_completed, clues
    );
    if let Some(line) = combat_status_line(state) { summary.push_str(&line); }
    let recent = recent_lines(cycle, false);
    let script_brief = build_script_brief(state);
    Some(KeeperContext {
        round: state.round,
        world_id: state.world.world_id.clone(),
        world_data_version: state.world.world_data_version.clone(),
        rules_version: state.rules.rules_version.clone(),
        mode: "opening".into(),
        summary,
        script_brief,
        recent,
        candidates,
    })
}

/// KP 回应上下文：队员说完话之后，KP 决定是否补一句（NPC 回应、氛围转折、新钩子）。
/// 候选恒空——回应不经过剧情拍选择，旁白由 KP 依 recent 即兴产出。
pub fn context_for_respond(state: &EngineState, cycle: &[maingodspace_core::model::EventEntry]) -> Option<KeeperContext> {
    if state.keeper_catalog.worlds.get(&state.world.world_id).is_none() { return None; }
    // 本回合已经有人说过话才有回应的必要。
    let spoke = cycle.iter().any(|e| e.round_id == state.round
        && e.event_type == "CommunicationSent" && e.visibility == "public");
    if !spoke { return None; }
    let clues: BTreeSet<String> = state.clues.values().flatten().cloned().collect();
    let mut summary = format!(
        "第 {} 回合，当前世界「{}」。回应模式：队员刚说完话，决定是否补话。已完成目标：{:?}。已发现线索：{:?}。",
        state.round, state.world.name, state.objectives_completed, clues
    );
    if let Some(line) = combat_status_line(state) { summary.push_str(&line); }
    Some(KeeperContext {
        round: state.round,
        world_id: state.world.world_id.clone(),
        world_data_version: state.world.world_data_version.clone(),
        rules_version: state.rules.rules_version.clone(),
        mode: "respond".into(),
        summary,
        script_brief: build_script_brief(state),
        recent: recent_lines(cycle, true),
        candidates: Vec::new(),
    })
}

/// 当前世界仍存活的敌人摘要。KP 必须知道战斗还没演完，不能提前写离场或下一场景。
fn combat_status_line(state: &EngineState) -> Option<String> {
    let mut out = Vec::new();
    for enemy in state.combat_catalog.enemies.iter()
        .filter(|e| e.world_id == state.world.world_id)
    {
        let hp = crate::combat::enemy_current_hp(state, &enemy.enemy_id);
        let here = state.active_characters().any(|c|
            c.alive && state.scene(&c.id).scene_id == enemy.scene_id);
        if crate::combat::enemy_engaged(state, &enemy.enemy_id) && here {
            let scene_name = state.world.scenes.iter()
                .find(|s| s.scene_id == enemy.scene_id)
                .map(|s| s.name.as_str()).unwrap_or(enemy.scene_id.as_str());
            out.push(format!("{}（{}，体力 {}/{}）", enemy.name, scene_name, hp, enemy.max_hp));
        }
    }
    if out.is_empty() { None } else {
        Some(format!(
            "场上存活敌人（战斗未结束，禁止写敌人退走/被击倒、队伍离场或抵达新地点）：{}。",
            out.join("；")
        ))
    }
}

/// 全剧本简报：KP 是导演，必须读过整本。只给结构化事实，不给台词级剧透。
fn build_script_brief(state: &EngineState) -> String {
    let mut b = String::new();
    b.push_str(&format!("剧本「{}」。\n", state.world.name));
    let objs: Vec<String> = state.world.objectives.iter().map(|o| {
        let done = state.objectives_completed.iter().any(|id| id == &o.objective_id);
        let desc: String = o.description.chars().take(60).collect();
        format!("{}{}（{}）", if o.hidden { "[暗线]" } else { "" }, desc,
            if done { "已完成" } else { "进行中" })
    }).collect();
    if !objs.is_empty() { b.push_str("目标："); b.push_str(&objs.join("；")); b.push('\n'); }
    b.push_str("场景：\n");
    for s in &state.world.scenes {
        let here = state.active_characters().any(|c| c.alive && state.scene(&c.id).scene_id == s.scene_id);
        let desc: String = s.description.chars().take(70).collect();
        b.push_str(&format!("- {}（{}）{}：{}\n", s.name, s.scene_id,
            if here { "【当前】" } else { "" }, desc));
    }
    if let Some(w) = state.keeper_catalog.worlds.get(&state.world.world_id) {
        let assignment = w.assignment.trim();
        if !assignment.is_empty() {
            let a: String = assignment.chars().take(400).collect();
            b.push_str(&format!("剧本概要：{a}\n"));
        }
        b.push_str("剧情拍（编号=标题｜触发｜导演指令）：\n");
        for beat in w.beats.iter().chain(&w.epilogues) {
            let fired = if state.keeper_fired.contains(&beat.beat_id) { "【已播】" } else { "" };
            let local = if !beat.local_narration.trim().is_empty() { "【本地正文】" } else { "" };
            let decide = if beat.kp_decide { "【可推迟】" } else { "" };
            let inst: String = beat.instruction.chars().take(80).collect();
            b.push_str(&format!("- {}={}｜触发 {}｜{}{}{}{}\n", beat.beat_id, beat.title,
                beat.trigger.join(","), inst, fired, local, decide));
        }
    }
    b
}

/// 从公开事件里抽 KP 能看见的言行摘要（时间正序，每条截 90 字）。
/// round_only=true 只取本回合（回应模式，最多 24 条），否则取最近 12 条（开场模式）。
fn recent_lines(cycle: &[maingodspace_core::model::EventEntry], round_only: bool) -> Vec<String> {
    use maingodspace_core::model::EventEntry;
    let interesting = |e: &EventEntry| matches!(e.event_type.as_str(),
        "CommunicationSent" | "KeeperBeatPlayed" | "WorldAdvanced" | "CheckResolved"
        | "DamageApplied" | "EnemyDamaged" | "WorldFactChanged" | "ActionSubmitted");
    let limit = if round_only { 24 } else { 12 };
    let picked: Vec<&EventEntry> = cycle.iter()
        .filter(|e| e.visibility == "public" && interesting(e))
        .filter(|e| !round_only || e.round_id == cycle.iter().map(|x| x.round_id).max().unwrap_or(0))
        .collect();
    let taken: Vec<&EventEntry> = picked.iter().rev().take(limit).copied().collect();
    taken.iter().rev().filter_map(|e| {
        let p = &e.payload;
        let body = p["body"].as_str()
            .or_else(|| p["narration"].as_str())
            .or_else(|| p["action_name"].as_str())
            .or_else(|| p["description"].as_str())
            .unwrap_or_default();
        if body.is_empty() { return None; }
        let who = e.actor_id.as_deref().unwrap_or("世界");
        let text: String = body.chars().take(90).collect();
        Some(format!("R{} {}( {} )：{}", e.round_id, e.event_type, who, text))
    })
    .collect()
}

/// 开局和中途分路均按本轮实际位置选镜头。先用同一时刻的状态挑好各处场记，
/// 再一起播出，乙屋不因排在甲屋后面而提前拿到甲屋本轮才发生的事。
pub(crate) fn paired_scenes(state: &mut EngineState, events: &mut EventBuilder) {
    let Some(script) = crate::ensemble::script(state) else { return };
    if !crate::drama::serial(state)
        || (script.opening_rooms.len()<2 && !crate::drama::local_cast(state)) { return }
    let Some(context)=context_for(state, events.current_cycle()) else {return};
    let mut booked=BTreeSet::new();
    let mut selected=Vec::new();
    for c in &context.candidates {
        let place=script.beats.iter().find(|b| b.beat_id==c.beat_id)
            .and_then(|b| b.trigger.iter().find_map(|t| t.strip_prefix("at_scene:")));
        let Some(room)=place else { continue };
        if booked.insert(room) { selected.push(c.clone()); }
    }
    if selected.len()<2 { return }
    for scene in selected {
        let ctx=KeeperContext{candidates:vec![scene.clone()],..context.clone()};
        apply_choice(state,events,&ctx,Ok(None),&format!("r{}-parallel-{}",state.round,scene.beat_id));
    }
}

/// 校验 KP 的输出并在合法时写一条 KeeperBeatPlayed。
/// Ok(None) = 这个来源不启用 KP。两部首发剧本和声明 ensemble 的剧本使用书面旁白；
/// 只有“明确返回了非法选择”或来源报错才写拒绝并 fallback，不让世界卡死。
pub fn apply_choice(
    state: &mut EngineState,
    events: &mut EventBuilder,
    context: &KeeperContext,
    result: Result<Option<KeeperChoice>, String>,
    corr: &str,
) -> bool {
    // 可推迟拍（kp_decide）不作为失败兜底：KP 没选它，就不该由引擎替它现身。
    let fallback_id = context.candidates.iter().find(|c| !c.kp_decide).map(|c| c.beat_id.clone());
    // KP 明确“此刻不播”（只当候选里存在可推迟拍时合法）：静默返回，下回合再问。
    if let Ok(Some(choice)) = &result {
        if choice.beat_id == "none" && context.candidates.iter().any(|c| c.kp_decide) {
            return false;
        }
    }
    let mut from_ai = false;
    let chosen: KeeperChoice = match result {
        Ok(Some(choice))
            if context.candidates.iter().any(|c| c.beat_id == choice.beat_id) =>
        {
            from_ai = true;
            choice
        }
        Ok(None) if crate::classic::supports(&context.world_id)
            || crate::ensemble::script(state).is_some() => {
            let Some(beat_id) = fallback_id else { return false };
            KeeperChoice { beat_id, ..Default::default() }
        }
        Ok(None) => return false,
        other => {
            let reason = match other {
                Ok(Some(choice)) => format!("KP 选择了不在当前候选中的 beat：{}", choice.beat_id),
                Ok(None) => unreachable!("分派前已处理 Ok(None)"),
                Err(e) => e,
            };
            events.push(
                "KeeperBeatRejected",
                Some("keeper"),
                fallback_id.as_deref(),
                json!({"reason": reason}),
                "main_god_only",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            let Some(id) = fallback_id else { return false };
            KeeperChoice { beat_id: id, narration: String::new(), input_tokens: 0, output_tokens: 0 }
        }
    };
    let Some(beat) = state.keeper_catalog.worlds.get(&context.world_id)
        .and_then(|w| w.beats.iter().find(|b| b.beat_id == chosen.beat_id))
        .cloned()
    else { return false; };
    // 本地正文优先：剧本写了本地正文就直接原样播出，KP 的改写稿不采用；
    // 只有没写本地正文的拍（如 KP_FILL / KP_REPLY）才用模型现写的旁白。
    let local = beat.local_narration.trim();
    if !local.is_empty() { from_ai = false; }
    let mut narration = if !local.is_empty() {
        local.to_string()
    } else {
        floor_text(&chosen.narration, &beat.fallback_narration)
    };
    if let Some(reunion) = &beat.reunion {
        if !reunion.visited.is_empty()
            && reunion.visited.iter().all(|w| state.scenarios_played.contains(w))
        {
            narration.push_str("\n\n");
            narration.push_str(&reunion.text);
        }
    }
    let mut payload = json!({
        "beat_id": beat.beat_id,
        "title": beat.title,
        "narration": narration,
        "source": if from_ai { "ai" } else { "script_fallback" }
    });
    if !beat.image_key.is_empty() { payload["image_key"] = json!(beat.image_key); }
    // 本地事件写入事发房间。队员在别处时，不能补听 NPC 的话。
    // 未注明场景的全队广播保留全局可听性。
    let scene = beat.trigger.iter().find_map(|c| c.strip_prefix("at_scene:")).or_else(|| {
        if state.world.world_id != "零点退房" { return None; }
        let clue = beat.trigger.iter().find_map(|c| c.strip_prefix("clue:"))?;
        events.current_cycle().iter().rev().find(|e| e.event_type == "WorldFactChanged"
            && e.visibility == "public" && e.payload["clue_id"] == clue)
            .and_then(|e| e.payload["scene_id"].as_str())
    });
    if let Some(room) = scene { payload["scene_id"] = json!(room); }
    if crate::drama::local_cast(state) { stage_directions(&beat,&mut payload); }
    if narration.contains("〔经手·") {
        payload["narration"]=json!(crate::drama::narrated(state,&narration,scene));
    }
    if let Some(npc) = &beat.npc {
        npc.speak(state, &mut payload);
    }
    if matches!(beat.floor.as_str(), "npc" | "partners") && crate::drama::case_play(state) && scene.is_some() {
        payload["floor"] = json!(beat.floor);
    }
    crate::drama::field_record(state,&mut payload,&beat.note,&beat.memory_key);
    if !beat.chapter.is_empty() { payload["chapter"] = json!(beat.chapter); }
    crate::drama::remember(state,&beat.beat_id);
    crate::night_shift::witness(state,&beat.beat_id,scene);
    state.keeper_fired.push(beat.beat_id.clone());
    // Token 计数：模型来源在此累计；剧本 fallback 为 0。
    state.input_tokens = state.input_tokens.saturating_add(chosen.input_tokens);
    state.output_tokens = state.output_tokens.saturating_add(chosen.output_tokens);
    events.push(
        "KeeperBeatPlayed",
        Some("keeper"),
        Some(&beat.beat_id),
        payload,
        "public",
        if from_ai { "ai_intent" } else { "program" },
        state.round,
        corr,
        state.save_seq,
    );
    // 剧情拍自带的状态效果（如登场拍激活敌人）与旁白同一步落地；事件顺序：先旁白、后生效。
    apply_beat_effects(state, events, &beat, corr);
    // 敌人登场的同一步做一次被动察觉（仅在启用信息总线的剧本里生效）。
    crate::combat::settle_enemy_intel(state, events, corr);
    state.refresh_objectives();
    // 新版把最后一次广播也交给同一回合的存档与结算，防止跳过收入和尾声。
    if !crate::drama::serial(state) { state.lock_world_end(); }
    true
}

/// 首发本点亮塔灯或封住仪式的同一回合便会结束，没有下一轮广播。
/// 这里不再提出意图、掷骰或改目标，只把已确定的后果念完。终幕从不进入主持候选。
pub(crate) fn play_epilogue(state: &mut EngineState, events: &mut EventBuilder) {
    let Some(record) = state.world_ended.as_ref() else { return };
    let Some(script) = state.keeper_catalog.worlds.get(&state.world.world_id) else { return };
    let endings = match record.reason.as_str() {
        "world_cleared" => &script.epilogues,
        "world_failed" | "all_dead" => &script.endings_on_failure,
        _ => return,
    };
    if endings.iter().any(|b| state.keeper_fired.contains(&b.beat_id)) { return; }
    let Some(beat) = endings.iter()
        .find(|b| b.trigger.iter().all(|c| condition_holds(state, c))) else { return };
    let mut payload = json!({
        "beat_id": beat.beat_id,
        "title": beat.title,
        "narration": beat.fallback_narration,
        "source": "script_fallback"
    });
    if !beat.image_key.is_empty() { payload["image_key"] = json!(beat.image_key); }
    if let Some(npc) = &beat.npc {
        npc.speak(state, &mut payload);
    }
    if crate::drama::local_cast(state) {
        let room=beat.trigger.iter().find_map(|c| c.strip_prefix("at_scene:"));
        if let Some(place)=room { payload["scene_id"]=json!(place); }
        stage_directions(beat,&mut payload);
        if let Some(body)=payload["narration"].as_str().filter(|b| b.contains("〔经手·")) {
            payload["narration"]=json!(crate::drama::narrated(state,body,room));
        }
    }
    crate::drama::field_record(state,&mut payload,&beat.note,&beat.memory_key);
    if !beat.chapter.is_empty() { payload["chapter"] = json!(beat.chapter); }
    payload["epilogue"] = json!(true);
    state.keeper_fired.push(beat.beat_id.clone());
    events.push("KeeperBeatPlayed", Some("keeper"), Some(&beat.beat_id), payload,
        "public", "program", state.round, &format!("r{}-epilogue", state.round), state.save_seq);
}

fn stage_directions(beat:&KeeperBeat, p:&mut serde_json::Value) {
    if let Some(names)=&beat.stage_present { p["stage_present"]=json!(names); }
    if !beat.stage_exit.is_empty() { p["stage_exit"]=json!(beat.stage_exit); }
    if !beat.stage_voice.is_empty() { p["stage_voice"]=json!(beat.stage_voice); }
}

fn floor_text(narration: &str, fallback: &str) -> String {
    let normalized: String = narration.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() { fallback.to_string() } else { normalized.chars().take(600).collect() }
}
