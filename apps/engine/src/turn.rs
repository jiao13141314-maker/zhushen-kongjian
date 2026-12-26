// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合推进与阶段调度（规格 2.2 B / 3.4 / 3.5 / 5.6 / 6.6）。
//! CLI 与桌面端调用同一套函数；结算阶段不追加临时反制，所有客观状态由 Core 裁定。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use maingodspace_core::budget::{
    effective_request_timeout, reserve_attempt, run_request_attempt_limit, stage_limit,
    warning_reached, CallStage,
};
use maingodspace_core::check::{resolve_check, CheckContext};
use maingodspace_core::conflict::{order_actions, ActionOrderInput};
use maingodspace_core::dice::initiative;
use maingodspace_core::model::{CheckType, Phase};
use maingodspace_core::schema::load_data_dir;

use crate::command::{
    check_preconditions, strip_result_claims, validate_action, validate_communication, validate_reply,
    ActionIntent, CallType, CommunicationKind, DecisionSource, RoleContext, ScriptPayload,
};
use crate::events::EventBuilder;
use crate::state::EngineState;

pub struct RunRequest {
    pub world_id: String,
    pub seed: u64,
    pub data_dir: PathBuf,
    pub source: Box<dyn DecisionSource>,
    pub strict: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StageDeadlineRecord {
    pub round: u32,
    pub stage: String,
    pub limit_seconds: u32,
    pub effective_timeout_seconds: u32,
}

#[derive(Debug, Clone)]
pub struct RunReport {
    pub events: EventBuilder,
    pub final_state: EngineState,
    pub call_order: Vec<(u32, CallType)>,
    pub stage_deadlines: Vec<StageDeadlineRecord>,
    pub budget_warnings: u32,
    pub rejected_actions: u32,
}

fn call_stage_to_budget(stage: CallType) -> CallStage {
    match stage {
        CallType::Communication => CallStage::Communication,
        CallType::PrivateReply => CallStage::PrivateReply,
        CallType::Action => CallStage::Action,
    }
}

/// 执行一个阶段内的角色决策调用；返回本阶段合法提交列表。
/// 每次请求发出前原子预占 request_attempts；纠错计入请求尝试但不增加 logical_calls。
fn run_call_stage<S: DecisionSource + ?Sized>(
    state: &mut EngineState,
    events: &mut EventBuilder,
    report: &mut RunReport,
    source: &mut S,
    stage: CallType,
    roles: &[String],
    received_private: &BTreeMap<String, Vec<String>>,
) -> Vec<ScriptPayload> {
    let budget = &state.constants.ai_budget;
    let limit = run_request_attempt_limit(state.characters.len() as u32, state.world.max_rounds, budget);
    let stage_budget = call_stage_to_budget(stage);
    report.stage_deadlines.push(StageDeadlineRecord {
        round: state.round,
        stage: stage.as_str().into(),
        limit_seconds: stage_limit(stage_budget, budget),
        effective_timeout_seconds: effective_request_timeout(stage_budget, stage_limit(stage_budget, budget), budget),
    });
    state.ai_clock_remaining = f64::from(stage_limit(stage_budget, budget));

    let mut accepted = Vec::new();
    for role_id in roles {
        let mut seq = 0u32;
        let max_retries = budget.structure_retries_max;
        loop {
            let reserved = match reserve_attempt(state.request_attempts, limit) {
                Some(n) => n,
                None => {
                    events.push("AIRequestCancelled", Some(role_id), None,
                        serde_json::json!({"reason": "run_request_attempt_limit_reached", "stage": stage.as_str()}),
                        "public", "system", state.round, &format!("budget-{}", role_id), state.save_seq);
                    break;
                }
            };
            state.request_attempts = reserved;
            if warning_reached(reserved, limit, budget) {
                report.budget_warnings += 1;
            }
            let decision = {
                let private_ctx: Vec<String> = received_private.get(role_id).cloned().unwrap_or_default();
                let ctx = RoleContext {
                    state,
                    character_id: role_id,
                    call_type: stage,
                    call_seq: seq,
                    received_private: private_ctx.iter().map(String::as_str).collect(),
                    public_events: events.public_entries(),
                };
                report.call_order.push((state.round, stage));
                source.decide(&ctx)
            };
            match decision {
                Ok(ScriptPayload::Malformed(raw)) => {
                    events.push("ActionRejected", Some(role_id), None,
                        serde_json::json!({"stage": stage.as_str(), "error": "structured_output_error", "raw": raw}),
                        "public", "system", state.round, &format!("format-{}-{}", role_id, seq), state.save_seq);
                    if seq >= max_retries {
                        break;
                    }
                    seq += 1;
                }
                Ok(ScriptPayload::Skip) => break,
                Ok(payload) => {
                    state.logical_calls += 1;
                    accepted.push(payload);
                    break;
                }
                Err(e) => {
                    events.push("ActionRejected", Some(role_id), None,
                        serde_json::json!({"stage": stage.as_str(), "error": "fixture_miss", "message": e}),
                        "public", "system", state.round, &format!("miss-{}-{}", role_id, seq), state.save_seq);
                    if seq >= max_retries {
                        break;
                    }
                    seq += 1;
                }
            }
        }
    }
    accepted
}

fn corr_id(round: u32, stage: &str, role: &str) -> String {
    format!("r{}-{}-{}", round, stage, role)
}

/// 运行一局：同一套函数供 CLI 与桌面端调用。
pub fn run_world(request: RunRequest) -> Result<RunReport, Vec<String>> {
    let data = load_data_dir(&request.data_dir)?;
    let world = data.worlds.iter().find(|w| w.world_id == request.world_id)
        .cloned()
        .ok_or_else(|| vec![format!("世界 {} 不存在（AI 不得自行生成世界或关卡）", request.world_id)])?;
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    let mut events = EventBuilder::default();
    let mut report = RunReport {
        events: EventBuilder::default(),
        final_state: state.clone(),
        call_order: Vec::new(),
        stage_deadlines: Vec::new(),
        budget_warnings: 0,
        rejected_actions: 0,
    };
    let mut source = request.source;

    while state.world_ended.is_none() {
        // 阶段一：广播可见信息（按角色位置与可见性生成，不泄漏未授权真相）。
        // 首轮初始即 Broadcast；后续轮次由 round_end → broadcast 合法转移。
        if state.phase != Phase::Broadcast {
            state.set_phase(Phase::Broadcast).map_err(|e| vec![e])?;
        }
        for role_id in state.alive_character_ids() {
            let scene = state.scene(&role_id);
            events.push("WorldAdvanced", Some(&role_id), None,
                serde_json::json!({"broadcast": scene.visible_information, "scene_id": scene.scene_id}),
                "public", "program", state.round, &corr_id(state.round,"broadcast", &role_id), state.save_seq);
        }
        state.save_seq += 1;

        // 阶段二：通讯意图提交（所有角色并发发出，每人最多主动 1 次）。
        state.set_phase(Phase::Communication).map_err(|e| vec![e])?;
        let roles = state.alive_character_ids();
        let comms = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(), CallType::Communication, &roles, &BTreeMap::new());
        let mut initiated = BTreeSet::new();
        let mut received_private: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut received_from_initiator: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for payload in comms {
            if let ScriptPayload::Communication(intent) = payload {
                let corr = corr_id(state.round,"communication", &intent.character_id);
                if let Err(e) = validate_communication(&state, &intent, &initiated) {
                    events.push("CommunicationRejected", Some(&intent.character_id), intent.target_id.as_deref(),
                        serde_json::json!({"reason": e}), "public", "program", state.round, &corr, state.save_seq);
                    continue;
                }
                initiated.insert(intent.character_id.clone());
                let body = strip_result_claims(&intent.body);
                match intent.kind {
                    CommunicationKind::Public => {
                        events.push("CommunicationSent", Some(&intent.character_id), None,
                            serde_json::json!({"kind": "public", "body": body}),
                            "public", "ai_intent", state.round, &corr, state.save_seq);
                    }
                    CommunicationKind::Private => {
                        let target = intent.target_id.clone().unwrap_or_default();
                        // 公开事件只记录「谁与谁私聊」，不含正文。
                        events.push("CommunicationSent", Some(&intent.character_id), Some(&target),
                            serde_json::json!({"kind": "private", "content_hidden": true}),
                            "public", "program", state.round, &corr, state.save_seq);
                        // 私密正文只投递给双方，主神复盘可见。
                        events.push("CommunicationSent", Some(&intent.character_id), Some(&target),
                            serde_json::json!({"kind": "private", "body": body}),
                            "private", "ai_intent", state.round, &corr, state.save_seq);
                        received_private.entry(target.clone()).or_default().push(body.clone());
                        received_from_initiator.entry(target).or_default().insert(intent.character_id.clone());
                    }
                }
            }
        }
        state.save_seq += 1;
        state.set_phase(Phase::PrivateReply).map_err(|e| vec![e])?;
        let reply_roles: Vec<String> = received_private.keys().cloned().collect();
        let replies = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(), CallType::PrivateReply, &reply_roles, &received_private);
        let mut replied = BTreeSet::new();
        for payload in replies {
            if let ScriptPayload::Reply(Some(intent)) = payload {
                let corr = corr_id(state.round,"private_reply", &intent.character_id);
                let from_set = received_from_initiator.get(&intent.character_id).cloned().unwrap_or_default();
                if let Err(e) = validate_reply(&state, &intent, &from_set, &replied) {
                    events.push("CommunicationRejected", Some(&intent.character_id), Some(&intent.to_character_id),
                        serde_json::json!({"reason": e}), "public", "program", state.round, &corr, state.save_seq);
                    continue;
                }
                replied.insert(intent.character_id.clone());
                let body = strip_result_claims(&intent.body);
                events.push("CommunicationSent", Some(&intent.character_id), Some(&intent.to_character_id),
                    serde_json::json!({"kind": "private_reply", "body": body}),
                    "private", "ai_intent", state.round, &corr, state.save_seq);
            }
        }
        state.save_seq += 1;

        // 阶段四：行动意图提交（通讯固化后才开放；角色看不到他人本回合未公开行动）。
        state.set_phase(Phase::Action).map_err(|e| vec![e])?;
        let roles = state.alive_character_ids();
        let actions = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(), CallType::Action, &roles, &received_private);
        let mut intents: Vec<ActionIntent> = Vec::new();
        for payload in actions {
            if let ScriptPayload::Action(intent) = payload {
                let corr = corr_id(state.round,"action", &intent.character_id);
                let fallback = ActionIntent {
                    character_id: intent.character_id.clone(),
                    action_id: "wait".into(),
                    target: None,
                    intent_text: "连续两次非法动作，自动落 wait".into(),
                };
                let effective = match validate_action(&state, &intent) {
                    Ok(_) => intent,
                    Err(e) => {
                        report.rejected_actions += 1;
                        let count = state.consecutive_invalid_actions.entry(intent.character_id.clone()).or_insert(0);
                        *count += 1;
                        let fallback_now = *count >= 2;
                        events.push("ActionRejected", Some(&intent.character_id), None,
                            serde_json::json!({"action_id": intent.action_id, "reason": e, "fallback_to_wait": fallback_now}),
                            "public", "program", state.round, &corr, state.save_seq);
                        if fallback_now {
                            *count = 0;
                            fallback
                        } else {
                            continue;
                        }
                    }
                };
                state.consecutive_invalid_actions.insert(effective.character_id.clone(), 0);
                let clean_text = strip_result_claims(&effective.intent_text);
                events.push("ActionSubmitted", Some(&effective.character_id), None,
                    serde_json::json!({"action_id": effective.action_id, "intent": clean_text}),
                    "public", "ai_intent", state.round, &corr, state.save_seq);
                intents.push(ActionIntent { intent_text: clean_text, ..effective });
            }
        }
        state.save_seq += 1;

        // 阶段五：统一排序与结算；不得追加结算阶段临时反制。
        state.set_phase(Phase::Resolve).map_err(|e| vec![e])?;
        let inputs: Vec<ActionOrderInput> = intents.iter().filter_map(|intent| {
            let action = validate_action(&state, intent).ok()?;
            let c = state.character(&intent.character_id)?;
            Some(ActionOrderInput {
                action_id: action.action_id.clone(),
                character_id: c.id.clone(),
                priority: action.priority,
                initiative: initiative(c.attributes.body, c.attributes.observation),
            })
        }).collect();
        let ordered = order_actions(&inputs);
        for o in &ordered {
            events.push("ActionOrdered", Some(&o.character_id), None,
                serde_json::json!({"action_order": o.action_order, "priority": format!("{:?}", o.priority),
                    "initiative": o.initiative, "basis": format!("{:?}", o.basis)}),
                "public", "program", state.round, &corr_id(state.round,"action", &o.character_id), state.save_seq);
        }

        for o in &ordered {
            let cursor_key = format!("{}:{}", o.character_id, o.action_id);
            if state.resolve_cursor.contains(&cursor_key) {
                continue; // v1.4 续跑幂等：已结算行动不得重算
            }
            let corr = corr_id(state.round,"action", &o.character_id);
            let intent = intents.iter().find(|i| i.character_id == o.character_id && i.action_id == o.action_id);
            let action = match (intent, validate_action(&state, intent.expect("matched"))) {
                (Some(_), Ok(a)) => a,
                _ => continue,
            };
            // 动态前置条件重验：前序行动改变状态后，后续行动不得沿用已失效目标。
            if let Err(e) = check_preconditions(&state, &action, &o.character_id) {
                events.push("ActionRejected", Some(&o.character_id), None,
                    serde_json::json!({"action_id": o.action_id, "reason": "dynamic_precondition_failed", "detail": e}),
                    "public", "program", state.round, &corr, state.save_seq);
                state.resolve_cursor.push(cursor_key);
                state.save_seq += 1;
                continue;
            }
            if action.check_type == CheckType::Check {
                let c = state.character(&o.character_id).expect("ordered character exists");
                let attr = c.attributes.get(action.effective_check_attr());
                let skill = c.skills.values().copied().max().unwrap_or(0);
                let resolved = resolve_check(
                    &CheckContext {
                        seed: request.seed,
                        round: state.round,
                        action_order: o.action_order,
                        character_id: &o.character_id,
                        check_id: &format!("{}-1", action.action_id),
                        attr_value: attr,
                        skill_level: skill,
                        equipment: &c.equipment,
                        action_id: &action.action_id,
                        other_modifiers: &[],
                        difficulty: action.difficulty,
                        re_roll_index: 0,
                    },
                    &state.constants.checks,
                );
                events.push("CheckResolved", Some(&o.character_id), None,
                    serde_json::json!({
                        "action_id": action.action_id,
                        "rolls": resolved.rolls,
                        "modifier": resolved.modifier,
                        "total": resolved.outcome.total,
                        "target": resolved.outcome.target,
                        "success": resolved.outcome.success
                    }),
                    "public", "program", state.round, &corr, state.save_seq);
                let effects = if resolved.outcome.success { &action.success_effects } else { &action.failure_effects };
                for eff in effects {
                    for err in state.apply_effect(eff, &o.character_id, &mut events, &corr) {
                        events.push("ActionRejected", Some(&o.character_id), None,
                            serde_json::json!({"effect": eff, "reason": err}),
                            "public", "program", state.round, &corr, state.save_seq);
                    }
                }
            } else {
                for eff in &action.success_effects {
                    for err in state.apply_effect(eff, &o.character_id, &mut events, &corr) {
                        events.push("ActionRejected", Some(&o.character_id), None,
                            serde_json::json!({"effect": eff, "reason": err}),
                            "public", "program", state.round, &corr, state.save_seq);
                    }
                }
            }
            // 整组结果产生后才推进游标（3.4）。
            state.resolve_cursor.push(cursor_key);
            state.save_seq += 1;
        }

        // 阶段六：回合结束；仅在 resolve 完成且 pending_prompts 清空后判一次。
        state.set_phase(Phase::RoundEnd).map_err(|e| vec![e])?;
        events.push("WorldAdvanced", Some("system"), None,
            serde_json::json!({"round_completed": state.round, "resolve_cursor": state.resolve_cursor}),
            "public", "program", state.round, &corr_id(state.round,"round_end", "system"), state.save_seq);
        state.save_seq += 1;
        // resolve 全部完成后先清空游标，再按 3.5 判一次世界结束。
        state.resolve_cursor.clear();
        state.lock_world_end();
        if let Some(record) = state.world_ended.clone() {
            events.push("WorldEnded", Some("system"), None,
                serde_json::json!({"reason": record.reason, "dropped_reasons": record.dropped_reasons, "round": record.round}),
                "public", "program", state.round, &corr_id(state.round,"world_end", "system"), state.save_seq);
            state.save_seq += 1;
        } else {
            state.round += 1;
        }
    }

    report.events = events;
    report.final_state = state;
    if request.strict && report.rejected_actions > 0 {
        return Err(vec!["strict 模式下存在被拒行动".into()]);
    }
    Ok(report)
}
