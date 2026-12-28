// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P3 验收集成测试（规格 14.1.1 / 第 16 章）：4、5、6、23、28、36、37、40、45、46、50、54。
//! 全部断网运行；CLI 与桌面端共用同一套 run_world。

use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::event::audit_action_chain;
use maingodspace_core::model::{Phase, SaveSnapshot};
use maingodspace_core::schema::{load_data_dir, validate_snapshot};
use maingodspace_engine::command::{
    default_w01_script, validate_rewrite_fact, ActionIntent, CallType, DecisionSource,
    FixtureDecisionSource, RoleContext, ScriptPayload,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{
    run_world, run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink,
    RunOptions, RunRequest,
};
use serde_json::json;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn act(role: &str, action_id: &str, text: &str) -> ScriptPayload {
    ScriptPayload::Action(ActionIntent {
        character_id: role.into(),
        action_id: action_id.into(),
        target: None,
        intent_text: text.into(),
    })
}

/// D-027 后世界不再因 12 回合自动结束。旧 P3 测试沿用其事件/断言范围，
/// 由测试自己以第 12 回合结束时的 AbortWorld 指令作有界收束（不是 gameplay 规则）。
struct TestRoundGuard { calls: u32 }

impl PlayerCommandSink for TestRoundGuard {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == 24 {
            Some(PlayerCommand::AbortWorld { reason: "test only: end old P3 window at round 12".into() })
        } else { None }
    }
    fn report(&mut self, _outcome: &CommandOutcome) {}
}

fn run_with(source: FixtureDecisionSource, seed: u64) -> maingodspace_engine::RunReport {
    run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed,
            data_dir: data_dir(),
            source: Box::new(source.with_default_skip()),
            strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            player_commands: Some(Box::new(TestRoundGuard { calls: 0 })),
            ..RunOptions::default()
        },
    ).expect("W01 fixture 一局应能跑通")
}

fn new_state() -> EngineState {
    let data = load_data_dir(&data_dir()).expect("data/ 应通过 schema 校验");
    let world = data.worlds.iter().find(|w| w.world_id == "W01").cloned().unwrap();
    EngineState::new(data.constants, data.rules, world, data.characters)
}

#[test]
fn p3_acceptance_4_three_roles_auto_run_and_settle() {
    let report = run_with(default_w01_script(), 42);
    let submitted_roles: std::collections::BTreeSet<_> = report
        .events
        .entries
        .iter()
        .filter(|e| e.event_type == "ActionSubmitted")
        .map(|e| e.actor_id.clone().unwrap_or_default())
        .collect();
    assert_eq!(submitted_roles.len(), 3, "三名角色都应自动提交行动");
    let world_ended: Vec<_> = report.events.entries.iter()
        .filter(|e| e.event_type == "WorldEnded").collect();
    assert_eq!(world_ended.len(), 1, "WorldEnded 只写一次");
    assert_eq!(report.final_state.phase, Phase::WorldEnd);
    assert!(report.final_state.round <= report.final_state.world.max_rounds);
}

#[test]
fn p3_acceptance_5_worlds_and_scenes_defined_by_json_only() {
    let errs = run_world(RunRequest {
        world_id: "W99".into(),
        seed: 42,
        data_dir: data_dir(),
        source: Box::new(default_w01_script()),
        strict: false,
        clock: Arc::new(VirtualClock::new()),
    })
    .expect_err("自造世界必须被拒绝");
    assert!(errs.iter().any(|e| e.contains("世界 W99 不存在")), "{:?}", errs);

    let mut src = FixtureDecisionSource::default();
    src.insert(1, "R01", CallType::Action, 0, act("R01", "invent_scene", "我凭空造一个密室"));
    src.insert(1, "R02", CallType::Action, 0, act("R02", "wait", "等待"));
    src.insert(1, "R03", CallType::Action, 0, act("R03", "wait", "等待"));
    // 限制只跑 1 回合，避免后续 wait 干扰断言
    let report = run_with(src, 42);
    assert!(report.events.entries.iter().any(|e|
        e.event_type == "ActionRejected"
            && e.payload.get("action_id").and_then(|v| v.as_str()) == Some("invent_scene")
            && e.payload.get("reason").and_then(|v| v.as_str())
                .is_some_and(|r| r.contains("合法动作集"))));
    assert!(!report.events.entries.iter().any(|e|
        e.event_type == "WorldAdvanced"
            && e.payload.get("scene_to").and_then(|v| v.as_str()) == Some("S99")));
}

#[test]
fn p3_acceptance_6_action_must_be_in_scene_action_set() {
    let mut src = FixtureDecisionSource::default();
    src.insert(1, "R01", CallType::Action, 0, act("R01", "teleport_to_vault", "直接瞬移进库房"));
    src.insert(1, "R02", CallType::Action, 0, act("R02", "wait", "等待"));
    src.insert(1, "R03", CallType::Action, 0, act("R03", "wait", "等待"));
    let report = run_with(src, 42);
    assert!(report.events.entries.iter().any(|e|
        e.event_type == "ActionRejected"
            && e.payload.get("action_id").and_then(|v| v.as_str()) == Some("teleport_to_vault")));
    assert!(!report.events.entries.iter().any(|e|
        e.event_type == "ActionSubmitted"
            && e.payload.get("action_id").and_then(|v| v.as_str()) == Some("teleport_to_vault")));
}

#[test]
fn p3_acceptance_23_wait_observe_and_two_invalid_actions_fallback() {
    let data = load_data_dir(&data_dir()).unwrap();
    for world in &data.worlds {
        for scene in &world.scenes {
            let ids: Vec<&str> = scene.legal_actions.iter().map(|a| a.action_id.as_str()).collect();
            assert!(ids.contains(&"wait") && ids.contains(&"observe"),
                "场景 {} 缺少 wait / observe", scene.scene_id);
        }
    }

    let mut src = FixtureDecisionSource::default();
    src.insert(1, "R01", CallType::Action, 0, act("R01", "hack_mainframe", "非法动作 1"));
    src.insert(1, "R02", CallType::Action, 0, act("R02", "wait", "等待"));
    src.insert(1, "R03", CallType::Action, 0, act("R03", "wait", "等待"));
    src.insert(2, "R01", CallType::Action, 0, act("R01", "hack_mainframe", "非法动作 2"));
    src.insert(2, "R02", CallType::Action, 0, act("R02", "wait", "等待"));
    src.insert(2, "R03", CallType::Action, 0, act("R03", "wait", "等待"));
    let report = run_with(src, 42);

    assert!(report.events.entries.iter().any(|e|
        e.event_type == "ActionRejected"
            && e.payload.get("fallback_to_wait").and_then(|v| v.as_bool()) == Some(true)),
        "连续两次非法动作后应落 wait");
    assert!(report.events.entries.iter().any(|e|
        e.event_type == "ActionSubmitted"
            && e.actor_id.as_deref() == Some("R01")
            && e.payload.get("action_id").and_then(|v| v.as_str()) == Some("wait")
            && e.payload.get("intent").and_then(|v| v.as_str())
                .is_some_and(|s| s.contains("连续两次非法动作"))));
}

#[test]
fn p3_acceptance_28_communication_before_action() {
    let report = run_with(default_w01_script(), 42);
    let r1_calls: Vec<CallType> = report.call_order.iter()
        .filter(|(round, _)| *round == 1).map(|(_, c)| *c).collect();
    let pos_comm = r1_calls.iter().position(|c| *c == CallType::Communication).unwrap();
    let pos_reply = r1_calls.iter().position(|c| *c == CallType::PrivateReply).unwrap();
    let pos_action = r1_calls.iter().position(|c| *c == CallType::Action).unwrap();
    assert!(pos_comm < pos_reply && pos_reply < pos_action, "调用顺序应为通讯→回应→行动：{:?}", r1_calls);

    let reply_idx = report.events.entries.iter().position(|e|
        e.event_type == "CommunicationSent"
            && e.payload.get("kind").and_then(|v| v.as_str()) == Some("private_reply")).unwrap();
    let first_action_idx = report.events.entries.iter().position(|e|
        e.event_type == "ActionSubmitted").unwrap();
    assert!(reply_idx < first_action_idx, "本回合通讯投递完成后才提交行动");
}

#[test]
fn p3_acceptance_36_dynamic_precondition_recheck() {
    // seed 42 下 force_door 检定失败，R01 同回合的 enter_forbidden_area 在结算时重验失败。
    // R03 的 absolute 底线禁止进入 forbidden_sign 区域，故由 R01 执行转场。
    let failed = run_with(default_w01_script(), 42);
    assert!(failed.events.entries.iter().any(|e|
        e.event_type == "ActionRejected"
            && e.payload.get("reason").and_then(|v| v.as_str()) == Some("dynamic_precondition_failed")
            && e.actor_id.as_deref() == Some("R01")),
        "前序行动未解锁时，后续行动必须在结算时重验并拒绝");
    assert_eq!(failed.final_state.scene_by_character.get("R01").map(String::as_str), Some("S02"));

    // 枚举确定性 seed 找到 force_door 成功的一局，验证解锁后同回合后续行动可成立。
    let mut unlocked_seed = None;
    for seed in 1..=300u64 {
        let r = run_with(default_w01_script(), seed);
        if r.events.entries.iter().any(|e| e.event_type == "WorldFactChanged"
            && e.payload.get("fact_id").and_then(|v| v.as_str()) == Some("F03")) {
            unlocked_seed = Some(seed);
            break;
        }
    }
    let seed = unlocked_seed.expect("1..300 内应存在 force_door 成功的 seed");
    let ok = run_with(default_w01_script(), seed);
    assert_eq!(ok.final_state.scene_by_character.get("R01").map(String::as_str), Some("S03"),
        "seed={} 下门被解锁后 R01 同回合进入 S03（动态重验通过）", seed);
}

struct NoResolveReaction {
    inner: FixtureDecisionSource,
}

impl DecisionSource for NoResolveReaction {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        assert_ne!(ctx.state.phase, Phase::Resolve, "结算阶段不得追加临时反制调用");
        assert_ne!(ctx.state.phase, Phase::RoundEnd, "回合结束阶段不得追加行动调用");
        assert_ne!(ctx.state.phase, Phase::WorldEnd, "世界结束后不得再调用决策源");
        self.inner.decide(ctx)
    }
}

#[test]
fn p3_acceptance_37_no_late_reaction_in_resolve() {
    let source = NoResolveReaction { inner: default_w01_script() };
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed: 42,
            data_dir: data_dir(),
            source: Box::new(source),
            strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            player_commands: Some(Box::new(TestRoundGuard { calls: 0 })),
            ..RunOptions::default()
        },
    ).expect("结算阶段无临时反制应跑通");

    for round in 1..=report.final_state.round {
        let entries: Vec<_> = report.events.entries.iter()
            .filter(|e| e.round_id == round).collect();
        if let Some(last_check) = entries.iter().rposition(|e| e.event_type == "CheckResolved") {
            assert!(!entries[last_check + 1..].iter().any(|e| e.event_type == "ActionSubmitted"),
                "第 {} 回合检定之后不得再出现新行动提交（含临时反制）", round);
        }
    }
}

#[test]
fn p3_acceptance_40_event_correlation_and_chain_replay() {
    let report = run_with(default_w01_script(), 42);
    assert!(!report.events.entries.is_empty());
    for e in &report.events.entries {
        assert!(!e.event_id.is_empty() && e.round_id > 0 && !e.source.is_empty() && !e.correlation_id.is_empty(),
            "事件四要素缺失：{:?}", e);
    }
    let refs: Vec<_> = report.events.entries.iter().collect();
    let mut checked_chains = 0;
    for corr in std::collections::BTreeSet::from_iter(refs.iter().map(|e| e.correlation_id.as_str())) {
        let chain: Vec<_> = refs.iter().copied().filter(|e| e.correlation_id == corr).collect();
        if chain.iter().any(|e| e.event_type == "CheckResolved") {
            assert!(audit_action_chain(&chain, corr).is_empty(),
                "correlation_id={} 的事件链不可完整还原", corr);
            checked_chains += 1;
        }
    }
    assert!(checked_chains > 0, "至少应有一条含检定的完整行动链");
    assert_eq!(report.events.review_jsonl().lines().count(), report.events.entries.len());
    assert_eq!(report.events.to_jsonl().lines().count(), report.events.public_entries().len());
    assert!(!report.events.to_jsonl().contains("PRIVATE_SECRET_92831"), "公开日志不得出现私聊正文");
}

#[test]
fn p3_acceptance_45_phase_enum_and_transitions() {
    let data = load_data_dir(&data_dir()).unwrap();
    assert_eq!(Phase::ALL.len(), 8);
    assert_eq!(data.rules.phase_enum.len(), 8);
    for p in Phase::ALL {
        assert!(data.rules.phase_enum.contains(&p.as_str().to_string()));
    }

    let mut state = new_state();
    assert_eq!(state.phase, Phase::Broadcast);
    assert!(state.set_phase(Phase::Broadcast).is_err(), "不允许自转移");
    assert!(state.set_phase(Phase::Action).is_err(), "不允许跳过通讯阶段");
    state.set_phase(Phase::Communication).unwrap();
    state.set_phase(Phase::PrivateReply).unwrap();
    state.set_phase(Phase::Action).unwrap();
    state.set_phase(Phase::Resolve).unwrap();
    state.set_phase(Phase::RoundEnd).unwrap();
    state.set_phase(Phase::Broadcast).unwrap();
    state.set_phase(Phase::Communication).unwrap();
    state.set_phase(Phase::Action).unwrap();
    state.set_phase(Phase::Resolve).unwrap();
    state.set_phase(Phase::WorldEnd).unwrap();
    assert!(state.set_phase(Phase::Broadcast).is_err(), "world_end 锁存后不得再转移");

    // 存档里出现 8 枚举之外的 phase 值，加载阶段直接拒绝（不猜测迁移）。
    let snapshot_value = serde_json::to_value(state.to_snapshot()).unwrap();
    assert_eq!(snapshot_value["phase"], json!("world_end"));
    let mut bad = snapshot_value.clone();
    bad["phase"] = json!("unknown_phase");
    assert!(serde_json::from_value::<SaveSnapshot>(bad).is_err(),
        "未知 phase 枚举值必须拒绝加载");
    let valid: SaveSnapshot = serde_json::from_value(snapshot_value).unwrap();
    assert!(validate_snapshot(&valid, &data.rules).is_empty());
}

#[test]
fn p3_acceptance_46_fact_mutation_whitelist() {
    let mut state = new_state();
    assert!(validate_rewrite_fact(&state, "R01", "F01", &json!("locked")).is_ok(),
        "mutable:true 且已发现的 F01 允许改写");
    assert!(validate_rewrite_fact(&state, "R01", "objectives", &json!(["O01"])).is_err());
    assert!(validate_rewrite_fact(&state, "R01", "hp", &json!(0)).is_err());
    assert!(validate_rewrite_fact(&state, "R01", "F02", &json!("changed")).is_err(),
        "不可变事实 F02 必须拒绝");
    assert!(validate_rewrite_fact(&state, "R01", "F05", &json!(false)).is_err(),
        "未发现事实必须拒绝");

    let mut events = maingodspace_engine::events::EventBuilder::default();
    assert!(state.apply_effect("fact:station_map_note=changed", "R01", &mut events, "c1")
        .iter().any(|e| e.contains("不可变")), "不可变事实效果应被拒并留痕");
    assert!(state.apply_effect("fact:door_lock=locked", "R01", &mut events, "c1").is_empty());
    assert_eq!(state.fact_value("S01", "door_lock"), Some(&json!("locked")));
    assert!(events.entries.iter().any(|e| e.event_type == "WorldFactChanged"));
}

#[test]
fn p3_acceptance_50_review_readonly_and_private_isolation() {
    let report = run_with(default_w01_script(), 42);
    let secret = "PRIVATE_SECRET_92831";
    assert!(report.events.public_entries().iter()
        .all(|e| !e.payload.to_string().contains(secret)), "公开日志不得泄漏私聊正文");
    assert!(!report.events.entries_for_role("R01").iter()
        .any(|e| e.payload.to_string().contains(secret)), "第三方角色上下文不得包含私聊正文");
    assert!(report.events.entries_for_role("R02").iter()
        .any(|e| e.payload.to_string().contains(secret)), "发起方应见私聊正文");
    assert!(report.events.entries_for_role("R03").iter()
        .any(|e| e.payload.to_string().contains(secret)), "接收方应见私聊正文");
    let before_hash = report.events.hash();
    let review = report.events.review_entries();
    assert!(review.iter().any(|e| e.payload.to_string().contains(secret)), "主神复盘可见全文");
    assert_eq!(before_hash, report.events.hash(), "复盘只读，开合不改变事件日志");
}

#[test]
fn p3_acceptance_54_world_end_priority() {
    let data = load_data_dir(&data_dir()).unwrap();
    let rules = data.rules;
    let world = data.worlds.iter().find(|w| w.world_id == "W01").unwrap();
    let chars = data.characters;

    // 组合 A：同时满足 world_cleared 与 all_dead（D-027 后回合数本身不再触发结束）
    let mut a = EngineState::new(
        load_data_dir(&data_dir()).unwrap().constants,
        rules.clone(),
        world.clone(),
        chars.clone(),
    );
    a.objectives_completed.push("O01".into());
    for c in &mut a.characters { c.alive = false; }
    let (reason, dropped) = a.decide_world_end().unwrap();
    assert_eq!(reason, "all_dead");
    assert!(dropped.contains(&"world_cleared".to_string()));

    // 组合 B：玩家中止 + 目标达成 → player_aborted 优先
    let mut b = EngineState::new(
        load_data_dir(&data_dir()).unwrap().constants,
        rules.clone(),
        world.clone(),
        chars,
    );
    b.objectives_completed.push("O01".into());
    b.player_aborted = true;
    let (reason, dropped) = b.decide_world_end().unwrap();
    assert_eq!(reason, "player_aborted");
    assert!(dropped.contains(&"world_cleared".to_string()));

    // 弹窗未清空时不得提前判结束；清空后 WorldEnded 只写一次且锁存
    a.pending_prompts.push("prompt-1".into());
    a.lock_world_end();
    assert!(a.world_ended.is_none(), "弹窗队列未清空不得提前判全灭");
    a.pending_prompts.clear();
    a.lock_world_end();
    assert_eq!(a.world_ended.as_ref().unwrap().reason, "all_dead");
    assert!(a.set_phase(Phase::Broadcast).is_err());
}

#[test]
fn production_worlds_require_all_clear_objectives() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&dir).unwrap();
    let world = data.worlds.iter().find(|w| w.name == "无光的灯塔").unwrap().clone();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.objectives_completed.push("O02".into());
    assert!(state.decide_world_end().is_none(), "只完成 O02 不得提前通关");
    state.objectives_completed.push("O01".into());
    assert_eq!(state.decide_world_end().map(|(r, _)| r).as_deref(), Some("world_cleared"));
}
