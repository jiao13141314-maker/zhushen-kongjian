// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合推进与阶段调度（规格 2.2 B / 3.4 / 3.5 / 5.6 / 6.6）。
//! CLI 与桌面端调用同一套函数；结算阶段不追加临时反制，所有客观状态由 Core 裁定。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::budget::{
    effective_request_timeout, is_response_late, reserve_attempt, run_request_attempt_limit,
    stage_limit, token_cap_reached, warning_reached, CallStage,
};
use maingodspace_core::check::{resolve_check, CheckContext};
use maingodspace_core::conflict::{order_actions, ActionOrderInput};
use maingodspace_core::dice::initiative;
use maingodspace_core::model::{ActionDef, CheckType, Phase};
use maingodspace_core::schema::load_data_dir;

use crate::command::{
    check_preconditions, strip_result_claims, validate_action, validate_boundary,
    validate_communication, validate_reply, ActionIntent, BoundaryDecision, CallType,
    CommunicationKind, DecisionSource, ReceivedPrivate, RoleContext, ScriptPayload,
};
use crate::events::EventBuilder;
use crate::schedule::{LateDropRecord, RequestClock, StageDispatchRecord};
use crate::state::EngineState;

pub struct RunRequest {
    pub world_id: String,
    pub seed: u64,
    pub data_dir: PathBuf,
    pub source: Box<dyn DecisionSource>,
    pub strict: bool,
    /// 默认 VirtualClock 保证回放确定性；并发验收可注入 WallClock。
    pub clock: Arc<dyn RequestClock>,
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
    pub stage_dispatches: Vec<StageDispatchRecord>,
    pub late_drops: Vec<LateDropRecord>,
    pub timed_out_requests: u32,
    pub cancelled_requests: u32,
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
///
/// 6.6 并发纪律：
/// 1. 同一阶段所有角色请求一次性批量并发发出，阶段间按序等待；
/// 2. 请求发出前原子预占 request_attempts（占不到即跳过且写日志），失败/超时/取消不退位；
/// 3. 阶段/整回合截止后到达的响应一律丢弃并写 AIRequestLate，不计入 logical_calls；
/// 4. token 硬顶与 request_attempts 到顶走同一条降级安全结算路径；
/// 5. 单角色失败只隔离该角色，已完成提交不重复投递或结算。
fn run_call_stage<S: DecisionSource + ?Sized>(
    state: &mut EngineState,
    events: &mut EventBuilder,
    report: &mut RunReport,
    source: &mut S,
    clock: &dyn RequestClock,
    round_start_ms: u64,
    stage: CallType,
    roles: &[String],
    received_private: &BTreeMap<String, Vec<ReceivedPrivate>>,
    start_seq: u32,
    max_retries: u32,
) -> Vec<ScriptPayload> {
    let budget = state.constants.ai_budget.clone();
    let limit = run_request_attempt_limit(state.characters.len() as u32, state.world.max_rounds, &budget);
    let stage_budget = call_stage_to_budget(stage);
    let stage_limit_secs = stage_limit(stage_budget, &budget);
    let round_limit_secs = budget.round_deadline_seconds;
    let stage_start_ms = clock.now_ms();
    report.stage_deadlines.push(StageDeadlineRecord {
        round: state.round,
        stage: stage.as_str().into(),
        limit_seconds: stage_limit_secs,
        effective_timeout_seconds: effective_request_timeout(stage_budget, stage_limit_secs, &budget),
    });
    state.ai_clock_remaining = f64::from(stage_limit_secs);

    let mut accepted = Vec::new();
    let mut pending: Vec<(String, u32)> = roles.iter().map(|r| (r.clone(), start_seq)).collect();

    loop {
        if pending.is_empty() {
            break;
        }
        let now = clock.now_ms();
        let stage_elapsed = now.saturating_sub(stage_start_ms);
        let round_elapsed = now.saturating_sub(round_start_ms);
        let cap_reached = token_cap_reached(state.input_tokens, state.output_tokens, &budget);
        if stage_elapsed >= u64::from(stage_limit_secs) * 1000
            || round_elapsed >= u64::from(round_limit_secs) * 1000
            || cap_reached
        {
            let reason = if cap_reached {
                "token_cap_reached"
            } else if round_elapsed >= u64::from(round_limit_secs) * 1000 {
                "round_deadline_reached"
            } else {
                "stage_deadline_reached"
            };
            for (role_id, _) in &pending {
                report.cancelled_requests += 1;
                events.push("AIRequestCancelled", Some(role_id), None,
                    serde_json::json!({"reason": reason, "stage": stage.as_str()}),
                    "public", "system", state.round, &corr_id(state.round, stage.as_str(), role_id), state.save_seq);
            }
            break;
        }

        // 第一遍：所有并发请求发出前原子预占，并登记发出事件。
        let remaining_stage_secs = stage_limit_secs
            .saturating_sub((stage_elapsed / 1000) as u32);
        let effective_timeout = effective_request_timeout(stage_budget, remaining_stage_secs, &budget);
        let mut dispatch_meta: Vec<(String, u32, String, String, String)> = Vec::new();
        for (role_id, seq) in &pending {
            let reserved = match reserve_attempt(state.request_attempts, limit) {
                Some(n) => n,
                None => {
                    report.cancelled_requests += 1;
                    events.push("AIRequestCancelled", Some(role_id), None,
                        serde_json::json!({"reason": "run_request_attempt_limit_reached", "stage": stage.as_str()}),
                        "public", "system", state.round, &corr_id(state.round, stage.as_str(), role_id), state.save_seq);
                    continue;
                }
            };
            state.request_attempts = reserved;
            if warning_reached(reserved, limit, &budget) {
                report.budget_warnings += 1;
            }
            let request_id = format!("req-r{}-{}-{}-s{}", state.round, stage.as_str(), role_id, seq);
            let corr = corr_id(state.round, stage.as_str(), role_id);
            let entry = events.push("AIRequestDispatched", Some(role_id), None,
                serde_json::json!({
                    "request_id": request_id,
                    "stage": stage.as_str(),
                    "call_seq": seq,
                    "dispatched_at_ms": clock.now_ms(),
                    "effective_timeout_seconds": effective_timeout
                }),
                "public", "program", state.round, &corr, state.save_seq);
            dispatch_meta.push((role_id.clone(), *seq, request_id, corr, entry.event_id));
        }
        if dispatch_meta.is_empty() {
            break;
        }

        // 第二遍：只读快照构造上下文，一次性并发发出本阶段全部请求。
        let public_events = events.public_entries();
        let contexts: Vec<RoleContext<'_>> = dispatch_meta
            .iter()
            .map(|(role_id, seq, _, _, _)| {
                let private_refs: Vec<&str> = received_private
                    .get(role_id)
                    .map(|inbox| inbox.iter().map(|p| p.body.as_str()).collect())
                    .unwrap_or_default();
                RoleContext {
                    state,
                    character_id: role_id,
                    call_type: stage,
                    call_seq: *seq,
                    received_private: private_refs,
                    public_events: public_events.clone(),
                }
            })
            .collect();
        for _ in &contexts {
            report.call_order.push((state.round, stage));
        }
        let results = source.decide_batch(&contexts, clock);
        report.stage_dispatches.push(StageDispatchRecord::new(state.round, stage.as_str(), &results));
        drop(contexts);

        // 第三遍：回填真实发出时间戳，按到达时间判定迟到、超时与纠错。
        let mut next_pending: Vec<(String, u32)> = Vec::new();
        for ((role_id, seq, request_id, corr, event_id), result) in
            dispatch_meta.into_iter().zip(results.into_iter())
        {
            if let Some(event) = events.entries.iter_mut().find(|e| e.event_id == event_id) {
                event.payload["dispatched_at_ms"] = serde_json::json!(result.dispatched_at_ms);
            }
            // 迟到响应一律丢弃：计入 request_attempts（已预占）与 token，不计 logical_calls。
            state.input_tokens = state.input_tokens.saturating_add(result.input_tokens);
            state.output_tokens = state.output_tokens.saturating_add(result.output_tokens);
            let stage_elapsed_sec = result.arrived_at_ms.saturating_sub(stage_start_ms) / 1000;
            let round_elapsed_sec = result.arrived_at_ms.saturating_sub(round_start_ms) / 1000;
            if is_response_late(
                stage_elapsed_sec as u32,
                stage_budget,
                round_elapsed_sec as u32,
                &budget,
            ) {
                let over_by_seconds = stage_elapsed_sec
                    .saturating_sub(u64::from(stage_limit_secs))
                    .max(round_elapsed_sec.saturating_sub(u64::from(round_limit_secs))) as u32;
                report.late_drops.push(LateDropRecord {
                    round: state.round,
                    stage: stage.as_str().into(),
                    request_id: request_id.clone(),
                    role_id: role_id.clone(),
                    over_by_seconds,
                    input_tokens: result.input_tokens,
                    output_tokens: result.output_tokens,
                });
                events.push("AIRequestLate", Some(&role_id), None,
                    serde_json::json!({
                        "request_id": request_id,
                        "stage": stage.as_str(),
                        "over_by_seconds": over_by_seconds
                    }),
                    "public", "system", state.round, &corr, state.save_seq);
                continue;
            }
            let timed_out = result.timed_out
                || result.outcome.as_ref().err().is_some_and(|e| e.contains("request_timeout"));
            if timed_out {
                report.timed_out_requests += 1;
                events.push("AIRequestTimedOut", Some(&role_id), None,
                    serde_json::json!({"request_id": request_id, "stage": stage.as_str(),
                        "elapsed_ms": result.elapsed_ms(), "effective_timeout_seconds": effective_timeout}),
                    "public", "system", state.round, &corr, state.save_seq);
                continue;
            }
            match result.outcome {
                Ok(ScriptPayload::Malformed(raw)) => {
                    events.push("ActionRejected", Some(&role_id), None,
                        serde_json::json!({"stage": stage.as_str(), "error": "structured_output_error",
                            "request_id": request_id, "raw": raw}),
                        "public", "system", state.round, &corr, state.save_seq);
                    if seq < max_retries {
                        next_pending.push((role_id, seq + 1));
                    }
                }
                Ok(ScriptPayload::Skip) => {}
                Ok(payload) => {
                    state.logical_calls += 1;
                    accepted.push(payload);
                }
                Err(e) => {
                    events.push("ActionRejected", Some(&role_id), None,
                        serde_json::json!({"stage": stage.as_str(), "error": "fixture_miss",
                            "request_id": request_id, "message": e}),
                        "public", "system", state.round, &corr, state.save_seq);
                    if seq < max_retries {
                        next_pending.push((role_id, seq + 1));
                    }
                }
            }
        }
        pending = next_pending;
    }
    accepted
}

fn corr_id(round: u32, stage: &str, role: &str) -> String {
    format!("r{}-{}-{}", round, stage, role)
}

/// 动作提交前的底线强校验；exception 按配置生效并写 BoundaryViolation 留痕。
fn validate_action_with_boundary(
    state: &EngineState,
    events: &mut EventBuilder,
    intent: &ActionIntent,
    corr: &str,
) -> Result<ActionDef, String> {
    let action = validate_action(state, intent)?;
    match validate_boundary(state, &intent.character_id, &action) {
        BoundaryDecision::Allow => Ok(action),
        BoundaryDecision::AllowByException { boundary_id, exception } => {
            events.push("BoundaryViolation", Some(&intent.character_id), None,
                serde_json::json!({"boundary_id": boundary_id, "exception_applied": true,
                    "exception": exception, "action_id": action.action_id}),
                "public", "program", state.round, corr, state.save_seq);
            Ok(action)
        }
        BoundaryDecision::Reject { boundary_id, reason } => Err(format!(
            "absolute 底线 {} 拦截动作 {}：{}", boundary_id, action.action_id, reason
        )),
    }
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
        stage_dispatches: Vec::new(),
        late_drops: Vec::new(),
        timed_out_requests: 0,
        cancelled_requests: 0,
        budget_warnings: 0,
        rejected_actions: 0,
    };
    let mut source = request.source;
    let clock = request.clock.as_ref();
    let round_start_ms = clock.now_ms();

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
        let max_retries = state.constants.ai_budget.structure_retries_max;
        let comms = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
            clock, round_start_ms, CallType::Communication, &roles, &BTreeMap::new(), 0, max_retries);
        let mut initiated = BTreeSet::new();
        let mut received_private: BTreeMap<String, Vec<ReceivedPrivate>> = BTreeMap::new();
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
                        received_private.entry(target.clone()).or_default().push(ReceivedPrivate {
                            from_character_id: intent.character_id.clone(),
                            body: body.clone(),
                        });
                        received_from_initiator.entry(target).or_default().insert(intent.character_id.clone());
                    }
                }
            }
        }
        state.save_seq += 1;
        state.set_phase(Phase::PrivateReply).map_err(|e| vec![e])?;
        let reply_roles: Vec<String> = received_private.keys().cloned().collect();
        let replies = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
            clock, round_start_ms, CallType::PrivateReply, &reply_roles, &received_private, 0, max_retries);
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
        // 7.2：同一角色收到多条私聊时只回应 1 条，其余记「已读未回应」；
        // 只写 main_god_only 审计记录，不通知发送方，不生成第二/第三条回应。
        for (role_id, inbox) in &received_private {
            if !replied.contains(role_id) || inbox.len() > 1 {
                let unread_count = if replied.contains(role_id) {
                    inbox.len() - 1
                } else {
                    inbox.len()
                };
                events.push("MemoryCreated", Some(role_id), None,
                    serde_json::json!({"read_unreplied": true, "count": unread_count}),
                    "main_god_only", "program", state.round,
                    &corr_id(state.round, "private_reply", role_id), state.save_seq);
            }
        }
        state.save_seq += 1;

        // 阶段四：行动意图提交（通讯固化后才开放；角色看不到他人本回合未公开行动）。
        state.set_phase(Phase::Action).map_err(|e| vec![e])?;
        let roles = state.alive_character_ids();
        let actions = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
            clock, round_start_ms, CallType::Action, &roles, &received_private, 0, max_retries);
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
                let boundary_check = validate_action_with_boundary(&state, &mut events, &intent, &corr);
                let effective = match boundary_check {
                    Ok(_) => intent,
                    Err(e) if e.starts_with("absolute 底线") => {
                        // 9.2 / 验收 35：absolute 底线由 Engine 强校验，允许一次替代行动，仍无效落 wait。
                        report.rejected_actions += 1;
                        events.push("BoundaryViolation", Some(&intent.character_id), None,
                            serde_json::json!({"action_id": intent.action_id, "reason": e}),
                            "public", "program", state.round, &corr, state.save_seq);
                        events.push("ActionRejected", Some(&intent.character_id), None,
                            serde_json::json!({"action_id": intent.action_id, "reason": "absolute_boundary_violation", "replacement_allowed": true}),
                            "public", "program", state.round, &corr, state.save_seq);
                        let replacement_roles = vec![intent.character_id.clone()];
                        let replacements = run_call_stage(&mut state, &mut events, &mut report,
                            source.as_mut(), clock, round_start_ms, CallType::Action,
                            &replacement_roles, &received_private, 1, 0);
                        let replacement = replacements.into_iter().find(|p| matches!(p, ScriptPayload::Action(_)));
                        let wait_intent = ActionIntent {
                            character_id: intent.character_id.clone(),
                            action_id: "wait".into(),
                            target: None,
                            intent_text: "触犯 absolute 底线，自动落 wait".into(),
                        };
                        let chosen = match replacement {
                            Some(ScriptPayload::Action(alt)) => {
                                match validate_action_with_boundary(&state, &mut events, &alt, &corr) {
                                    Ok(_) => alt,
                                    Err(e2) => {
                                        report.rejected_actions += 1;
                                        events.push("ActionRejected", Some(&intent.character_id), None,
                                            serde_json::json!({"action_id": alt.action_id, "reason": e2, "fallback_to_wait": true}),
                                            "public", "program", state.round, &corr, state.save_seq);
                                        wait_intent
                                    }
                                }
                            }
                            _ => wait_intent,
                        };
                        state.consecutive_invalid_actions.insert(chosen.character_id.clone(), 0);
                        let clean = strip_result_claims(&chosen.intent_text);
                        events.push("ActionSubmitted", Some(&chosen.character_id), None,
                            serde_json::json!({"action_id": chosen.action_id, "intent": clean}),
                            "public", "ai_intent", state.round, &corr, state.save_seq);
                        intents.push(ActionIntent { intent_text: clean, ..chosen });
                        continue;
                    }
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
