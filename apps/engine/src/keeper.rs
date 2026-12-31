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
    pub beat_id: String,
    pub title: String,
    /// 全部成立才进入候选；支持 objective:/clue:/item:/fact:/enemy_defeated:/
    /// keeper_beat:/all_alive 以及 round_gte:<n>、round_eq:<n>。
    #[serde(default)]
    pub trigger: Vec<String>,
    /// 给 KP 的表演/限制说明；这里的文字会进入模型上下文，所以不得写可泄漏的隐藏秘密。
    pub instruction: String,
    /// 模型超时、返回非法 beat_id 或空旁白时的确定性兜底。
    pub fallback_narration: String,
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
}

#[derive(Debug, Clone, Serialize)]
pub struct KeeperContext {
    pub round: u32,
    pub world_id: String,
    pub world_data_version: String,
    pub rules_version: String,
    pub summary: String,
    pub candidates: Vec<KeeperCandidate>,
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
    if let Some(id) = cond.strip_prefix("enemy_alive:")
        .or_else(|| cond.strip_prefix("enemy_defeated:"))
        .or_else(|| cond.strip_prefix("enemy_wounded:"))
    {
        let Some(enemy) = state.combat_catalog.enemies.iter()
            .find(|e| e.enemy_id == id && e.world_id == state.world.world_id) else {
            return false;
        };
        let hp = crate::combat::enemy_current_hp(state, id);
        return if cond.starts_with("enemy_wounded:") {
            hp > 0 && hp < enemy.max_hp
        } else if cond.starts_with("enemy_alive:") {
            hp > 0
        } else {
            hp <= 0
        };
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
pub fn context_for(state: &EngineState) -> Option<KeeperContext> {
    let world = state.keeper_catalog.worlds.get(&state.world.world_id)?;
    // 中断时可能已经存下本轮旁白；恢复到广播阶段也不得再抢播下一拍。
    if crate::drama::serial(state) && world.beats.iter()
        .any(|b| crate::drama::elapsed(state,&b.beat_id) == Some(0)) {
        return None
    }
    let candidates: Vec<KeeperCandidate> = world.beats.iter()
        .filter(|beat| !state.keeper_fired.iter().any(|id| id == &beat.beat_id))
        .filter(|beat| beat.trigger.iter().all(|c| condition_holds(state, c)))
        .map(|beat| KeeperCandidate {
            beat_id: beat.beat_id.clone(),
            title: beat.title.clone(),
            instruction: if world.ensemble || crate::classic::supports(&state.world.world_id) {
                format!("{} 保留原话、姓名、因果和物件，勿替队员行动或添加结果。此刻的公开剧本为「{}」",
                    beat.instruction, beat.fallback_narration)
            } else {
                beat.instruction.clone()
            },
        })
        .collect();
    if candidates.is_empty() { return None; }
    let clues: BTreeSet<String> = state.clues.values().flatten().cloned().collect();
    let summary = format!(
        "第 {} 回合，当前世界「{}」。已完成目标：{:?}。已发现线索：{:?}。",
        state.round, state.world.name, state.objectives_completed, clues
    );
    Some(KeeperContext {
        round: state.round,
        world_id: state.world.world_id.clone(),
        world_data_version: state.world.world_data_version.clone(),
        rules_version: state.rules.rules_version.clone(),
        summary,
        candidates,
    })
}

/// 开局和中途分路均按本轮实际位置选镜头。先用同一时刻的状态挑好各处场记，
/// 再一起播出，乙屋不因排在甲屋后面而提前拿到甲屋本轮才发生的事。
pub(crate) fn paired_scenes(state: &mut EngineState, events: &mut EventBuilder) {
    let Some(script) = crate::ensemble::script(state) else { return };
    if !crate::drama::serial(state)
        || (script.opening_rooms.len()<2 && !crate::drama::local_cast(state)) { return }
    let Some(context)=context_for(state) else {return};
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
    let fallback_id = context.candidates.first().map(|c| c.beat_id.clone());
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
    let mut narration = floor_text(&chosen.narration, &beat.fallback_narration);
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
