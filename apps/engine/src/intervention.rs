// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 3.4 / 9.5 免死弹窗队列、倒计时与决策幂等（验收 38 / 49 / 51）。
//! 弹窗队列与 handled_decision_ids 与 phase 写在同一份存档快照，恢复后不重算、不重复扣费。

use maingodspace_core::model::Phase;
use serde::{Deserialize, Serialize};

use crate::events::EventBuilder;
use crate::state::EngineState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterventionChoice {
    Intervene,
    Decline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterventionDecision {
    pub decision_id: String,
    pub character_id: String,
    pub choice: InterventionChoice,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InterventionResponse {
    Decision(InterventionDecision),
    /// 60 秒无应答按不干预处理。
    Timeout,
    /// 加载或退出请求。保留待答队列和倒计时，不能替玩家决定。
    Suspend { remaining_seconds: f64 },
    /// 模拟玩家决策落盘后进程强杀：调用方返回错误，重启后从存档恢复。
    CrashAfterSave,
}

/// 玩家干预决策源；桌面 UI（P7）与断网验收测试实现同一 trait。
pub trait InterventionSource {
    fn decide(
        &mut self,
        character_id: &str,
        decision_id: &str,
        remaining_seconds: f64,
    ) -> InterventionResponse;
}

pub fn decision_id_for(round: u32, character_id: &str) -> String {
    format!("decision-r{}-{}", round, character_id)
}

// 伤害结算本身已写入 CharacterDied。拒绝救援、超时及额度耗尽只是同一次
// 死亡的最终处理，不能再次记一条死亡。兼容没有原始伤害事件的旧存档。
fn record_death(state: &mut EngineState, events: &mut EventBuilder, id: &str, cause: serde_json::Value, corr: &str) {
    if events.current_cycle().iter().rev().take_while(|e| e.round_id == state.round)
        .any(|e| e.event_type == "CharacterDied" && e.actor_id.as_deref() == Some(id)) {
        return;
    }
    state.deaths_this_world = state.deaths_this_world.saturating_add(1);
    events.push("CharacterDied",Some(id),None,cause,"public","program",state.round,corr,state.save_seq);
}

/// 伤害结算后出现濒死角色时入队；按 character_id 顺序逐个弹窗，一次只弹一个。
pub fn prompt_death_if_needed(
    state: &mut EngineState,
    events: &mut EventBuilder,
    character_id: &str,
    correlation_id: &str,
) -> Option<String> {
    let death_override_used = state.death_override_used;
    let max_death_override = state.constants.interventions.death_override_per_world_max;
    let c = state.character(character_id)?;
    // 伤害结算后 HP 归 0 那一刻即触发（此时 alive 可能已被伤害效果置 false）。
    if c.status.hp > 0 || !state.in_lineup(character_id) {
        return None;
    }
    // 免死额度或总干预额度已用尽则正常死亡，不再弹窗（9.1 / 9.5 / 验收 49）。
    let total_exhausted = state.interventions_used >= state.constants.interventions.per_world_limit
        && !state.constants.interventions.allow_over_limit;
    if death_override_used >= max_death_override || total_exhausted {
        if let Some(c) = state.character_mut(character_id) {
            c.alive = false;
        }
        record_death(state, events, character_id,
            serde_json::json!({"cause":"damage","death_override_quota_exhausted":true,"intervention_quota_exhausted":total_exhausted}), correlation_id);
        return None;
    }
    let decision_id = decision_id_for(state.round, character_id);
    if state.handled_decision_ids.contains(&decision_id) {
        events.push("DuplicateDecisionIgnored", Some(character_id), None,
            serde_json::json!({"decision_id": decision_id, "reason": "already_handled"}),
            "public", "system", state.round, correlation_id, state.save_seq);
        return None;
    }
    if state.pending_prompts.iter().any(|p| p == character_id) {
        return Some(decision_id);
    }
    // 濒死待裁决期间视为存活，避免队列未清空时提前判 all_dead。
    if let Some(c) = state.character_mut(character_id) {
        c.alive = true;
    }
    state.pending_prompts.push(character_id.to_string());
    state.pending_prompts.sort();
    state.intervention_clock_remaining = f64::from(state.constants.intervention_clock.prompt_timeout_seconds);
    if state.phase == Phase::Resolve {
        state.phase = Phase::AwaitingIntervention;
    }
    let queue_position = state.pending_prompts.iter().position(|p| p == character_id).unwrap_or(0) + 1;
    events.push("InterventionPrompted", Some(character_id), None,
        serde_json::json!({
            "decision_id": decision_id,
            "character_id": character_id,
            "remaining_seconds": state.intervention_clock_remaining,
            "queue_position": queue_position,
            "queue_size": state.pending_prompts.len()
        }),
        "public", "system", state.round, correlation_id, state.save_seq);
    Some(decision_id)
}

/// 3.4 决策幂等：同一 decision_id 再次到达直接忽略并写 DuplicateDecisionIgnored，
/// 不得重复扣神力、重复加干预次数、重复弹窗。
pub fn apply_intervention_decision(
    state: &mut EngineState,
    events: &mut EventBuilder,
    decision: &InterventionDecision,
    correlation_id: &str,
) -> Result<(), String> {
    if state.handled_decision_ids.contains(&decision.decision_id) {
        events.push("DuplicateDecisionIgnored", Some(&decision.character_id), None,
            serde_json::json!({"decision_id": decision.decision_id, "reason": "already_handled"}),
            "public", "system", state.round, correlation_id, state.save_seq);
        return Ok(());
    }
    if state.pending_prompts.first().map(String::as_str) != Some(decision.character_id.as_str()) {
        return Err(format!("弹窗队列首位为 {:?}，不接受角色 {} 的决策",
            state.pending_prompts.first(), decision.character_id));
    }
    let price = state.constants.interventions.death_override;
    let max_total = state.constants.interventions.per_world_limit;
    let max_override = state.constants.interventions.death_override_per_world_max;
    let death_override_used = state.death_override_used;
    let (round, save_seq) = (state.round, state.save_seq);
    let allow = decision.choice == InterventionChoice::Intervene
        && state.interventions_used < max_total
        && death_override_used < max_override
        && state.treasury.vault_balance >= price
        && state.treasury.run_available >= price;
    match (decision.choice, allow) {
        (InterventionChoice::Intervene, true) => {
            state.treasury.vault_balance -= price;
            state.treasury.run_available -= price;
            state.treasury.run_spent += price;
            state.interventions_used += 1;
            let used = death_override_used + 1;
            state.death_override_used = used;
            if let Some(c) = state.character_mut(&decision.character_id) {
                c.status.hp = 1;
                c.alive = true;
            }
            events.push("InterventionUsed", Some(&decision.character_id), None,
                serde_json::json!({
                    "decision_id": decision.decision_id,
                    "cost": price,
                    "hp_after": 1,
                    "vault_balance": state.treasury.vault_balance,
                    "run_available": state.treasury.run_available,
                    "run_spent": state.treasury.run_spent,
                    "interventions_used": state.interventions_used,
                    "death_override_used": used
                }),
                "public", "player_intervention", round, correlation_id, save_seq);
            events.push("InterventionDecided", Some(&decision.character_id), None,
                serde_json::json!({"decision_id": decision.decision_id, "choice": "intervene"}),
                "public", "player_intervention", round, correlation_id, save_seq);
            // 其他角色只看到客观异常现象，不知道主神干预原因或代价。
            events.push("WorldAdvanced", Some(&decision.character_id), None,
                serde_json::json!({"anomaly": "他被什么东西拽回来了", "character_id": decision.character_id}),
                "public", "program", round, correlation_id, save_seq);
        }
        (choice, _) => {
            if let Some(c) = state.character_mut(&decision.character_id) {
                c.status.hp = 0;
                c.alive = false;
            }
            events.push("InterventionDecided", Some(&decision.character_id), None,
                serde_json::json!({
                    "decision_id": decision.decision_id,
                    "choice": if choice == InterventionChoice::Intervene { "intervene_denied" } else { "decline" }
                }),
                "public", "player_intervention", round, correlation_id, save_seq);
            record_death(state, events, &decision.character_id, serde_json::json!({"cause":"death_override_declined"}), correlation_id);
        }
    }
    state.pending_prompts.remove(0);
    state.handled_decision_ids.push(decision.decision_id.clone());
    state.intervention_clock_remaining = f64::from(state.constants.intervention_clock.prompt_timeout_seconds);
    Ok(())
}

/// 9.5 60 秒无应答按不干预处理并写 InterventionTimedOut。
pub fn apply_intervention_timeout(
    state: &mut EngineState,
    events: &mut EventBuilder,
    character_id: &str,
    correlation_id: &str,
) {
    let decision_id = decision_id_for(state.round, character_id);
    let (round, save_seq) = (state.round, state.save_seq);
    if let Some(c) = state.character_mut(character_id) {
        c.status.hp = 0;
        c.alive = false;
    }
    let timeout_seconds = state.constants.intervention_clock.prompt_timeout_seconds;
    events.push("InterventionTimedOut", Some(character_id), None,
        serde_json::json!({"decision_id": decision_id, "character_id": character_id, "timeout_seconds": timeout_seconds}),
        "public", "system", round, correlation_id, save_seq);
    record_death(state, events, character_id, serde_json::json!({"cause":"intervention_timeout"}), correlation_id);
    state.pending_prompts.retain(|p| p != character_id);
    if !state.handled_decision_ids.contains(&decision_id) {
        state.handled_decision_ids.push(decision_id);
    }
    state.intervention_clock_remaining = f64::from(state.constants.intervention_clock.prompt_timeout_seconds);
}
