// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合推进与阶段调度（规格 2.2 B / 3.4 / 3.5 / 5.6 / 6.6 / 12.1）。
//! CLI 与桌面端调用同一套函数；结算阶段不追加临时反制，所有客观状态由 Core 裁定。
//! P6 增加双槽存档落盘、免死弹窗队列与断点续跑（状态重建只读存档）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::budget::{
    effective_request_timeout, reserve_attempt, retry_allowance_per_role_per_round,
    stage_limit, token_cap_reached, warning_reached, CallStage,
};
use maingodspace_core::check::{resolve_check, CheckContext};
use maingodspace_core::conflict::{order_actions, ActionOrderInput};
use maingodspace_core::dice::initiative;
use maingodspace_core::model::{ActionDef, CheckType, Phase};
use maingodspace_core::schema::load_data_dir;
use serde_json::Value;

use crate::command::{
    check_preconditions, role_line, validate_action, validate_boundary,
    validate_communication, validate_reply, ActionIntent, BoundaryDecision, CallType,
    CommunicationKind, DecisionSource, ReceivedPrivate, RoleContext, ScriptPayload,
};
use crate::events::EventBuilder;
use crate::keeper::{self, load_keeper_catalog};
use crate::intervention::{
    apply_intervention_decision, apply_intervention_timeout, decision_id_for, prompt_death_if_needed,
    InterventionDecision, InterventionResponse, InterventionSource,
};
use crate::persistence::{
    data_version_lock, load_logs_truncated, load_snapshot, save_snapshot, write_logs, SaveReceipt,
};
use crate::player_intervention::{
    apply_player_command, execute_reroll, PlayerCommand, PlayerCommandSink, PlayerInterventionHook,
    RerollContext,
};
use crate::progression::{
    apply_progression_command, apply_world_end_progression, load_progression_config,
    talent_check_modifier, try_first_death_exemption, ProgressionCommandSink,
};
use crate::schedule::{LateDropRecord, RequestClock, StageDispatchRecord};
use crate::combat::load_combat_catalog;
use crate::shop::load_shop_catalog;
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

/// P6 运行选项：不传 save_dir / intervention 时与 P3–P5 行为完全一致。
#[derive(Default)]
pub struct RunOptions {
    /// 12.1 双槽存档目录；Some 时按阶段末与 resolve 游标追加写盘。
    pub save_dir: Option<PathBuf>,
    /// 9.5 免死弹窗决策源；Some 时启用 awaiting_intervention 与决策幂等。
    pub intervention: Option<Box<dyn InterventionSource>>,
    /// true 时从 save_dir 加载存档恢复续跑，不重新发起已完成阶段的 AI 调用。
    pub resume: bool,
    /// P7 主神干预钩子：仅在 resolve 的检定窗口内询问是否重掷。
    pub player_intervention: Option<Box<dyn PlayerInterventionHook>>,
    /// P7 桌面端指令队列：Engine 在阶段边界消费并裁定，UI 不直接改状态。
    pub player_commands: Option<Box<dyn PlayerCommandSink>>,
    /// P8 永久成长指令队列：Engine 在阶段边界裁定并随存档落盘。
    pub progression_commands: Option<Box<dyn ProgressionCommandSink>>,
    /// 新开局时的出战名单；None = data.characters 全员。续跑时以快照里的 lineup 为准。
    pub initial_lineup: Option<Vec<String>>,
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
    /// 12.1 每次落盘的槽位与 save_seq 记录（无 save_dir 时为空）。
    pub save_receipts: Vec<SaveReceipt>,
}

struct SaveContext {
    dir: PathBuf,
    lock: Value,
}

/// 12.1 每次落盘 save_seq +1，写入快照与 manifest；事件日志同源写出。
fn checkpoint(
    state: &mut EngineState,
    events: &EventBuilder,
    ctx: &mut Option<SaveContext>,
    receipts: &mut Vec<SaveReceipt>,
) -> Result<(), Vec<String>> {
    state.save_seq += 1;
    if let Some(c) = ctx.as_ref() {
        let snap = state.to_snapshot();
        let public = events.to_jsonl();
        let review = events.review_jsonl();
        let receipt = crate::persistence::with_save_files(&c.dir, || {
            let saved = save_snapshot(&c.dir, &snap, &state.rules, &c.lock)
                .map_err(|e| vec![format!("存档写入失败：{e}")])?;
            write_logs(&c.dir, &public, &review)
                .map_err(|e| vec![format!("日志写入失败：{e}")])?;
            Ok::<_, Vec<String>>(saved)
        })?;
        receipts.push(receipt);
    }
    Ok(())
}

/// 8.4 / 9.1 阶段边界消费桌面端主神指令：全部由 Engine 校验、扣费并落盘。
fn drain_player_commands(
    state: &mut EngineState,
    events: &mut EventBuilder,
    options: &mut RunOptions,
    ctx: &mut Option<SaveContext>,
    report: &mut RunReport,
) -> Result<(), Vec<String>> {
    let Some(sink) = options.player_commands.as_mut() else {
        return Ok(());
    };
    while let Some(command) = sink.next_command() {
        let corr = format!("r{}-player", state.round);
        let outcome = apply_player_command(state, events, &command, &corr);
        sink.report(&outcome);
        checkpoint(state, events, ctx, &mut report.save_receipts)?;
    }
    Ok(())
}

/// P8 阶段边界消费永久成长指令：升级、天赋、招募、继承全部由 Engine 裁定并落盘。
fn drain_progression_commands(
    state: &mut EngineState,
    events: &mut EventBuilder,
    options: &mut RunOptions,
    ctx: &mut Option<SaveContext>,
    report: &mut RunReport,
) -> Result<(), Vec<String>> {
    let Some(sink) = options.progression_commands.as_mut() else {
        return Ok(());
    };
    while let Some(command) = sink.next_command() {
        let corr = format!("r{}-progression", state.round);
        let outcome = apply_progression_command(state, events, &command, &corr);
        sink.report(&outcome);
        checkpoint(state, events, ctx, &mut report.save_receipts)?;
    }
    Ok(())
}

fn call_stage_to_budget(stage: CallType) -> CallStage {
    match stage {
        CallType::Communication => CallStage::Communication,
        CallType::PrivateReply => CallStage::PrivateReply,
        CallType::Action => CallStage::Action,
    }
}

fn provider_status(message: &str) -> Option<u16> {
    message.strip_prefix("provider_http_")
        .or_else(|| message.split_once(": HTTP ").map(|(_, status)| status))?
        .parse::<u16>().ok().filter(|status| (400..600).contains(status))
}

/// 公开事件只记录程序定义的类别。模型原文、私聊、密钥、传输错误详情均不回显。
fn source_error_kind(message: &str) -> &'static str {
    match message.split(':').next().unwrap_or_default() {
        "auth_failure" => "auth_failure",
        "rate_limited" => "rate_limited",
        "budget_exhausted" => "budget_exhausted",
        "network_error" => "network_error",
        "request_timeout" => "request_timeout",
        "model_refusal" => "model_refusal",
        "structured_output_error" => "structured_output_error",
        "fixture_stale" => "fixture_stale",
        "fixture_miss" => "fixture_miss",
        _ if provider_status(message).is_some() => "network_error",
        _ if message.starts_with("fixture 未命中") => "fixture_miss",
        _ => "source_error",
    }
}

fn try_local(
    source: &mut (impl DecisionSource + ?Sized), state: &EngineState, events: &mut EventBuilder,
    stage: CallType, role: &str, failure: Option<&'static str>, accepted: &mut Vec<ScriptPayload>,
) -> bool {
    let ctx = RoleContext::from_events(state, role, stage, 0, events.current_cycle());
    let Some(local) = source.local_decision(&ctx, failure) else { return false };
    if failure.is_none() {
        events.push("AIRequestCancelled", Some(role), None,
            serde_json::json!({"stage": stage.as_str(), "reason": local.reason, "fallback": "script"}),
            "public", "system", state.round, &corr_id(state.round, stage.as_str(), role), state.save_seq);
    } else if let Some(event) = events.entries.iter_mut().rev()
        .take_while(|e| e.round_id == state.round)
        .find(|e| e.actor_id.as_deref() == Some(role) && e.payload["stage"] == stage.as_str())
    {
        event.payload["fallback"] = serde_json::json!("script");
    }
    if !matches!(local.payload, ScriptPayload::Skip) {
        accepted.push(local.payload);
    }
    true
}

/// 执行一个阶段内的角色决策调用；返回本阶段合法提交列表。
///
/// 6.6 并发纪律：
/// 1. 同一阶段所有角色请求一次性批量并发发出，阶段间按序等待；
/// 2. 请求发出前原子预占 request_attempts（占不到即跳过且写日志），失败/超时/取消不退位；
/// 3. 阶段/整回合截止后到达的响应一律丢弃并写 AIRequestLate，不计入 logical_calls；
/// 4. token 硬顶与 request_attempts 到顶走同一条降级安全结算路径；
/// 5. 单角色失败只隔离该角色，已完成提交不重复投递或结算。
// 阶段调度上下文按调用阶段直接透传，避免引入仅用于通过 lint 的中间参数对象。
#[allow(clippy::too_many_arguments)]
fn run_call_stage<S: DecisionSource + ?Sized>(
    state: &mut EngineState,
    events: &mut EventBuilder,
    report: &mut RunReport,
    source: &mut S,
    clock: &dyn RequestClock,
    round_timer: CallTimer,
    stage: CallType,
    roles: &[String],
    start_seq: u32,
    max_retries: u32,
    join_stage: Option<CallTimer>,
) -> Vec<ScriptPayload> {
    let budget = state.constants.ai_budget.clone();
    // D-027：只保留每阶段的时间/重试/token 约束，不再按“角色数 × max_rounds”
    // 给整局发一个会永久停下的次数上限；文字版可以一直推进到剧本结算。
    let limit = u32::MAX;
    let stage_budget = call_stage_to_budget(stage);
    let stage_limit_secs = stage_limit(stage_budget, &budget);
    let round_limit_secs = budget.round_deadline_seconds;
    let stage_timer = join_stage.unwrap_or_else(|| CallTimer::fresh(clock));
    if join_stage.is_none() {
        report.stage_deadlines.push(StageDeadlineRecord {
            round: state.round,
            stage: stage.as_str().into(),
            limit_seconds: stage_limit_secs,
            effective_timeout_seconds: effective_request_timeout(stage_budget, stage_limit_secs, &budget),
        });
        state.ai_clock_remaining = f64::from(stage_limit_secs);
    }

    let mut accepted = Vec::new();
    let mut pending = Vec::new();
    let mut failed = BTreeMap::new();
    for role in roles {
        if stage == CallType::Communication &&
            crate::ai_source::npc_floor(state, role, events.current_cycle()) { continue; }
        // 连续镜头没有任何可执行事务。没有人替角色选择，不应记作模型断线或脚本接管。
        if stage == CallType::Action && start_seq == 0 && source.has_role_choices()
            && crate::drama::case_play(state) && !state.scene(role).legal_actions.iter()
                .any(|a| !matches!(a.action_id.as_str(), "wait" | "observe")
                    && crate::command::can_offer_action(state, role, a)) { continue; }
        if start_seq == 0 && try_local(source, state, events, stage, role, None, &mut accepted) {
            report.cancelled_requests += 1;
        } else {
            pending.push((role.clone(), start_seq));
        }
    }
    // 三个阶段共用纠错余量。按本周目已落盘的发出记录恢复，读档不重新赠送重试次数。
    let retry_limit = retry_allowance_per_role_per_round(&budget).min(budget.structure_retries_max);
    let mut retries_used: BTreeMap<String, u32> = BTreeMap::new();
    for e in events.current_cycle().iter().rev().take_while(|e| e.round_id == state.round) {
        if e.event_type == "AIRequestDispatched" && e.payload["call_seq"].as_u64().unwrap_or(0) > 0 {
            if let Some(role) = &e.actor_id {
                *retries_used.entry(role.clone()).or_default() += 1;
            }
        }
    }

    loop {
        if pending.is_empty() {
            break;
        }
        let now = clock.now_ms();
        let stage_elapsed = stage_timer.elapsed(now);
        let round_elapsed = round_timer.elapsed(now);
        let cap_reached = token_cap_reached(state.input_tokens, state.output_tokens, &budget);
        let stage_left = (u64::from(stage_limit_secs) * 1000).saturating_sub(stage_elapsed);
        let round_left = (u64::from(round_limit_secs) * 1000).saturating_sub(round_elapsed);
        let remaining_secs = (stage_left.min(round_left) / 1000) as u32;
        if remaining_secs == 0 || cap_reached {
            let reason = if cap_reached {
                "token_cap_reached"
            } else if round_left < 1000 {
                "round_deadline_reached"
            } else {
                "stage_deadline_reached"
            };
            for (role_id, _) in &pending {
                failed.insert(role_id.clone(), reason);
                report.cancelled_requests += 1;
                events.push("AIRequestCancelled", Some(role_id), None,
                    serde_json::json!({"reason": reason, "stage": stage.as_str()}),
                    "public", "system", state.round, &corr_id(state.round, stage.as_str(), role_id), state.save_seq);
            }
            break;
        }

        // 第一遍：所有并发请求发出前原子预占，并登记发出事件。
        state.ai_clock_remaining = f64::from(remaining_secs);
        let effective_timeout = effective_request_timeout(stage_budget, remaining_secs, &budget);
        let mut dispatch_meta: Vec<(String, u32, String, String, String)> = Vec::new();
        for (role_id, seq) in &pending {
            if *seq > 0 {
                let count = retries_used.entry(role_id.clone()).or_default();
                if *count >= retry_limit {
                    failed.insert(role_id.clone(), "retry_limit_reached");
                    continue;
                }
                *count += 1;
            }
            let reserved = match reserve_attempt(state.request_attempts, limit) {
                Some(n) => n,
                None => {
                    failed.insert(role_id.clone(), "run_request_attempt_limit_reached");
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
        let cycle = events.current_cycle();
        let contexts: Vec<RoleContext<'_>> = dispatch_meta
            .iter()
            .map(|(role_id, seq, _, _, _)| RoleContext::from_events(state, role_id, stage, *seq, cycle))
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
            dispatch_meta.into_iter().zip(results)
        {
            if let Some(event) = events.entries.iter_mut().rev().find(|e| e.event_id == event_id) {
                event.payload["dispatched_at_ms"] = serde_json::json!(result.dispatched_at_ms);
            }
            // 迟到响应一律丢弃：计入 request_attempts（已预占）与 token，不计 logical_calls。
            state.input_tokens = state.input_tokens.saturating_add(result.input_tokens);
            state.output_tokens = state.output_tokens.saturating_add(result.output_tokens);
            let round_end = round_timer.deadline(round_limit_secs);
            let stage_end = stage_timer.deadline(stage_limit_secs);
            let deadline = round_end.min(stage_end);
            if result.dispatched_at_ms >= deadline {
                let reason = if result.dispatched_at_ms >= round_end {
                    "round_deadline_reached"
                } else { "stage_deadline_reached" };
                report.cancelled_requests += 1;
                events.push("AIRequestCancelled", Some(&role_id), None,
                    serde_json::json!({"request_id": request_id, "stage": stage.as_str(), "reason": reason}),
                    "public", "system", state.round, &corr, state.save_seq);
                failed.insert(role_id, reason);
                continue;
            }
            if result.arrived_at_ms > deadline {
                let over_by_seconds = (result.arrived_at_ms - deadline).div_ceil(1000) as u32;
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
                failed.insert(role_id, "late_response");
                continue;
            }
            let timed_out = result.timed_out
                || result.elapsed_ms() > u64::from(effective_timeout) * 1000
                || result.outcome.as_ref().err().is_some_and(|e| source_error_kind(e) == "request_timeout");
            if timed_out {
                report.timed_out_requests += 1;
                events.push("AIRequestTimedOut", Some(&role_id), None,
                    serde_json::json!({"request_id": request_id, "stage": stage.as_str(),
                        "elapsed_ms": result.elapsed_ms(), "effective_timeout_seconds": effective_timeout}),
                    "public", "system", state.round, &corr, state.save_seq);
                failed.insert(role_id, "request_timeout");
                continue;
            }
            match result.outcome {
                Ok(ScriptPayload::Malformed(raw)) => {
                    let code = maingodspace_ai::output::public_error_code(&raw);
                    events.push("ActionRejected", Some(&role_id), None,
                        serde_json::json!({"stage": stage.as_str(), "error": "structured_output_error",
                            "request_id": request_id, "code": code}),
                        "public", "system", state.round, &corr, state.save_seq);
                    if seq < max_retries && retries_used.get(&role_id).copied().unwrap_or(0) < retry_limit {
                        next_pending.push((role_id, seq + 1));
                    } else {
                        failed.insert(role_id, "structured_output_error");
                    }
                }
                Ok(ScriptPayload::Skip) => {}
                Ok(payload) => {
                    state.logical_calls += 1;
                    accepted.push(payload);
                }
                Err(e) => {
                    let kind = source_error_kind(&e);
                    let code = provider_status(&e).map(|status| format!("provider_http_{status}"));
                    events.push("ActionRejected", Some(&role_id), None,
                        serde_json::json!({"stage": stage.as_str(), "error": kind, "request_id": request_id,
                            "code": code}),
                        "public", "system", state.round, &corr, state.save_seq);
                    let retryable = kind == "structured_output_error"
                        || (kind == "network_error" && seq < budget.network_retries);
                    if retryable && seq < max_retries
                        && retries_used.get(&role_id).copied().unwrap_or(0) < retry_limit
                    {
                        next_pending.push((role_id, seq + 1));
                    } else {
                        failed.insert(role_id, kind);
                    }
                }
            }
        }
        pending = next_pending;
    }
    if start_seq == 0 {
        for (role, reason) in failed {
            try_local(source, state, events, stage, &role, Some(reason), &mut accepted);
        }
    }
    accepted
}

/// 一次开口的上半轮可以独立落盘。只存已花的时间，不存系统时刻，避免
/// 离线阅读耗尽剩余额度，也避免恢复到从 0 开始的虚拟时钟时重置额度。
#[derive(Clone, Copy)]
struct CallTimer {
    start: u64,
    spent: u64,
}
impl CallTimer {
    fn fresh(clock: &dyn RequestClock) -> Self { Self { start: clock.now_ms(), spent: 0 } }
    fn elapsed(self, now: u64) -> u64 {
        self.spent.saturating_add(now.saturating_sub(self.start))
    }
    fn deadline(self, seconds: u32) -> u64 {
        self.start.saturating_add((u64::from(seconds) * 1000).saturating_sub(self.spent))
    }
}

type SealedLetter = (String, String, String, String);

/// 未投递的信仅存在私有快照，不能在其他人发言前写进事件流或收件箱。
#[derive(serde::Serialize, serde::Deserialize)]
struct OpeningCheckpoint {
    round: u32,
    leads: Vec<String>,
    round_used: u64,
    stage_used: u64,
    letters: Vec<SealedLetter>,
}

fn deliver_letter(state:&mut EngineState,events:&mut EventBuilder,
    (sender,target,body,corr):SealedLetter) {
    events.push("CommunicationSent", Some(&sender), Some(&target),
        serde_json::json!({"kind": "private", "content_hidden": true}),
        "public", "program", state.round, &corr, state.save_seq);
    events.push("CommunicationSent", Some(&sender), Some(&target),
        serde_json::json!({"kind": "private", "body": body}),
        "private", "ai_intent", state.round, &corr, state.save_seq);
    state.pending_private_inbox.entry(target).or_default().push(ReceivedPrivate {
        from_character_id:sender, body,
    });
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

/// 3.4 / 9.5 处理待答免死弹窗队列；每次进入/离开与每次决策后均落盘。
fn drain_prompts(
    state: &mut EngineState,
    events: &mut EventBuilder,
    source: &mut dyn InterventionSource,
    ctx: &mut Option<SaveContext>,
    receipts: &mut Vec<SaveReceipt>,
) -> Result<bool, Vec<String>> {
    while let Some(character_id) = state.pending_prompts.first().cloned() {
        let decision_id = decision_id_for(state.round, &character_id);
        if state.phase != Phase::AwaitingIntervention {
            state.set_phase(Phase::AwaitingIntervention).map_err(|e| vec![e])?;
        }
        // 进入 awaiting_intervention 时保存快照与剩余倒计时。
        checkpoint(state, events, ctx, receipts)?;
        let corr = corr_id(state.round, "awaiting_intervention", &character_id);
        match source.decide(&character_id, &decision_id, state.intervention_clock_remaining) {
            InterventionResponse::Decision(decision) => {
                let decision = if decision.decision_id.is_empty() {
                    InterventionDecision { decision_id, ..decision }
                } else {
                    decision
                };
                apply_intervention_decision(state, events, &decision, &corr)
                    .map_err(|e| vec![e])?;
                // 决策结果先落盘；下一次 decide 返回 CrashAfterSave 时可安全重启续跑。
                checkpoint(state, events, ctx, receipts)?;
            }
            InterventionResponse::Timeout => {
                apply_intervention_timeout(state, events, &character_id, &corr);
                checkpoint(state, events, ctx, receipts)?;
            }
            InterventionResponse::Suspend { remaining_seconds } => {
                state.intervention_clock_remaining = remaining_seconds
                    .clamp(0.0, state.intervention_clock_remaining.max(0.0));
                checkpoint(state, events, ctx, receipts)?;
                return Ok(true);
            }
            InterventionResponse::CrashAfterSave => {
                return Err(vec![format!("simulated_crash_after_save: decision_id={}", decision_id)]);
            }
        }
    }
    if state.phase == Phase::AwaitingIntervention {
        state.set_phase(Phase::Resolve).map_err(|e| vec![e])?;
        checkpoint(state, events, ctx, receipts)?;
    }
    Ok(false)
}

/// 仅在可续跑的边界停下，绝不把读档或重新开始转换为玩家干预。
fn should_suspend(options: &mut RunOptions) -> bool {
    options.player_commands.as_mut().is_some_and(|sink| sink.should_suspend())
}

/// 桌面暂停会在边界内等待玩家恢复。只排除此处等待，网络调用耗时仍计入本回合。
fn suspend_before_call(options: &mut RunOptions, clock: &dyn RequestClock, timer: &mut CallTimer) -> bool {
    let before = clock.now_ms();
    let suspended = should_suspend(options);
    timer.start = timer.start.saturating_add(clock.now_ms().saturating_sub(before));
    suspended
}

/// 运行一局：同一套函数供 CLI 与桌面端调用。
pub fn run_world(request: RunRequest) -> Result<RunReport, Vec<String>> {
    run_world_with_options(request, RunOptions::default())
}

/// P6 完整入口：支持双槽落盘、免死弹窗与断点续跑。
pub fn run_world_with_options(
    request: RunRequest,
    mut options: RunOptions,
) -> Result<RunReport, Vec<String>> {
    let data = load_data_dir(&request.data_dir)?;
    let progression = load_progression_config(&request.data_dir)?;
    let world = data.worlds.iter().find(|w| w.world_id == request.world_id)
        .cloned()
        .ok_or_else(|| vec![format!("世界 {} 不存在（AI 不得自行生成世界或关卡）", request.world_id)])?;
    let lock = options.save_dir.as_ref()
        .map(|_| data_version_lock(&request.data_dir, &request.world_id))
        .transpose()
        .map_err(|e| vec![e])?;
    let mut ctx = options.save_dir.as_ref().zip(lock.as_ref()).map(|(dir, lock)| SaveContext {
        dir: dir.clone(),
        lock: lock.clone(),
    });

    if !options.resume {
        if let Some(dir) = &options.save_dir {
            // 直接调用引擎也不能用新开局替换未完的副本。先读旧档的规则，避免传入别的世界绕过。
            if dir.join(crate::persistence::MANIFEST_FILE).try_exists().map_err(|e| vec![e.to_string()])?
                && data.worlds.iter().any(crate::state::requires_completion)
            {
                let saved = crate::persistence::active_world_id(dir).map_err(|e|vec![e])?;
                if data.worlds.iter().any(|w|w.world_id==saved && crate::state::requires_completion(w)){
                    let prev = data_version_lock(&request.data_dir, &saved).map_err(|e| vec![e])?;
                    let current = load_snapshot(dir, &data.rules, &prev).map_err(|e|vec![e.to_string()])?;
                    if current.snapshot.phase != Phase::WorldEnd {
                        return Err(vec!["出战队员仍在副本中，请继续当前自动存档。".to_string()]);
                    }
                }
            }
        }
    }
    let (mut state, mut events) = if options.resume {
        let dir = options.save_dir.as_ref()
            .ok_or_else(|| vec!["--resume 必须同时提供 --save-dir".into()])?;
        let current_lock = data_version_lock(&request.data_dir, &request.world_id).map_err(|e| vec![e])?;
        let loaded = load_snapshot(dir, &data.rules, &current_lock).map_err(|f| vec![f.to_string()])?;
        let restored = EngineState::from_snapshot(
            &loaded.snapshot, data.constants, data.rules, world.clone()
        ).map_err(|e| vec![e])?;
        let (logs, truncated, max_seq) = load_logs_truncated(dir, loaded.snapshot.save_seq)
            .map_err(|e| vec![e])?;
        let mut restored_events = EventBuilder::from_entries(logs);
        if truncated > 0 {
            restored_events.record_log_tail_truncated(
                truncated, max_seq, restored.round, "resume", restored.save_seq
            );
        }
        (restored, restored_events)
    } else {
        let mut fresh = EngineState::new(data.constants, data.rules, world.clone(), data.characters);
        fresh.seed = request.seed;
        // 首个剧本在开局时即记入“本小队已跑过”名单；每个存档各自保存。
        fresh.scenarios_played.push(world.world_id.clone());
        (fresh, EventBuilder::default())
    };
    state.progression = progression;
    state.shop_catalog = load_shop_catalog(&request.data_dir)?;
    state.combat_catalog = load_combat_catalog(&request.data_dir)?;
    state.keeper_catalog = load_keeper_catalog(&request.data_dir)?;
    if !options.resume {
        state.lineup = state.party_for(&state.world.world_id, options.initial_lineup.as_deref())
            .map_err(|e| vec![e])?;
    }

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
        save_receipts: Vec::new(),
    };
    let mut source = request.source;
    let clock = request.clock.as_ref();

    'world: while state.world_ended.is_none() {
        if should_suspend(&mut options) { break; }
        drain_player_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
        drain_progression_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
        // 每回合单独计时。上一回合的阅读、暂停和留给主神的干预时间不占本回合预算。
        let mut round_timer = CallTimer::fresh(clock);
        // 竞技与身份局有独立的同时决策规则。每回合只提交一组决定，后续沿用
        // 统一的濒死处理、干预窗口、暂停、自动存档与结算。隐藏身份不经过公共角色提示。
        if state.phase == Phase::Broadcast && (crate::hunt::active(&state) || matches!(state.world.world_id.as_str(),
            "双城夺灯" | "碎星角斗场" | "雾钟公馆")) {
            if should_suspend(&mut options) { break; }
            state.resolve_cursor.clear();
            state.pending_private_inbox.clear();
            state.pending_action_intents.clear();
            if !state.player_aborted {
                if crate::hunt::active(&state) {
                    crate::hunt::step(&mut state,&mut events,source.as_mut())
                } else if state.world.world_id == "雾钟公馆" {
                    crate::deduction::step_with_roles(&mut state, &mut events, Some(source.as_mut()))
                } else {
                    crate::arena::step_with_roles(&mut state, &mut events, Some(source.as_mut()))
                }.map_err(|e| vec![e])?;
            }
            for phase in [Phase::Communication, Phase::PrivateReply, Phase::Action, Phase::Resolve] {
                state.set_phase(phase).map_err(|e| vec![e])?;
            }
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }
        // 阶段一：广播可见信息（按角色位置与可见性生成，不泄漏未授权真相）。
        if state.phase == Phase::Broadcast {
            crate::drama::opening(&mut state);
            crate::drama::interleave(&mut state, &mut events, false);
            keeper::paired_scenes(&mut state, &mut events);
            // D-027：先让受约束的 KP 从当前剧本候选中选一个 beat；它只能选候选并写旁白。
            if let Some(keeper_ctx) = keeper::context_for(&state, events.current_cycle()) {
                // 混合调度：单候选且已备本地正文（且不需要 KP 拍板时机）→ 直接播本地，不调模型。
                let auto_local = keeper_ctx.candidates.len() == 1
                    && keeper_ctx.candidates[0].has_local
                    && !keeper_ctx.candidates[0].kp_decide;
                let decision = if auto_local {
                    Ok(Some(keeper::KeeperChoice {
                        beat_id: keeper_ctx.candidates[0].beat_id.clone(),
                        ..Default::default()
                    }))
                } else if token_cap_reached(state.input_tokens, state.output_tokens, &state.constants.ai_budget) {
                    Ok(None)
                } else {
                    source.decide_keeper(&keeper_ctx)
                };
                let keeper_corr = corr_id(state.round, "keeper", "system");
                if keeper::apply_choice(&mut state, &mut events, &keeper_ctx, decision, &keeper_corr) {
                    checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                }
            }
            // 非剧情拍触发的登场（读档、事实条件等）在广播阶段补一次被动察觉；已察觉过的不再重掷。
            let intel_corr = corr_id(state.round, "intel", "passive");
            crate::combat::settle_enemy_intel(&mut state, &mut events, &intel_corr);
            if state.phase == Phase::Broadcast {
                // 信息总线：场景可见信息改由成功完成观察动作（reveal_visible_information）按人发放，
                // 不再每回合开头无条件广播。非信息总线剧本保持旧行为。
                if !crate::drama::serial(&state) {
                    for role_id in state.alive_character_ids() {
                        let scene = state.scene(&role_id);
                        events.push("WorldAdvanced", Some(&role_id), None,
                            serde_json::json!({"broadcast": scene.visible_information, "scene_id": scene.scene_id}),
                            "public", "program", state.round, &corr_id(state.round,"broadcast", &role_id), state.save_seq);
                    }
                }
                state.resolve_cursor.clear();
                state.pending_private_inbox.clear();
                state.pending_action_intents.clear();
                crate::drama::record_cast(&mut state);
                state.set_phase(Phase::Communication).map_err(|e| vec![e])?;
                if crate::drama::serial(&state) && state.decide_world_end().is_some() {
                    for phase in [Phase::PrivateReply, Phase::Action, Phase::Resolve] {
                        state.set_phase(phase).map_err(|e| vec![e])?;
                    }
                }
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
            }
        }

        // 新版常规本按房间轮换先开口的人。只把已经通过验证的公开话语
        // 交给同场听众。每人仍只主动一次，私信在公开对话结束后统一送达。
        if state.phase == Phase::Communication {
            if suspend_before_call(&mut options, clock, &mut round_timer) { break; }
            let roles = state.alive_character_ids();
            let max_retries = state.constants.ai_budget.structure_retries_max;
            let serial = crate::drama::serial(&state);
            let (first, rest) = if serial {
                crate::ai_source::communication_waves(&state, &roles)
            } else { (roles,Vec::new()) };
            let has_listeners = !rest.is_empty();
            let mut initiated = BTreeSet::new();
            let mut letters = Vec::new();
            let mut started = CallTimer::fresh(clock);
            let respond = |s: &mut EngineState, log: &mut EventBuilder, src: &mut dyn DecisionSource,
                           timer: CallTimer, total: CallTimer| {
                let now=clock.now_ms();
                let budget=&s.constants.ai_budget;
                let stage=timer.deadline(stage_limit(CallStage::Communication,budget));
                let round=total.deadline(budget.round_deadline_seconds);
                let remaining=(round.min(stage).saturating_sub(now)/1000) as u32;
                crate::drama::answer_now(s,log,src,remaining);
            };
            let saved = serial.then(||state.scenario_state["story"].get("pending_wave")).flatten();
            let resuming = saved.is_some();
            // KP 回应循环断点：存在本轮 kp_loop 标记 = 首轮发言已落盘，续跑不再重复。
            let kp_loop_round = state.scenario_state["story"].get("kp_loop")
                .and_then(|v| v.get("round")).and_then(serde_json::Value::as_u64).unwrap_or(0) as u32;
            let kp_resuming = kp_loop_round == state.round;
            if let Some(pending) = saved {
                let record: OpeningCheckpoint = serde_json::from_value(pending.clone())
                    .map_err(|_|vec!["对话断点不完整，未重复发起请求".to_owned()])?;
                if record.round != state.round || !has_listeners || record.leads != first {
                    return Err(vec!["对话断点与当轮席位不符，未重复发起请求".into()]);
                }
                started.spent = record.stage_used;
                round_timer.spent = record.round_used;
                letters = record.letters;
            }
            for (index, group) in [first, rest].iter().enumerate() {
                if kp_resuming { continue; }
                if group.is_empty() || (index == 0 && resuming) { continue; }
                if serial && index == 1 {
                    if let Some(book) = state.scenario_state["story"].as_object_mut() {
                        book.remove("pending_wave");
                    }
                }
                // 先说的人已悄悄找上某位队友。让该队友在收信后回这一句，避免双方
                // 还没收到对方的信，各自另发一份。其他人看不到私信或收信人的选择。
                let open_mic;
                let group = if index == 1 && crate::drama::case_play(&state) && !letters.is_empty() {
                    open_mic = group.iter().filter(|id| !letters.iter().any(|(_,to,_,_)| id == &to))
                        .cloned().collect::<Vec<_>>();
                    if open_mic.is_empty() { continue }
                    &open_mic
                } else { group };
                let comms = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
                    clock, round_timer, CallType::Communication, group, 0, max_retries,
                    (index > 0).then_some(started));
                for payload in comms {
                    let ScriptPayload::Communication(intent) = payload else { continue };
                    let corr = corr_id(state.round,"communication", &intent.character_id);
                    if serial && !group.contains(&intent.character_id) { continue }
                    if let Err(e) = validate_communication(&state, &intent, &initiated) {
                        events.push("CommunicationRejected", Some(&intent.character_id), intent.target_id.as_deref(),
                            serde_json::json!({"reason": e}), "public", "program", state.round, &corr, state.save_seq);
                        continue;
                    }
                    initiated.insert(intent.character_id.clone());
                    let body = role_line(&state, &intent.body);
                    match intent.kind {
                        CommunicationKind::Public => {
                            let body = if crate::drama::local_cast(&state) {
                                crate::ai_source::public_local_line(&body)
                            } else { body };
                            if body.trim().is_empty() { continue }
                            if serial {
                                let ctx=RoleContext::from_events(&state,&intent.character_id,CallType::Communication,0,events.current_cycle());
                                if crate::ai_source::redundant_public(&ctx,&body) { continue; }
                            }
                            crate::events::public_words(&state, &mut events, &intent.character_id, &body, &corr);
                            if has_listeners && index==0 {
                                if let Some(last)=events.entries.last_mut(){
                                    last.payload["dialogue_opening"]=Value::Bool(true);
                                }
                            }
                            crate::insight::witness(&mut state, &mut events, &intent.character_id);
                        }
                        CommunicationKind::Private => {
                            let letter = (intent.character_id, intent.target_id.unwrap_or_default(), body, corr);
                            if serial { letters.push(letter); }
                            else { deliver_letter(&mut state,&mut events,letter); }
                        }
                    }
                }
                if index == 0 && has_listeners {
                    if crate::drama::case_play(&state) {
                        // 当面有答复就先播答复。第二批只会听到本室已经发生的问答。
                        // 快照包含这条回答，恢复后 interleave 不会把它再播一遍。
                        respond(&mut state, &mut events, source.as_mut(), started, round_timer);
                    }
                    let now = clock.now_ms();
                    let record = OpeningCheckpoint {
                        round: state.round, leads: group.clone(), stage_used: started.elapsed(now),
                        round_used: round_timer.elapsed(now), letters: letters.clone(),
                    };
                    state.scenario_state["story"]["pending_wave"] = serde_json::json!(record);
                    checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                    let before = round_timer.start;
                    if suspend_before_call(&mut options, clock, &mut round_timer) { break 'world; }
                    started.start = started.start.saturating_add(round_timer.start.saturating_sub(before));
                }
            }
            for letter in letters { deliver_letter(&mut state,&mut events,letter); }
            respond(&mut state, &mut events, source.as_mut(), started, round_timer);
            // KP 回应循环：队员说完 → KP 决定是否补话 → 队员可再说。最多 2 轮补话。
            let mut kp_pass: u32 = if kp_resuming {
                state.scenario_state["story"].get("kp_loop")
                    .and_then(|v| v.get("pass")).and_then(serde_json::Value::as_u64).unwrap_or(0) as u32
            } else {
                state.scenario_state["story"]["kp_loop"] = serde_json::json!({"round": state.round, "pass": 0});
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                0
            };
            while kp_pass < 2 {
                let Some(reply_ctx) = keeper::context_for_respond(&state, events.current_cycle()) else { break };
                let decision = if token_cap_reached(state.input_tokens, state.output_tokens, &state.constants.ai_budget) {
                    Ok(None)
                } else {
                    source.decide_keeper_respond(&reply_ctx)
                };
                let reply = match decision {
                    Ok(Some(r)) if r.speak => r,
                    _ => break,
                };
                let narration = reply.narration.trim().to_string();
                if narration.is_empty() { break; }
                state.input_tokens = state.input_tokens.saturating_add(reply.input_tokens);
                state.output_tokens = state.output_tokens.saturating_add(reply.output_tokens);
                events.push("KeeperBeatPlayed", Some("keeper"), Some("KP_REPLY"),
                    serde_json::json!({"beat_id": "KP_REPLY", "title": "KP", "narration": narration, "source": "ai"}),
                    "public", "ai_intent", state.round,
                    &corr_id(state.round, "keeper-reply", &kp_pass.to_string()), state.save_seq);
                kp_pass += 1;
                state.scenario_state["story"]["kp_loop"] = serde_json::json!({"round": state.round, "pass": kp_pass});
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                // 队员追加发言：每人每轮一次，可沉默；没人接话即收束。
                let roles_extra = state.alive_character_ids();
                let max_retries_extra = state.constants.ai_budget.structure_retries_max;
                let comms_extra = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
                    clock, round_timer, CallType::Communication, &roles_extra, 0, max_retries_extra, None);
                let mut initiated_extra: BTreeSet<String> = BTreeSet::new();
                let mut extra_spoke = false;
                for payload in comms_extra {
                    let ScriptPayload::Communication(intent) = payload else { continue };
                    let corr = corr_id(state.round,"communication", &intent.character_id);
                    if let Err(e) = validate_communication(&state, &intent, &initiated_extra) {
                        events.push("CommunicationRejected", Some(&intent.character_id), intent.target_id.as_deref(),
                            serde_json::json!({"reason": e}), "public", "program", state.round, &corr, state.save_seq);
                        continue;
                    }
                    initiated_extra.insert(intent.character_id.clone());
                    let body = role_line(&state, &intent.body);
                    match intent.kind {
                        CommunicationKind::Public => {
                            let body = if crate::drama::local_cast(&state) {
                                crate::ai_source::public_local_line(&body)
                            } else { body };
                            if body.trim().is_empty() { continue }
                            let ctx_extra=RoleContext::from_events(&state,&intent.character_id,CallType::Communication,0,events.current_cycle());
                            if crate::ai_source::redundant_public(&ctx_extra,&body) { continue; }
                            crate::events::public_words(&state, &mut events, &intent.character_id, &body, &corr);
                            crate::insight::witness(&mut state, &mut events, &intent.character_id);
                            extra_spoke = true;
                        }
                        CommunicationKind::Private => {
                            deliver_letter(&mut state,&mut events,
                                (intent.character_id, intent.target_id.unwrap_or_default(), body, corr));
                        }
                    }
                }
                if !extra_spoke { break; }
                respond(&mut state, &mut events, source.as_mut(), started, round_timer);
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
            }
            if let Some(book) = state.scenario_state["story"].as_object_mut() {
                book.remove("kp_loop");
            }
            state.set_phase(Phase::PrivateReply).map_err(|e| vec![e])?;
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        // 阶段三：私聊回应（最多 1 次；其余记已读未回应，仅主神复盘可见）。
        if state.phase == Phase::PrivateReply {
            if suspend_before_call(&mut options, clock, &mut round_timer) { break; }
            let received_private = state.pending_private_inbox.clone();
            let reply_roles: Vec<String> = received_private.keys().cloned().collect();
            let max_retries = state.constants.ai_budget.structure_retries_max;
            let replies = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
                clock, round_timer, CallType::PrivateReply, &reply_roles, 0, max_retries,None);
            let mut replied = BTreeSet::new();
            for payload in replies {
                if let ScriptPayload::Reply(Some(intent)) = payload {
                    let corr = corr_id(state.round,"private_reply", &intent.character_id);
                    let from_set: BTreeSet<String> = received_private
                        .get(&intent.character_id)
                        .map(|inbox| inbox.iter().map(|p| p.from_character_id.clone()).collect())
                        .unwrap_or_default();
                    if let Err(e) = validate_reply(&state, &intent, &from_set, &replied) {
                        events.push("CommunicationRejected", Some(&intent.character_id), Some(&intent.to_character_id),
                            serde_json::json!({"reason": e}), "public", "program", state.round, &corr, state.save_seq);
                        continue;
                    }
                    replied.insert(intent.character_id.clone());
                    let body = role_line(&state, &intent.body);
                    // 指向本轮双方的原始私信，不能指向同名公开提示、另一封来信或上周目。
                    // 从不完整的复盘恢复时，收件箱仍可回应，但不伪造父事件。
                    let parent = events.current_cycle().iter().rev()
                        .take_while(|e| e.round_id == state.round)
                        .find(|e| e.event_type == "CommunicationSent" && e.visibility == "private"
                            && e.payload["kind"] == "private"
                            && e.actor_id.as_ref() == Some(&intent.to_character_id)
                            && e.target_id.as_ref() == Some(&intent.character_id))
                        .map(|e| e.event_id.clone());
                    events.push("CommunicationSent", Some(&intent.character_id), Some(&intent.to_character_id),
                        serde_json::json!({"kind": "private_reply", "body": body}),
                        "private", "ai_intent", state.round, &corr, state.save_seq);
                    if let Some(reply) = events.entries.last_mut() { reply.parent_event_id = parent }
                }
            }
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
            state.set_phase(Phase::Action).map_err(|e| vec![e])?;
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        // 阶段四：行动意图提交（通讯固化后才开放；角色看不到他人本回合未公开行动）。
        if state.phase == Phase::Action {
            if suspend_before_call(&mut options, clock, &mut round_timer) { break; }
            let roles = state.alive_character_ids();
            let max_retries = state.constants.ai_budget.structure_retries_max;
            let actions = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
                clock, round_timer, CallType::Action, &roles, 0, max_retries,None);
            let mut intents: Vec<ActionIntent> = Vec::new();
            for payload in actions {
                if let ScriptPayload::Action(intent) = payload {
                    // 自由意图映射：action_id 不在合法集时，先让模型把意图映射到合法动作；
                    // 映射失败保持原样，走原有的拒绝/重试/落 wait 流程。
                    let intent = {
                        let legal_now = state.scene(&intent.character_id).legal_actions.iter()
                            .any(|a| a.action_id == intent.action_id);
                        if legal_now { intent } else {
                            let text = intent.intent_text.clone();
                            match source.map_action(&state, &intent.character_id, &text) {
                                Some(mapped) => ActionIntent { action_id: mapped, ..intent },
                                None => intent,
                            }
                        }
                    };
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
                                source.as_mut(), clock, round_timer, CallType::Action,
                                &replacement_roles, 1, 0,None);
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
                            let clean = role_line(&state, &chosen.intent_text);
                            events.push("ActionSubmitted", Some(&chosen.character_id), None,
                                crate::events::visible_action(&state, &chosen.character_id, &chosen.action_id, &clean),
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
                    let clean_text = role_line(&state, &effective.intent_text);
                    events.push("ActionSubmitted", Some(&effective.character_id), None,
                        crate::events::visible_action(&state, &effective.character_id, &effective.action_id, &clean_text),
                        "public", "ai_intent", state.round, &corr, state.save_seq);
                    intents.push(ActionIntent { intent_text: clean_text, ..effective });
                }
            }
            state.pending_action_intents = intents;
            state.pending_private_inbox.clear();
            state.set_phase(Phase::Resolve).map_err(|e| vec![e])?;
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        // 阶段五：统一排序与结算；不得追加结算阶段临时反制。
        if state.phase == Phase::Resolve || state.phase == Phase::AwaitingIntervention {
            if state.phase == Phase::Resolve && should_suspend(&mut options) { break; }
            if let Some(source) = options.intervention.as_mut() {
                if drain_prompts(&mut state, &mut events, source.as_mut(), &mut ctx, &mut report.save_receipts)? { break; }
            }
            let intents = state.pending_action_intents.clone();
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
            let ordered_written = events.current_cycle().iter().rev().any(|e| {
                e.event_type == "ActionOrdered" && e.round_id == state.round
            });
            if !ordered_written {
                for o in &ordered {
                    events.push("ActionOrdered", Some(&o.character_id), None,
                        serde_json::json!({"action_order": o.action_order, "priority": format!("{:?}", o.priority),
                            "initiative": o.initiative, "basis": format!("{:?}", o.basis)}),
                        "public", "program", state.round, &corr_id(state.round,"action", &o.character_id), state.save_seq);
                }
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
                    crate::drama::crossed_actions(&state, &mut events, &o.character_id, &action, &corr);
                    state.resolve_cursor.push(cursor_key);
                    checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                    continue;
                }
                // 排序后依现场重验，直到此刻才把真正开始执行的动作交给直播。
                // 只取剧本批准的实物动作，绝不展示模型的意向、理由或私信。
                if crate::drama::serial(&state) && action.visibility == "public"
                    && !matches!(action.action_id.as_str(), "wait" | "observe") {
                    let mut physical = serde_json::json!({"story_action":true,"action_id":action.action_id,
                            "scene_id":state.scene(&o.character_id).scene_id,
                            "action_name":action.name, "action_description":action.description,
                            "walking":action.priority==maingodspace_core::model::Priority::Move});
                    if let Some(line) = crate::ensemble::script(&state).and_then(|k| k.performance.get(&action.action_id)) {
                        physical["performance"]=Value::from(line.clone());
                    }
                    events.push("WorldAdvanced",Some(&o.character_id),None,physical,
                        "public","program",state.round,&corr,state.save_seq);
                }
                if action.check_type == CheckType::Check {
                    let (attr, skill, equipment) = {
                        let c = state.character(&o.character_id).expect("ordered character exists");
                        (
                            c.attributes.get(action.effective_check_attr()),
                            c.skills.values().copied().max().unwrap_or(0),
                            c.equipment.clone(),
                        )
                    };
                    let check_id = format!("{}-1", action.action_id);
                    let talent_bonus = talent_check_modifier(&state, &o.character_id);
                    let trait_bonus = state.character(&o.character_id)
                        .map(|c| crate::combat::character_combat_stats(&state, c).check_bonus)
                        .unwrap_or(0);
                    let other_mods = [talent_bonus, trait_bonus];
                    let ctx = CheckContext {
                        seed: state.seed,
                        round: state.round,
                        action_order: o.action_order,
                        character_id: &o.character_id,
                        check_id: &check_id,
                        attr_value: attr,
                        skill_level: skill,
                        equipment: &equipment,
                        action_id: &action.action_id,
                        other_modifiers: &other_mods,
                        difficulty: action.difficulty,
                        re_roll_index: 0,
                    };
                    let boost = crate::innate::check_boost(&state, &action, &ctx);
                    let modifiers = [talent_bonus, trait_bonus, boost.as_ref().map_or(0, |b| b.amount)];
                    let ctx = CheckContext { other_modifiers: &modifiers, ..ctx };
                    let mut resolved = resolve_check(&ctx, &state.constants.checks);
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
                    // 9.2 v1.4 重掷窗口：CheckResolved 已写出、下游伤害/资源结算尚未落盘。
                    if let Some(hook) = options.player_intervention.as_mut() {
                        let reroll_ctx = RerollContext {
                            round: state.round,
                            character_id: o.character_id.clone(),
                            action_id: action.action_id.clone(),
                            check_id: check_id.clone(),
                            rolls: resolved.rolls.clone(),
                            success: resolved.outcome.success,
                            re_roll_index: 0,
                        };
                        if let Some(command @ PlayerCommand::Reroll { .. }) = hook.reroll_decision(&reroll_ctx) {
                            let reroll_corr = format!("{}-reroll", corr);
                            let check_rules = state.constants.checks.clone();
                            match execute_reroll(
                                &mut state, &mut events, &command, &ctx,
                                &check_rules, &reroll_corr,
                            ) {
                                Ok(r) => resolved = r,
                                Err(e) => {
                                    events.push("ActionRejected", Some(&o.character_id), None,
                                        serde_json::json!({"action_id": action.action_id, "reason": "reroll_rejected", "detail": e}),
                                        "public", "program", state.round, &reroll_corr, state.save_seq);
                                }
                            }
                        }
                    }
                    // 只有最终、公开的现场检定才会产生一闪而过的感受。
                    if action.visibility == "public" {
                        crate::insight::witness(&mut state, &mut events, &o.character_id);
                    }
                    crate::innate::finish_check(&mut state, &mut events, &ctx, &resolved, boost, &corr);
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
                // 整组结果产生后才推进游标并落盘（3.4）。
                state.resolve_cursor.push(cursor_key);
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
            }
            // 敌方回合：玩家行动全部结算后，已登场且存活的敌人按配置出手（single/aoe、每轮次数）。
            // 用游标防重：读档续跑时同一回合的敌方回合只结算一次。
            if state.phase == Phase::Resolve && !state.resolve_cursor.iter().any(|c| c == "enemy:phase") {
                let enemy_corr = corr_id(state.round, "enemy", "turn");
                crate::combat::enemy_phase(&mut state, &mut events, &enemy_corr);
                state.resolve_cursor.push("enemy:phase".into());
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
            }
            // 只处理本队本回合刚刚倒下的人。每次行动后有快照，续跑时最后一次行动
            // 可能已经提交，因此不能只依赖当前调用栈中的临时列表。
            let mut died_this_action = state.active_characters()
                .filter(|c| c.status.hp <= 0 && !state.handled_decision_ids.contains(
                    &crate::intervention::decision_id_for(state.round, &c.id)))
                .filter(|c| events.current_cycle().iter().rev().take_while(|e| e.round_id == state.round)
                    .any(|e| e.event_type == "CharacterDied" && e.actor_id.as_deref() == Some(&c.id)))
                .map(|c| c.id.clone()).collect::<Vec<_>>();
            died_this_action.sort();
            for character_id in &died_this_action {
                if !state.characters.iter().any(|c| c.id == *character_id && c.status.hp <= 0) {
                    continue;
                }
                let corr = corr_id(state.round, "resolve", character_id);
                try_first_death_exemption(&mut state, &mut events, character_id, &corr);
            }
            if let Some(source) = options.intervention.as_mut() {
                for character_id in &died_this_action {
                    let corr = corr_id(state.round, "resolve", character_id);
                    prompt_death_if_needed(&mut state, &mut events, character_id, &corr);
                }
                if drain_prompts(&mut state, &mut events, source.as_mut(), &mut ctx, &mut report.save_receipts)? { break; }
            }
            if state.phase == Phase::AwaitingIntervention {
                if let Some(source) = options.intervention.as_mut() {
                    if drain_prompts(&mut state, &mut events, source.as_mut(), &mut ctx, &mut report.save_receipts)? { break; }
                }
            }
            state.set_phase(Phase::RoundEnd).map_err(|e| vec![e])?;
            let round_completed_written = events.current_cycle().iter().rev().any(|e| {
                e.event_type == "WorldAdvanced"
                    && e.payload.get("round_completed").and_then(Value::as_u64) == Some(u64::from(state.round))
            });
            if !round_completed_written {
                // 豁免、濒死干预和读档恢复都已经完成。此刻才能认定扮演者是否应卸下角色。
                crate::hunt::settle(&mut state,&mut events,source.as_mut()).map_err(|e|vec![e])?;
                crate::drama::record_cast(&mut state);
                crate::ai_source::remember_round(&mut state, events.current_cycle());
                source.finish_round(&state);
                events.push("WorldAdvanced", Some("system"), None,
                    serde_json::json!({"round_completed": state.round, "resolve_cursor": state.resolve_cursor}),
                    "public", "program", state.round, &corr_id(state.round,"round_end", "system"), state.save_seq);
            }
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        if state.phase == Phase::RoundEnd {
            if let Some(sink) = options.player_commands.as_mut() {
                sink.before_round_end();
            }
        }
        if state.world_ended.is_none() && should_suspend(&mut options) { break; }
        // 回合结束前再消费一次指令，使中止世界等干预在当回合生效。
        drain_player_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
        drain_progression_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;

        // 阶段六：回合结束；仅在 resolve 完成且 pending_prompts 清空后判一次。
        if state.phase == Phase::RoundEnd || state.phase == Phase::WorldEnd {
            state.resolve_cursor.clear();
            state.pending_private_inbox.clear();
            state.pending_action_intents.clear();
            crate::drama::check_loss(&mut state);
            state.lock_world_end();
            if let Some(record) = state.world_ended.clone() {
                if state.phase != Phase::WorldEnd {
                    state.set_phase(Phase::WorldEnd).map_err(|e| vec![e])?;
                }
                let world_end_written = events.current_cycle().iter().any(|e| e.event_type == "WorldEnded");
                if !world_end_written {
                    keeper::play_epilogue(&mut state, &mut events);
                    events.push("WorldEnded", Some("system"), None,
                        serde_json::json!({"reason": record.reason, "dropped_reasons": record.dropped_reasons, "round": record.round}),
                        "public", "program", state.round, &corr_id(state.round,"world_end", "system"), state.save_seq);
                }
                let progression_corr = corr_id(state.round, "world_end", "system");
                apply_world_end_progression(&mut state, &mut events, &progression_corr);
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
            } else {
                state.round += 1;
                state.set_phase(Phase::Broadcast).map_err(|e| vec![e])?;
                if ctx.is_some() {
                    checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                }
            }
        }
        if state.phase == Phase::WorldEnd && state.world_ended.is_none() {
            return Err(vec!["存档 phase=world_end 但缺少锁存的结束结论，拒绝继续".into()]);
        }
    }
    // 世界结束后仍有队列中的成长指令时，按同一阶段边界裁定一次，随后交由局间 API 承接。
    if state.world_ended.is_some() {
        drain_progression_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
    }

    report.events = events;
    report.final_state = state;
    if request.strict && report.rejected_actions > 0 {
        return Err(vec!["strict 模式下存在被拒行动".into()]);
    }
    Ok(report)
}
