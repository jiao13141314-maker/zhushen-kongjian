// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P5 多角色自主模拟与隐私验收集成测试（规格 14.1.1 / 第 16 章）：
//! 8、13、24、29、30、31、35、52、53。全部断网确定性运行。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use maingodspace_core::budget::run_request_attempt_limit;
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::{
    default_w01_script, validate_boundary, ActionIntent, BoundaryDecision, CallType,
    CommunicationIntent, CommunicationKind, DecisionSource, FixtureDecisionSource, ReplyIntent,
    RoleContext, ScriptPayload,
};
use maingodspace_engine::schedule::{
    DispatchResult, ParallelDecisionSource, RequestClock, VirtualClock, WallClock,
};
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions,
    RunReport, RunRequest,
};
use serde_json::{json, Value};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

/// D-027 后世界不再因 12 回合结束；P5 的观测窗口仍按旧 12 回合，测试自己安全收束。
struct StopAfter12 { calls: u32 }

impl PlayerCommandSink for StopAfter12 {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == 24 {
            Some(PlayerCommand::AbortWorld { reason: "test only: old 12-round window".into() })
        } else { None }
    }
    fn report(&mut self, _outcome: &CommandOutcome) {}
}

fn run_guarded(request: RunRequest) -> Result<RunReport, Vec<String>> {
    run_world_with_options(
        request,
        RunOptions {
            player_commands: Some(Box::new(StopAfter12 { calls: 0 })),
            ..RunOptions::default()
        },
    )
}

fn run_with(source: FixtureDecisionSource, seed: u64) -> RunReport {
    run_guarded(RunRequest {
        world_id: "W01".into(),
        seed,
        data_dir: data_dir(),
        source: Box::new(source.with_default_skip()),
        strict: false,
        clock: Arc::new(VirtualClock::new()),
    })
    .expect("W01 fixture 一局应能跑通")
}

fn run_custom(
    dir: PathBuf,
    source: Box<dyn DecisionSource>,
    seed: u64,
    clock: Arc<dyn RequestClock>,
) -> RunReport {
    run_guarded(RunRequest {
        world_id: "W01".into(),
        seed,
        data_dir: dir,
        source,
        strict: false,
        clock,
    })
    .unwrap_or_else(|errs| panic!("run_world 失败：{}", errs.join("；")))
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let target = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

fn data_dir_with_mutator(tag: &str, f: impl FnOnce(&mut Value)) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mgs_p5_data_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_dir(&data_dir(), &dir);
    let path = dir.join("constants.json");
    let mut value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    f(&mut value);
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    dir
}

fn data_dir_with_boundary_exception(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mgs_p5_boundary_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_dir(&data_dir(), &dir);
    let path = dir.join("characters/R03.json");
    let mut value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["boundaries"][0]["exception"] = json!("all_alive");
    value["boundaries"][0]["severity"] = json!("absolute");
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    dir
}

fn action_payload(role: &str, action_id: &str) -> ScriptPayload {
    ScriptPayload::Action(ActionIntent {
        character_id: role.into(),
        action_id: action_id.into(),
        target: None,
        intent_text: format!("我选择 {}", action_id),
    })
}

fn comm_payload(role: &str, kind: CommunicationKind, target: Option<&str>, body: &str) -> ScriptPayload {
    ScriptPayload::Communication(CommunicationIntent {
        character_id: role.into(),
        kind,
        target_id: target.map(str::to_string),
        body: body.into(),
    })
}

fn reply_payload(role: &str, to: &str, body: &str) -> ScriptPayload {
    ScriptPayload::Reply(Some(ReplyIntent {
        character_id: role.into(),
        to_character_id: to.into(),
        body: body.into(),
    }))
}

/// 可在到达时间、token 与结果上做确定性编排的测试决策源。
struct TimingSource<F> {
    inner: F,
    extra_ms: u64,
    input_tokens: u64,
    output_tokens: u64,
    timed_out: bool,
    only_stage: Option<CallType>,
}

impl<F> DecisionSource for TimingSource<F>
where
    F: FnMut(&RoleContext<'_>) -> Result<ScriptPayload, String>,
{
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        (self.inner)(ctx)
    }

    fn decide_batch(
        &mut self,
        contexts: &[RoleContext<'_>],
        clock: &dyn RequestClock,
    ) -> Vec<DispatchResult> {
        let active = self.only_stage.is_none() || self.only_stage == Some(contexts[0].call_type);
        contexts
            .iter()
            .map(|ctx| {
                let dispatched_at_ms = clock.now_ms();
                let outcome = (self.inner)(ctx);
                let (extra_ms, input_tokens, output_tokens) = if active {
                    (self.extra_ms, self.input_tokens, self.output_tokens)
                } else {
                    (0, 0, 0)
                };
                DispatchResult {
                    role_id: ctx.character_id.to_string(),
                    call_seq: ctx.call_seq,
                    request_id: format!(
                        "req-r{}-{}-{}-s{}",
                        ctx.state.round,
                        ctx.call_type.as_str(),
                        ctx.character_id,
                        ctx.call_seq
                    ),
                    outcome,
                    dispatched_at_ms,
                    arrived_at_ms: dispatched_at_ms + extra_ms,
                    input_tokens,
                    output_tokens,
                    timed_out: active && self.timed_out,
                }
            })
            .collect()
    }
}

/// 在指定阶段前推进虚拟时钟，用于确定性触发阶段/整回合硬截止。
struct AdvancingSource {
    inner: FixtureDecisionSource,
    clock: Arc<VirtualClock>,
    advance_ms: u64,
    trigger_stage: CallType,
}

impl DecisionSource for AdvancingSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        self.inner.decide(ctx)
    }

    fn decide_batch(
        &mut self,
        contexts: &[RoleContext<'_>],
        clock: &dyn RequestClock,
    ) -> Vec<DispatchResult> {
        if contexts[0].call_type == self.trigger_stage && contexts[0].state.round == 1 {
            self.clock.advance_ms(self.advance_ms);
        }
        let dispatched_at_ms = clock.now_ms();
        contexts
            .iter()
            .map(|ctx| DispatchResult {
                role_id: ctx.character_id.to_string(),
                call_seq: ctx.call_seq,
                request_id: format!(
                    "req-r{}-{}-{}-s{}",
                    ctx.state.round,
                    ctx.call_type.as_str(),
                    ctx.character_id,
                    ctx.call_seq
                ),
                outcome: self.inner.decide(ctx),
                dispatched_at_ms,
                arrived_at_ms: dispatched_at_ms,
                input_tokens: 0,
                output_tokens: 0,
                timed_out: false,
            })
            .collect()
    }
}

fn dispatch_events<'a>(
    report: &'a RunReport,
    stage: &str,
    round: u32,
) -> Vec<&'a maingodspace_core::model::EventEntry> {
    report
        .events
        .entries
        .iter()
        .filter(|e| {
            e.event_type == "AIRequestDispatched"
                && e.round_id == round
                && e.payload.get("stage").and_then(Value::as_str) == Some(stage)
                && e.payload.get("call_seq") == Some(&json!(0))
        })
        .collect()
}

#[test]
fn p5_acceptance_8_private_body_only_visible_to_participants_and_review() {
    let mut src = FixtureDecisionSource::default();
    src.insert(1, "R01", CallType::Communication, 0,
        comm_payload("R01", CommunicationKind::Private, Some("R03"), "我是 R01，找你核对平面图"));
    src.insert(1, "R02", CallType::Communication, 0,
        comm_payload("R02", CommunicationKind::Private, Some("R03"),
            "走廊有拖拽痕迹 PRIVATE_SECRET_92831，一起去看看"));
    src.insert(1, "R03", CallType::PrivateReply, 0, reply_payload("R03", "R02", "收到，我先观察"));
    for role in ["R01", "R02", "R03"] {
        src.insert(1, role, CallType::Action, 0, action_payload(role, "wait"));
    }
    let report = run_with(src, 5);
    let public = report.events.to_jsonl();
    assert!(!public.contains("PRIVATE_SECRET_92831"), "公开日志不得出现私聊正文");

    let secret_in = |role: &str| {
        report.events.entries_for_role(role).iter().any(|e| {
            serde_json::to_string(e).unwrap().contains("PRIVATE_SECRET_92831")
        })
    };
    assert!(!secret_in("R01"), "第三方 R01 上下文不得出现私聊正文");
    assert!(secret_in("R02"), "发起方 R02 可见私聊正文");
    assert!(secret_in("R03"), "接收方 R03 可见私聊正文");
    assert!(report.events.review_jsonl().contains("PRIVATE_SECRET_92831"), "主神复盘可见全文");

    let unreplied = report.events.entries.iter().find(|e| {
        e.visibility == "main_god_only" && e.payload.get("read_unreplied") == Some(&json!(true))
    });
    assert!(unreplied.is_some(), "未回应的私聊应记已读未回应");
    for role in ["R01", "R02", "R03"] {
        assert!(
            !report.events.entries_for_role(role).iter().any(|e| e.event_id == unreplied.unwrap().event_id),
            "已读未回应审计记录不得泄漏给任何角色（含发送方）"
        );
    }
}

#[test]
fn p5_acceptance_13_single_provider_error_isolated_from_other_roles() {
    let fixture = Arc::new(Mutex::new(default_w01_script()));
    let calls = Arc::new(AtomicU64::new(0));
    let worker = {
        let fixture = fixture.clone();
        let calls = calls.clone();
        move |ctx: &RoleContext<'_>| -> Result<ScriptPayload, String> {
            calls.fetch_add(1, Ordering::SeqCst);
            if ctx.character_id == "R02" && ctx.call_type == CallType::Action {
                return Err("provider_http_500".into());
            }
            fixture.lock().unwrap().decide(ctx)
        }
    };
    let source = ParallelDecisionSource::new(Arc::new(WallClock), worker);
    let report = run_custom(data_dir(), Box::new(source), 5, Arc::new(VirtualClock::new()));

    assert!(calls.load(Ordering::SeqCst) > 0);
    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "ActionRejected"
                && e.actor_id.as_deref() == Some("R02")
                && e.payload.to_string().contains("provider_http_500")
        }),
        "R02 的 API 500 应被记录"
    );
    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "ActionSubmitted" && e.actor_id.as_deref() == Some("R01")
        }),
        "R01 应继续运行"
    );
    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "ActionSubmitted" && e.actor_id.as_deref() == Some("R03")
        }),
        "R03 应继续运行"
    );
    assert!(report.final_state.world_ended.is_some(), "单角色失败不得阻塞整局结算");
}

#[test]
fn p5_acceptance_24_three_roles_dispatched_concurrently_within_90s() {
    let gate = Arc::new((Mutex::new(0usize), Condvar::new()));
    let fixture = Arc::new(Mutex::new(default_w01_script()));
    let worker = {
        let gate = gate.clone();
        let fixture = fixture.clone();
        move |ctx: &RoleContext<'_>| -> Result<ScriptPayload, String> {
            if ctx.state.round == 1 && ctx.call_type == CallType::Communication {
                let (lock, cvar) = &*gate;
                let mut arrived = lock.lock().unwrap();
                *arrived += 1;
                if *arrived >= 3 {
                    cvar.notify_all();
                }
                let (arrived, timeout) = cvar
                    .wait_timeout_while(arrived, Duration::from_secs(2), |n| *n < 3)
                    .unwrap();
                let ok = *arrived >= 3 && !timeout.timed_out();
                drop(arrived);
                if !ok {
                    return Err("not_parallel".into());
                }
                std::thread::sleep(Duration::from_millis(30));
            }
            fixture.lock().unwrap().decide(ctx)
        }
    };
    let source = ParallelDecisionSource::new(Arc::new(WallClock), worker);
    let report = run_custom(data_dir(), Box::new(source), 5, Arc::new(WallClock));

    assert!(
        !report.events.entries.iter().any(|e| e.payload.to_string().contains("not_parallel")),
        "同一阶段 3 个角色请求必须真正并发发出"
    );
    let dispatched = dispatch_events(&report, "communication", 1);
    assert_eq!(dispatched.len(), 3, "第 1 回合通信阶段应有 3 路并发请求");
    let times: Vec<u64> = dispatched
        .iter()
        .map(|e| e.payload["dispatched_at_ms"].as_u64().unwrap())
        .collect();
    let span = times.iter().copied().max().unwrap() - times.iter().copied().min().unwrap();
    assert!(span < 2000, "日志时间戳差须 < 2 秒，实际 {}ms", span);
    assert!(
        report.stage_dispatches.iter().any(|d| {
            d.round == 1 && d.stage == "communication"
                && d.dispatched_at_ms.len() == 3 && d.dispatch_span_ms < 2000
        }),
        "阶段发出记录应体现 3 路并发"
    );
    let stage_sum = report.final_state.constants.ai_budget.stage_limits_seconds.communication
        + report.final_state.constants.ai_budget.stage_limits_seconds.private_reply
        + report.final_state.constants.ai_budget.stage_limits_seconds.action;
    assert!(stage_sum <= report.final_state.constants.ai_budget.round_deadline_seconds);
}

#[test]
fn p5_acceptance_29_private_reply_at_most_once_and_no_third_message() {
    let mut src = FixtureDecisionSource::default();
    src.insert(1, "R01", CallType::Communication, 0, comm_payload("R01", CommunicationKind::Public, None, "我先在厅里勘查"));
    src.insert(1, "R02", CallType::Communication, 0,
        comm_payload("R02", CommunicationKind::Private, Some("R03"), "走廊有痕迹 PRIVATE_SECRET_92831，一起去"));
    src.insert(1, "R03", CallType::PrivateReply, 0, reply_payload("R03", "R02", "收到，我先观察"));
    src.insert(1, "R03", CallType::PrivateReply, 1, reply_payload("R03", "R02", "再补一句，形成第三条"));
    for role in ["R01", "R02", "R03"] {
        src.insert(1, role, CallType::Action, 0, action_payload(role, "wait"));
    }
    let report = run_with(src, 5);

    let private_replies: Vec<_> = report.events.entries.iter().filter(|e| {
        e.event_type == "CommunicationSent"
            && e.visibility == "private"
            && e.payload.get("kind").and_then(Value::as_str) == Some("private_reply")
    }).collect();
    assert_eq!(private_replies.len(), 1, "一问一答最多 2 条消息，不得出现第三条");
    assert_eq!(
        dispatch_events(&report, "private_reply", 1).len(),
        1,
        "回应调用最多一次，不产生第三轮追问"
    );
    assert!(
        !report.events.entries.iter().any(|e| e.payload.to_string().contains("再补一句")),
        "第三条消息不得产生"
    );

    // 超出一问一答或目标非本回合私聊发送者的回应一律拒绝并写 CommunicationRejected。
    let mut src_invalid = FixtureDecisionSource::default();
    src_invalid.insert(1, "R02", CallType::Communication, 0,
        comm_payload("R02", CommunicationKind::Private, Some("R03"), "PRIVATE_SECRET_92831"));
    src_invalid.insert(1, "R03", CallType::PrivateReply, 0, reply_payload("R03", "R01", "回应给未私聊我的 R01"));
    for role in ["R01", "R02", "R03"] {
        src_invalid.insert(1, role, CallType::Action, 0, action_payload(role, "wait"));
    }
    let report_invalid = run_with(src_invalid, 5);
    assert!(
        report_invalid.events.entries.iter().any(|e| {
            e.event_type == "CommunicationRejected"
                && e.payload.to_string().contains("回应只能针对本回合已收到的有效私聊")
        }),
        "非法回应应写 CommunicationRejected"
    );

    // 多条私聊：仍只回应 1 条，其余已读未回应，不通知发送方。
    let mut src2 = FixtureDecisionSource::default();
    src2.insert(1, "R01", CallType::Communication, 0,
        comm_payload("R01", CommunicationKind::Private, Some("R03"), "我是 R01，秘密 A"));
    src2.insert(1, "R02", CallType::Communication, 0,
        comm_payload("R02", CommunicationKind::Private, Some("R03"), "我是 R02，秘密 B"));
    src2.insert(1, "R03", CallType::PrivateReply, 0, reply_payload("R03", "R01", "只回应 R01"));
    src2.insert(1, "R03", CallType::PrivateReply, 1, reply_payload("R03", "R02", "不该出现的第二次回应"));
    for role in ["R01", "R02", "R03"] {
        src2.insert(1, role, CallType::Action, 0, action_payload(role, "wait"));
    }
    let report2 = run_with(src2, 5);
    assert_eq!(
        report2.events.entries.iter().filter(|e| {
            e.event_type == "CommunicationSent"
                && e.visibility == "private"
                && e.payload.get("kind").and_then(Value::as_str) == Some("private_reply")
        }).count(),
        1,
        "收到多条私聊仍只回应 1 条"
    );
    assert!(report2.events.entries.iter().any(|e| {
        e.visibility == "main_god_only"
            && e.payload.get("read_unreplied") == Some(&json!(true))
            && e.payload["count"] == json!(1)
    }));
    assert!(
        !report2.events.entries_for_role("R02").iter().any(|e| {
            e.visibility == "main_god_only" || e.payload.get("read_unreplied").is_some()
        }),
        "不得通知发送方已读"
    );
}

#[test]
fn p5_acceptance_30_call_budget_covers_three_stages_without_phantom_reply_calls() {
    let report = run_with(default_w01_script(), 5);
    let comm = dispatch_events(&report, "communication", 1);
    let reply = dispatch_events(&report, "private_reply", 1);
    let action = dispatch_events(&report, "action", 1);
    assert_eq!(comm.len(), 3, "通信阶段 3 个角色各 1 次");
    assert_eq!(reply.len(), 1, "仅收到私聊的 R03 触发回应调用");
    assert_eq!(reply[0].actor_id.as_deref(), Some("R03"));
    assert_eq!(action.len(), 3, "行动阶段 3 个角色各 1 次");
    assert_eq!(report.final_state.logical_calls, 15);
    assert_eq!(report.final_state.request_attempts, 26);
    let limit = run_request_attempt_limit(
        report.final_state.characters.len() as u32,
        report.final_state.world.max_rounds,
        &report.final_state.constants.ai_budget,
    );
    assert!(report.final_state.request_attempts <= limit);
}

#[test]
fn p5_acceptance_31_round_deadline_cancels_pending_without_duplicate_submission() {
    let clock = Arc::new(VirtualClock::new());
    let source = AdvancingSource {
        inner: default_w01_script(),
        clock: clock.clone(),
        advance_ms: 91_000,
        trigger_stage: CallType::Action,
    };
    let report = run_custom(data_dir(), Box::new(source), 5, clock);

    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "AIRequestCancelled"
                && e.payload["reason"] == json!("round_deadline_reached")
        }),
        "超过 90 秒绝对截止应取消未完成请求"
    );
    assert!(
        !report.events.entries.iter().any(|e| {
            e.event_type == "ActionSubmitted" && e.round_id == 1
        }),
        "截止后本回合行动不应完成提交"
    );
    let comm_ids: Vec<_> = report.events.entries.iter()
        .filter(|e| e.event_type == "CommunicationSent")
        .map(|e| e.event_id.as_str())
        .collect();
    let unique: std::collections::BTreeSet<_> = comm_ids.iter().copied().collect();
    assert_eq!(comm_ids.len(), unique.len(), "已完成提交不得重复投递");
    assert!(report.final_state.world_ended.is_some(), "截止后应安全结算");
}

#[test]
fn p5_acceptance_35_absolute_boundary_enforced_with_replacement_and_exception_log() {
    let mut src = FixtureDecisionSource::default();
    for role in ["R01", "R02", "R03"] {
        src.insert(1, role, CallType::Action, 0, action_payload(role, "move_to_corridor"));
    }
    src.insert(2, "R01", CallType::Action, 0, action_payload("R01", "wait"));
    src.insert(2, "R02", CallType::Action, 0, action_payload("R02", "force_door"));
    src.insert(2, "R03", CallType::Action, 0, action_payload("R03", "wait"));
    src.insert(3, "R01", CallType::Action, 0, action_payload("R01", "wait"));
    src.insert(3, "R02", CallType::Action, 0, action_payload("R02", "wait"));
    src.insert(3, "R03", CallType::Action, 0, action_payload("R03", "enter_forbidden_area"));
    src.insert(3, "R03", CallType::Action, 1, action_payload("R03", "wait"));
    let report = run_with(src.clone(), 5);

    let violation = report.events.entries.iter().find(|e| {
        e.event_type == "BoundaryViolation" && e.actor_id.as_deref() == Some("R03")
    });
    assert!(violation.is_some(), "absolute 底线必须写 BoundaryViolation");
    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "ActionRejected"
                && e.payload["reason"] == json!("absolute_boundary_violation")
        }),
        "absolute 底线必须写 ActionRejected"
    );
    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "ActionSubmitted"
                && e.actor_id.as_deref() == Some("R03")
                && e.round_id == 3
                && e.payload["action_id"] == json!("wait")
        }),
        "触犯 absolute 底线后应允许一次替代行动（wait）"
    );
    assert!(
        !report.events.entries.iter().any(|e| {
            e.event_type == "WorldFactChanged" && e.payload.to_string().contains("scene:S03")
        }),
        "被拒的 forbidden_area 不得产生转场效果"
    );

    // strong / soft 不硬编码拦截；exception 按配置生效并写日志留痕。
    let loaded = load_data_dir(&data_dir()).unwrap();
    let r03 = loaded.characters.iter().find(|c| c.id == "R03").unwrap();
    let boundaries = &r03.boundaries;
    let action = loaded.worlds[0].scenes[1]
        .legal_actions.iter().find(|a| a.action_id == "enter_forbidden_area").unwrap();
    let mut state = EngineState::new(loaded.constants, loaded.rules, loaded.worlds[0].clone(), loaded.characters.clone());
    assert_eq!(validate_boundary(&state, "R03", action), BoundaryDecision::Allow); // S01 无 forbidden_sign 警示
    state.scene_by_character.insert("R03".into(), "S02".into());
    assert!(matches!(validate_boundary(&state, "R03", action), BoundaryDecision::Reject { .. }));
    assert_eq!(boundaries[0].severity, maingodspace_core::model::Severity::Absolute);

    let mut strong_state = state.clone();
    strong_state.characters.iter_mut().find(|c| c.id == "R03").unwrap().boundaries[0].severity =
        maingodspace_core::model::Severity::Strong;
    assert_eq!(
        validate_boundary(&strong_state, "R03", action),
        BoundaryDecision::Allow,
        "strong/soft 底线留给 AI 权衡，不得硬编码拦截"
    );

    let exception_dir = data_dir_with_boundary_exception("boundary");
    let report2 = run_with_exception(&exception_dir, src, 5);
    assert!(
        report2.events.entries.iter().any(|e| {
            e.event_type == "BoundaryViolation" && e.payload["exception_applied"] == json!(true)
        }),
        "exception 触发必须写日志"
    );
    assert!(
        report2.events.entries.iter().any(|e| {
            e.event_type == "ActionSubmitted"
                && e.actor_id.as_deref() == Some("R03")
                && e.round_id == 3
                && e.payload["action_id"] == json!("enter_forbidden_area")
        }),
        "满足 exception 时允许执行动作"
    );
}

fn run_with_exception(dir: &Path, source: FixtureDecisionSource, seed: u64) -> RunReport {
    run_custom(dir.to_path_buf(), Box::new(source.with_default_skip()), seed,
        Arc::new(VirtualClock::new()))
}

#[test]
fn p5_acceptance_52_concurrent_reservation_and_late_response_drop() {
    let fixture = Arc::new(Mutex::new(default_w01_script()));
    let source = TimingSource {
        inner: move |ctx: &RoleContext<'_>| fixture.lock().unwrap().decide(ctx),
        extra_ms: 36_000, // action 阶段上限 35 秒，超出 1 秒
        input_tokens: 500,
        output_tokens: 100,
        timed_out: false,
        only_stage: Some(CallType::Action),
    };
    let report = run_custom(data_dir(), Box::new(source), 5, Arc::new(VirtualClock::new()));

    let round1_late: Vec<_> = report.late_drops.iter()
        .filter(|d| d.round == 1 && d.stage == "action")
        .collect();
    assert_eq!(round1_late.len(), 3, "第 1 回合 3 路迟到响应应全部丢弃");
    assert_eq!(round1_late[0].over_by_seconds, 1);
    let late_events: Vec<_> = report.events.entries.iter()
        .filter(|e| e.event_type == "AIRequestLate" && e.round_id == 1)
        .collect();
    assert_eq!(late_events.len(), 3);
    for e in &late_events {
        assert!(e.payload.get("request_id").is_some());
        assert_eq!(e.payload["stage"], json!("action"));
        assert_eq!(e.payload["over_by_seconds"], json!(1));
    }
    assert!(report.final_state.input_tokens >= 1500, "迟到响应计入 token 统计");
    assert!(report.final_state.output_tokens >= 300);
    assert!(
        !report.events.entries.iter().any(|e| {
            e.event_type == "ActionSubmitted" && e.round_id == 1
        }),
        "迟到响应不得改状态、不得补记成功提交"
    );
    let limit = run_request_attempt_limit(
        report.final_state.characters.len() as u32,
        report.final_state.world.max_rounds,
        &report.final_state.constants.ai_budget,
    );
    assert!(report.final_state.request_attempts <= limit, "预占保证 request_attempts 不超上限");
}

#[test]
fn p5_acceptance_53_token_hard_cap_degrades_and_null_never_triggers() {
    let cap_input = data_dir_with_mutator("input", |v| {
        v["ai_budget"]["input_tokens_per_run"] = json!(3000);
    });
    let fixture = Arc::new(Mutex::new(default_w01_script()));
    let source = TimingSource {
        inner: move |ctx: &RoleContext<'_>| fixture.lock().unwrap().decide(ctx),
        extra_ms: 0,
        input_tokens: 3000,
        output_tokens: 0,
        timed_out: false,
        only_stage: Some(CallType::Communication),
    };
    let report = run_custom(cap_input, Box::new(source), 5, Arc::new(VirtualClock::new()));
    assert!(
        report.events.entries.iter().any(|e| {
            e.event_type == "AIRequestCancelled" && e.payload["reason"] == json!("token_cap_reached")
        }),
        "input_tokens_per_run 触顶后应取消后续请求"
    );
    assert!(
        !report.events.entries.iter().any(|e| {
            e.event_type == "AIRequestDispatched" && e.payload["stage"] != json!("communication")
        }),
        "触顶后不得再发起新请求"
    );
    assert!(report.final_state.world_ended.is_some(), "触顶后按安全结算收尾");

    let cap_output = data_dir_with_mutator("output", |v| {
        v["ai_budget"]["output_tokens_per_run"] = json!(800);
    });
    let fixture2 = Arc::new(Mutex::new(default_w01_script()));
    let source2 = TimingSource {
        inner: move |ctx: &RoleContext<'_>| fixture2.lock().unwrap().decide(ctx),
        extra_ms: 0,
        input_tokens: 0,
        output_tokens: 800,
        timed_out: false,
        only_stage: Some(CallType::Communication),
    };
    let report2 = run_custom(cap_output, Box::new(source2), 5, Arc::new(VirtualClock::new()));
    assert!(report2.events.entries.iter().any(|e| {
        e.event_type == "AIRequestCancelled" && e.payload["reason"] == json!("token_cap_reached")
    }));

    let normal = run_with(default_w01_script(), 5);
    assert!(normal.final_state.constants.ai_budget.input_tokens_per_run.is_none());
    assert!(normal.final_state.constants.ai_budget.output_tokens_per_run.is_none());
    assert!(
        !normal.events.entries.iter().any(|e| {
            e.event_type == "AIRequestCancelled" && e.payload["reason"] == json!("token_cap_reached")
        }),
        "默认 null 时不得误触发 token 硬顶"
    );
}
