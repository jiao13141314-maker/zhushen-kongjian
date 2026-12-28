// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合推进与阶段调度（规格 2.2 B / 3.4 / 3.5 / 5.6 / 6.6 / 12.1）。
//! CLI 与桌面端调用同一套函数；结算阶段不追加临时反制，所有客观状态由 Core 裁定。
//! P6 增加双槽存档落盘、免死弹窗队列与断点续跑（状态重建只读存档）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::budget::{
    effective_request_timeout, is_response_late, reserve_attempt,
    stage_limit, token_cap_reached, warning_reached, CallStage,
};
use maingodspace_core::check::{resolve_check, CheckContext};
use maingodspace_core::conflict::{order_actions, ActionOrderInput};
use maingodspace_core::dice::initiative;
use maingodspace_core::model::{ActionDef, CheckType, CharacterCard, Phase};
use maingodspace_core::schema::load_data_dir;
use serde_json::Value;

use crate::command::{
    check_preconditions, strip_result_claims, validate_action, validate_boundary,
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
    /// 桌面随机候选池：新开局时用这份角色表代替 data.characters；None = 原始数据。
    pub characters: Option<Vec<CharacterCard>>,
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
        let receipt = save_snapshot(&c.dir, &snap, &state.rules, &c.lock)
            .map_err(|e| vec![format!("存档写入失败：{}", e)])?;
        write_logs(&c.dir, &events.to_jsonl(), &events.review_jsonl())
            .map_err(|e| vec![format!("日志写入失败：{}", e)])?;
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
    round_start_ms: u64,
    stage: CallType,
    roles: &[String],
    received_private: &BTreeMap<String, Vec<ReceivedPrivate>>,
    start_seq: u32,
    max_retries: u32,
) -> Vec<ScriptPayload> {
    let budget = state.constants.ai_budget.clone();
    // D-027：只保留每阶段的时间/重试/token 约束，不再按“角色数 × max_rounds”
    // 给整局发一个会永久停下的次数上限；文字版可以一直推进到剧本结算。
    let limit = u32::MAX;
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
            dispatch_meta.into_iter().zip(results)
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

/// 3.4 / 9.5 处理待答免死弹窗队列；每次进入/离开与每次决策后均落盘。
fn drain_prompts(
    state: &mut EngineState,
    events: &mut EventBuilder,
    source: &mut dyn InterventionSource,
    ctx: &mut Option<SaveContext>,
    receipts: &mut Vec<SaveReceipt>,
) -> Result<(), Vec<String>> {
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
            InterventionResponse::CrashAfterSave => {
                return Err(vec![format!("simulated_crash_after_save: decision_id={}", decision_id)]);
            }
        }
    }
    if state.phase == Phase::AwaitingIntervention {
        state.set_phase(Phase::Resolve).map_err(|e| vec![e])?;
        checkpoint(state, events, ctx, receipts)?;
    }
    Ok(())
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
        let characters = options.characters.take().unwrap_or(data.characters);
        let mut fresh = EngineState::new(data.constants, data.rules, world.clone(), characters);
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
        if let Some(ids) = options.initial_lineup.clone() {
            state.set_lineup(ids).map_err(|e| vec![e])?;
        }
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
    let round_start_ms = clock.now_ms();

    while state.world_ended.is_none() {
        drain_player_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
        drain_progression_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
        // 阶段一：广播可见信息（按角色位置与可见性生成，不泄漏未授权真相）。
        if state.phase == Phase::Broadcast {
            // D-027：先让受约束的 KP 从当前剧本候选中选一个 beat；它只能选候选并写旁白。
            if let Some(keeper_ctx) = keeper::context_for(&state) {
                let decision = source.decide_keeper(&keeper_ctx);
                let keeper_corr = corr_id(state.round, "keeper", "system");
                if keeper::apply_choice(&mut state, &mut events, &keeper_ctx, decision, &keeper_corr) {
                    checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                }
            }
            if state.phase == Phase::Broadcast {
                for role_id in state.alive_character_ids() {
                    let scene = state.scene(&role_id);
                    events.push("WorldAdvanced", Some(&role_id), None,
                        serde_json::json!({"broadcast": scene.visible_information, "scene_id": scene.scene_id}),
                        "public", "program", state.round, &corr_id(state.round,"broadcast", &role_id), state.save_seq);
                }
                state.resolve_cursor.clear();
                state.pending_private_inbox.clear();
                state.pending_action_intents.clear();
                state.set_phase(Phase::Communication).map_err(|e| vec![e])?;
                checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
            }
        }

        // 阶段二：通讯意图提交（所有角色并发发出，每人最多主动 1 次）。
        if state.phase == Phase::Communication {
            let roles = state.alive_character_ids();
            let max_retries = state.constants.ai_budget.structure_retries_max;
            let comms = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
                clock, round_start_ms, CallType::Communication, &roles, &BTreeMap::new(), 0, max_retries);
            let mut initiated = BTreeSet::new();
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
                            state.pending_private_inbox.entry(target.clone()).or_default().push(ReceivedPrivate {
                                from_character_id: intent.character_id.clone(),
                                body: body.clone(),
                            });
                        }
                    }
                }
            }
            state.set_phase(Phase::PrivateReply).map_err(|e| vec![e])?;
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        // 阶段三：私聊回应（最多 1 次；其余记已读未回应，仅主神复盘可见）。
        if state.phase == Phase::PrivateReply {
            let received_private = state.pending_private_inbox.clone();
            let reply_roles: Vec<String> = received_private.keys().cloned().collect();
            let max_retries = state.constants.ai_budget.structure_retries_max;
            let replies = run_call_stage(&mut state, &mut events, &mut report, source.as_mut(),
                clock, round_start_ms, CallType::PrivateReply, &reply_roles, &received_private, 0, max_retries);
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
                    let body = strip_result_claims(&intent.body);
                    events.push("CommunicationSent", Some(&intent.character_id), Some(&intent.to_character_id),
                        serde_json::json!({"kind": "private_reply", "body": body}),
                        "private", "ai_intent", state.round, &corr, state.save_seq);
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
            let received_private = state.pending_private_inbox.clone();
            let roles = state.alive_character_ids();
            let max_retries = state.constants.ai_budget.structure_retries_max;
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
            state.pending_action_intents = intents;
            state.pending_private_inbox.clear();
            state.set_phase(Phase::Resolve).map_err(|e| vec![e])?;
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        // 阶段五：统一排序与结算；不得追加结算阶段临时反制。
        if state.phase == Phase::Resolve || state.phase == Phase::AwaitingIntervention {
            if let Some(source) = options.intervention.as_mut() {
                drain_prompts(&mut state, &mut events, source.as_mut(), &mut ctx, &mut report.save_receipts)?;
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
            let ordered_written = events.entries.iter().any(|e| {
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

            let mut died_this_action: Vec<String> = Vec::new();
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
                    checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
                    continue;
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
                for c in &state.characters {
                    if c.status.hp <= 0 && !died_this_action.contains(&c.id) {
                        died_this_action.push(c.id.clone());
                    }
                }
            }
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
                drain_prompts(&mut state, &mut events, source.as_mut(), &mut ctx, &mut report.save_receipts)?;
            }
            if state.phase == Phase::AwaitingIntervention {
                if let Some(source) = options.intervention.as_mut() {
                    drain_prompts(&mut state, &mut events, source.as_mut(), &mut ctx, &mut report.save_receipts)?;
                }
            }
            state.set_phase(Phase::RoundEnd).map_err(|e| vec![e])?;
            let round_completed_written = events.entries.iter().any(|e| {
                e.event_type == "WorldAdvanced"
                    && e.payload.get("round_completed").and_then(Value::as_u64) == Some(u64::from(state.round))
            });
            if !round_completed_written {
                events.push("WorldAdvanced", Some("system"), None,
                    serde_json::json!({"round_completed": state.round, "resolve_cursor": state.resolve_cursor}),
                    "public", "program", state.round, &corr_id(state.round,"round_end", "system"), state.save_seq);
            }
            checkpoint(&mut state, &events, &mut ctx, &mut report.save_receipts)?;
        }

        // 回合结束前再消费一次指令，使中止世界等干预在当回合生效。
        drain_player_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;
        drain_progression_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;

        // 阶段六：回合结束；仅在 resolve 完成且 pending_prompts 清空后判一次。
        if state.phase == Phase::RoundEnd || state.phase == Phase::WorldEnd {
            state.resolve_cursor.clear();
            state.pending_private_inbox.clear();
            state.pending_action_intents.clear();
            state.lock_world_end();
            if let Some(record) = state.world_ended.clone() {
                if state.phase != Phase::WorldEnd {
                    state.set_phase(Phase::WorldEnd).map_err(|e| vec![e])?;
                }
                let world_end_written = events.entries.iter().any(|e| e.event_type == "WorldEnded");
                if !world_end_written {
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
    drain_progression_commands(&mut state, &mut events, &mut options, &mut ctx, &mut report)?;

    report.events = events;
    report.final_state = state;
    if request.strict && report.rejected_actions > 0 {
        return Err(vec!["strict 模式下存在被拒行动".into()]);
    }
    Ok(report)
}
