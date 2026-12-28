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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeeperWorld {
    #[serde(default)]
    pub beats: Vec<KeeperBeat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeeperBeat {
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
        for beat in &world.beats {
            if beat.beat_id.trim().is_empty() || !ids.insert(beat.beat_id.clone()) {
                errs.push(format!("keeper: {world_id} 的 beat_id 重复或为空"));
            }
            if beat.trigger.is_empty() {
                errs.push(format!("keeper: {} 的 trigger 不能为空", beat.beat_id));
            }
            if beat.instruction.trim().is_empty() || beat.fallback_narration.trim().is_empty() {
                errs.push(format!("keeper: {} 缺少 instruction/fallback_narration", beat.beat_id));
            }
        }
    }
    if errs.is_empty() { Ok(catalog) } else { Err(errs) }
}

pub fn condition_holds(state: &EngineState, cond: &str) -> bool {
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
    let candidates: Vec<KeeperCandidate> = world.beats.iter()
        .filter(|beat| !state.keeper_fired.iter().any(|id| id == &beat.beat_id))
        .filter(|beat| beat.trigger.iter().all(|c| condition_holds(state, c)))
        .map(|beat| KeeperCandidate {
            beat_id: beat.beat_id.clone(),
            title: beat.title.clone(),
            instruction: beat.instruction.clone(),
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

/// 校验 KP 的输出并在合法时写一条 KeeperBeatPlayed。
/// Ok(None) = 这个来源不启用 KP（例如普通 fixture 脚本），直接不写事件；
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
    let narration = floor_text(&chosen.narration, &beat.fallback_narration);
    state.keeper_fired.push(beat.beat_id.clone());
    // Token 计数：模型来源在此累计；剧本 fallback 为 0。
    state.input_tokens = state.input_tokens.saturating_add(chosen.input_tokens);
    state.output_tokens = state.output_tokens.saturating_add(chosen.output_tokens);
    events.push(
        "KeeperBeatPlayed",
        Some("keeper"),
        Some(&beat.beat_id),
        json!({
            "beat_id": beat.beat_id,
            "title": beat.title,
            "narration": narration,
            "source": if from_ai { "ai" } else { "script_fallback" }
        }),
        "public",
        if from_ai { "ai_intent" } else { "program" },
        state.round,
        corr,
        state.save_seq,
    );
    state.refresh_objectives();
    state.lock_world_end();
    true
}

fn floor_text(narration: &str, fallback: &str) -> String {
    let normalized: String = narration.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() { fallback.to_string() } else { normalized.chars().take(600).collect() }
}
