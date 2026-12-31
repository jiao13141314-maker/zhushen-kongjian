// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P7 桌面 UI 与主神干预验收集成测试（规格 14.1.1 / 16 章）：
//! 9、10、11、12、17、25、26、27、34、46、49 与重掷窗口、UI 只读投影。
//! 全部断网、确定性、使用临时目录与纯内存状态，不污染 data/ 与工作区。

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use maingodspace_core::model::{EventEntry, Phase};
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::default_w01_script;
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::intervention::{
    apply_intervention_decision, decision_id_for, prompt_death_if_needed,
    InterventionChoice, InterventionDecision, InterventionResponse, InterventionSource,
};
use maingodspace_engine::persistence::data_version_lock;
use maingodspace_engine::player_intervention::{
    apply_player_command, apply_settlement_income, intervention_available, price_of, project_ui,
    CommandStatus, PlayerCommand, PlayerCommandSink, PlayerInterventionHook, RerollContext, RewardKind,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};
use serde_json::{json, Value};

static TEST_ID: AtomicU64 = AtomicU64::new(0);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn temp_dir(tag: &str) -> PathBuf {
    let id = TEST_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("mgs_p7_{}_{}_{}", tag, std::process::id(), id));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn fresh_state(seed: u64) -> (EngineState, EventBuilder) {
    let data = load_data_dir(&data_dir()).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, data.worlds[0].clone(), data.characters);
    state.seed = seed;
    (state, EventBuilder::default())
}

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) {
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

fn treasury_triplet(state: &EngineState) -> (i32, i32, i32) {
    (
        state.treasury.vault_balance,
        state.treasury.run_available,
        state.treasury.run_spent,
    )
}

#[test]
fn p7_acceptance_9_air_drop_deducts_and_leaves_trace() {
    let (mut state, mut events) = fresh_state(5);
    let cmd = PlayerCommand::AirDrop {
        item_id: "I05".into(),
        target_character_id: Some("R01".into()),
    };
    assert_eq!(price_of(&state, &cmd), 30, "价格必须来自 constants.json");
    let before = treasury_triplet(&state);
    let outcome = apply_player_command(&mut state, &mut events, &cmd, "r1-airdrop");
    assert_eq!(outcome.status, CommandStatus::Applied);
    assert_eq!(treasury_triplet(&state), (before.0 - 30, before.1 - 30, before.2 + 30));
    assert_eq!(state.interventions_used, 1);
    let used = events.entries.iter().find(|e| e.event_type == "InterventionUsed").unwrap();
    assert_eq!(used.payload["cost"], 30);
    assert_eq!(used.source, "player_intervention");
    let trace = events.entries.iter().find(|e| {
        e.event_type == "WorldAdvanced" && e.payload.get("air_drop_trace").is_some()
    }).unwrap();
    assert_eq!(trace.payload["air_drop_trace"]["item_id"], "I05");
    assert_eq!(trace.payload["air_drop_trace"]["scene_id"], "S01");
    // 9.3 空投不直接写入角色背包。
    assert!(state.inventory.values().all(|v| !v.iter().any(|i| i == "I05")));

    // 物品不在数据表则明确拒绝，不扣费。
    let bad = PlayerCommand::AirDrop { item_id: "I99".into(), target_character_id: None };
    let rejected = apply_player_command(&mut state, &mut events, &bad, "r1-airdrop-bad");
    assert_eq!(rejected.status, CommandStatus::Rejected);
    assert_eq!(treasury_triplet(&state), (before.0 - 30, before.1 - 30, before.2 + 30));
    assert_eq!(state.interventions_used, 1);
}

#[test]
fn p7_acceptance_10_reward_requires_confirmation_and_shows_price() {
    let (mut state, mut events) = fresh_state(5);
    let cmd = PlayerCommand::Reward {
        character_id: "R01".into(),
        reward: RewardKind::AttributePlus1,
        confirmed: false,
    };
    let price = price_of(&state, &cmd);
    assert_eq!(price, 120);
    let before = treasury_triplet(&state);
    let pending = apply_player_command(&mut state, &mut events, &cmd, "r1-reward");
    assert_eq!(pending.status, CommandStatus::ConfirmationRequired);
    assert_eq!(pending.price, Some(price));
    assert!(pending.message.contains("120"));
    assert_eq!(treasury_triplet(&state), before);
    assert_eq!(state.interventions_used, 0);

    let confirmed = PlayerCommand::Reward {
        character_id: "R01".into(),
        reward: RewardKind::AttributePlus1,
        confirmed: true,
    };
    let before_attr = state.character("R01").unwrap().attributes.body;
    let applied = apply_player_command(&mut state, &mut events, &confirmed, "r1-reward");
    assert_eq!(applied.status, CommandStatus::Applied);
    assert_eq!(treasury_triplet(&state), (before.0 - 120, before.1 - 120, before.2 + 120));
    assert_eq!(state.interventions_used, 1);
    assert!(state.character("R01").unwrap().attributes.body > before_attr);
    let anomaly = events.entries.iter().find(|e| {
        e.event_type == "WorldAdvanced" && e.payload.get("anomaly").is_some()
    }).unwrap();
    assert!(!anomaly.payload.to_string().contains("主神"), "不得暴露奖励来源");
}

#[test]
fn p7_acceptance_25_and_34_treasury_math_and_settlement_once() {
    // 验收 34：1000 → 获得 200 → 消费 100 → 金库 1100、本局可用 800、本局已花 100；不重复返还。
    let (mut state, mut events) = fresh_state(5);
    assert_eq!(treasury_triplet(&state), (1000, 700, 0));
    assert!(apply_settlement_income(&mut state, 200));
    assert_eq!(treasury_triplet(&state), (1200, 900, 0));
    assert!(!apply_settlement_income(&mut state, 200), "结束不得重复返还");
    let rewrite = PlayerCommand::RewriteFact {
        scene_id: "S01".into(), fact_id: "F01".into(), new_value: json!("unlocked"),
    };
    for i in 1..=2 {
        apply_player_command(&mut state, &mut events, &rewrite, &format!("r1-treasury-{}", i));
    }
    assert_eq!(treasury_triplet(&state), (1100, 800, 100));
    assert_eq!(state.interventions_used, 2);

    // 验收 25：多次不同类型干预后，金库 = 本局可用 + 本局已花，且均来自 constants 价格。
    let (mut state2, mut events2) = fresh_state(5);
    let cmds = [
        PlayerCommand::AirDrop { item_id: "I05".into(), target_character_id: None },
        PlayerCommand::Reward {
            character_id: "R01".into(), reward: RewardKind::SkillPlus1, confirmed: true,
        },
        PlayerCommand::RewriteFact {
            scene_id: "S02".into(), fact_id: "F03".into(), new_value: json!("unlocked"),
        },
    ];
    let mut spent = 0;
    for (i, cmd) in cmds.iter().enumerate() {
        let price = price_of(&state2, cmd);
        let out = apply_player_command(&mut state2, &mut events2, cmd, &format!("r1-mix-{}", i));
        assert_eq!(out.status, CommandStatus::Applied);
        spent += price;
        assert_eq!(treasury_triplet(&state2), (1000 - spent, 700 - spent, spent));
    }
    assert_eq!(spent, 30 + 80 + 50);
    assert_eq!(state2.interventions_used, 3);
    // 10.1 账本：金库 - 本局可用 = 未投入本局的 30%（300）；本局可用 + 本局已花 = 本局初始额度（700）。
    assert_eq!(state2.treasury.vault_balance - state2.treasury.run_available, 300);
    assert_eq!(state2.treasury.run_available + state2.treasury.run_spent, 700);
}

#[derive(Default)]
struct ScriptedPrompt {
    responses: Vec<InterventionResponse>,
    calls: usize,
}

impl InterventionSource for ScriptedPrompt {
    fn decide(&mut self, _character_id: &str, _decision_id: &str, _remaining_seconds: f64) -> InterventionResponse {
        let idx = self.calls;
        self.calls += 1;
        self.responses.get(idx).cloned().unwrap_or(InterventionResponse::Timeout)
    }
}

fn fatal_world_data() -> PathBuf {
    let root = temp_dir("51_data");
    copy_dir(&data_dir(), &root);
    let world_path = root.join("worlds/W01.json");
    let mut world: Value = fs::read_to_string(&world_path).unwrap().parse().unwrap();
    let actor = |id: &str, role: &str| json!({
        "action_id": id, "name": id, "description": "测试用致命动作",
        "target_type": "none", "preconditions": [], "check_type": "none",
        "difficulty": "simple", "costs": {}, "priority": "lethal",
        "success_effects": ["damage:99"], "failure_effects": [],
        "visibility": "public", "allowed_roles": [role]
    });
    if let Some(scenes) = world["scenes"].as_array_mut() {
        if let Some(s01) = scenes.iter_mut().find(|s| s["scene_id"] == "S01") {
            s01["legal_actions"].as_array_mut().unwrap().push(actor("fatal_r01", "R01"));
            s01["legal_actions"].as_array_mut().unwrap().push(actor("fatal_r02", "R02"));
        }
    }
    fs::write(&world_path, serde_json::to_string_pretty(&world).unwrap()).unwrap();
    root
}

fn fatal_script() -> maingodspace_engine::command::FixtureDecisionSource {
    use maingodspace_engine::command::{ActionIntent, CallType, FixtureDecisionSource, ScriptPayload};
    let mut src = FixtureDecisionSource::default().with_default_skip();
    for (role, action) in [("R01", "fatal_r01"), ("R02", "fatal_r02"), ("R03", "wait")] {
        src.insert(1, role, CallType::Action, 0, ScriptPayload::Action(ActionIntent {
            character_id: role.into(), action_id: action.into(), target: None,
            intent_text: "测试动作".into(),
        }));
    }
    src
}

#[test]
fn p7_acceptance_11_12_26_49_death_override_quota_and_timeout() {
    let data = fatal_world_data();
    let save = temp_dir("death_save");
    let loaded = load_data_dir(&data).unwrap();
    let lock = data_version_lock(&data, "W01").unwrap();

    // 验收 26：两人同时濒死，弹窗按 character_id 逐个出现，60 秒无应答按不干预并写 InterventionTimedOut。
    let timeouts = ScriptedPrompt {
        responses: vec![InterventionResponse::Timeout, InterventionResponse::Timeout],
        calls: 0,
    };
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data.clone(),
            source: Box::new(fatal_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save.clone()),
            intervention: Some(Box::new(timeouts)),
            resume: false,
            player_intervention: None,
            player_commands: Some(Box::new(AbortAtBoundary { calls: 0, at: 2 })),
            progression_commands: None,

                initial_lineup: None,},
    ).unwrap_or_else(|e| panic!("超时流程失败：{}", e.join("；")));
    let prompted: Vec<&EventEntry> = report.events.entries.iter()
        .filter(|e| e.event_type == "InterventionPrompted").collect();
    assert_eq!(prompted.len(), 2);
    assert_eq!(prompted[0].payload["character_id"], "R01");
    assert_eq!(prompted[1].payload["character_id"], "R02");
    assert_eq!(prompted[0].payload["queue_position"], 1);
    assert_eq!(prompted[1].payload["queue_position"], 2, "队列按 character_id 排序，一次只弹首位");
    assert_eq!(prompted[1].payload["queue_size"], 2);
    let timed_out = report.events.entries.iter()
        .filter(|e| e.event_type == "InterventionTimedOut").collect::<Vec<_>>();
    assert_eq!(timed_out.len(), 2);
    assert_eq!(timed_out[0].payload["timeout_seconds"], 60, "倒计时来自 constants.json");
    assert_eq!(report.final_state.death_override_used, 0);
    // R01/R02 被超时放弃后死亡；R03 仍活着。D-027 无回合上限，测试在第 2 回合边界主动中止世界，无结算收入。
    assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("player_aborted"));
    assert_eq!(report.final_state.treasury.vault_balance, 1000);

    // 验收 11 / 12 / 49：先干预 R01（HP=1、扣 100、异常现象），再拒绝 R02（正常死亡）。
    let save2 = temp_dir("death_save2");
    let mixed = ScriptedPrompt {
        responses: vec![
            InterventionResponse::Decision(InterventionDecision {
                decision_id: decision_id_for(1, "R01"),
                character_id: "R01".into(),
                choice: InterventionChoice::Intervene,
            }),
            InterventionResponse::Decision(InterventionDecision {
                decision_id: decision_id_for(1, "R02"),
                character_id: "R02".into(),
                choice: InterventionChoice::Decline,
            }),
        ],
        calls: 0,
    };
    let report2 = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data.clone(),
            source: Box::new(fatal_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save2.clone()),
            intervention: Some(Box::new(mixed)),
            resume: false,
            player_intervention: None,
            player_commands: Some(Box::new(AbortAtBoundary { calls: 0, at: 2 })),
            progression_commands: None,

                initial_lineup: None,},
    ).unwrap_or_else(|e| panic!("混合决策失败：{}", e.join("；")));
    let st = &report2.final_state;
    assert_eq!(st.character("R01").unwrap().status.hp, 1);
    assert!(!st.character("R02").unwrap().alive);
    // 干预扣 100 后 900/600；R03 还活着，测试在第 2 回合边界主动中止（无结算收入）。
    assert_eq!(st.treasury.vault_balance, 900);
    assert_eq!(st.treasury.run_available, 600);
    assert_eq!(st.treasury.run_spent, 100);
    assert_eq!(st.interventions_used, 2); // 一次免死干预 + 第 1 回合结束的测试中止指令
    assert_eq!(st.death_override_used, 1);
    let anomaly = report2.events.entries.iter().find(|e| {
        e.event_type == "WorldAdvanced" && e.payload.get("anomaly").is_some()
    }).unwrap();
    assert_eq!(anomaly.payload["anomaly"], "他被什么东西拽回来了");
    assert!(report2.events.entries.iter().any(|e| e.event_type == "CharacterDied"
        && e.actor_id.as_deref() == Some("R02")));

    // 验收 49：免死计入 3 次总干预额度，第 3 次后所有干预入口置灰，不再弹第 4 次。
    let (mut state, mut events) = fresh_state(5);
    state.interventions_used = 3;
    state.death_override_used = 1;
    assert!(!intervention_available(&state));
    let view = project_ui(&state, &events);
    assert_eq!(view.interventions_remaining, 0);
    assert!(view.intervention_entries.iter().all(|e| !e.enabled));
    assert_eq!(view.death_override_remaining, 1);
    state.character_mut("R01").unwrap().status.hp = 0;
    assert!(prompt_death_if_needed(&mut state, &mut events, "R01", "r1-quota").is_none());
    assert!(!state.character("R01").unwrap().alive, "总干预额度用尽不应再弹免死窗");
    assert!(events.entries.iter().any(|e| e.event_type == "CharacterDied"
        && e.payload["intervention_quota_exhausted"] == true));
    assert!(loaded.rules.re_roll_max_index == 1);
    assert_eq!(lock["constants_version"], "1.4.0");
    fs::remove_dir_all(&data).unwrap();
    fs::remove_dir_all(&save).unwrap();
    fs::remove_dir_all(&save2).unwrap();
}

#[test]
fn p7_acceptance_46_fact_mutation_whitelist_and_rejections() {
    let (mut state, mut events) = fresh_state(5);
    let before = treasury_triplet(&state);
    // 命中 mutable 白名单：S01:F01 door_lock。
    let ok = PlayerCommand::RewriteFact {
        scene_id: "S02".into(), fact_id: "F03".into(), new_value: json!("unlocked"),
    };
    let res = apply_player_command(&mut state, &mut events, &ok, "r1-fact");
    assert_eq!(res.status, CommandStatus::Applied);
    assert_eq!(state.facts["S02:F03"], json!("unlocked"));
    let changed = events.entries.iter().find(|e| e.event_type == "WorldFactChanged").unwrap();
    assert_eq!(changed.payload["field_path"], "S02:F03");
    assert_eq!(changed.payload["before"], "locked");
    assert_eq!(changed.payload["after"], "unlocked");
    assert_eq!(changed.visibility, "public", "改写走普通事件可见性路径，不直接塞进 cognition");

    // 越界：不可变事实、未发现事实、越权值、不存在的场景。
    let bad_cases = [
        PlayerCommand::RewriteFact { scene_id: "S01".into(), fact_id: "F02".into(), new_value: json!("x") },
        PlayerCommand::RewriteFact { scene_id: "S03".into(), fact_id: "F05".into(), new_value: json!(true) },
        PlayerCommand::RewriteFact { scene_id: "S01".into(), fact_id: "F01".into(), new_value: json!("invalid") },
        PlayerCommand::RewriteFact { scene_id: "S99".into(), fact_id: "F01".into(), new_value: json!("unlocked") },
    ];
    for (i, cmd) in bad_cases.iter().enumerate() {
        let out = apply_player_command(&mut state, &mut events, cmd, &format!("r1-bad-{}", i));
        assert_eq!(out.status, CommandStatus::Rejected, "应拒绝 {:?}", cmd);
    }
    assert_eq!(state.interventions_used, 1);
    assert_eq!(treasury_triplet(&state), (before.0 - 50, before.1 - 50, before.2 + 50));
    // 加载校验：非事实字段标 mutable 直接拒绝加载。
    let root = temp_dir("bad_schema");
    copy_dir(&data_dir(), &root);
    let path = root.join("worlds/W01.json");
    let mut world: Value = fs::read_to_string(&path).unwrap().parse().unwrap();
    world["max_rounds"] = json!(12);
    world["mutable"] = json!(true);
    fs::write(&path, serde_json::to_string_pretty(&world).unwrap()).unwrap();
    let errs = load_data_dir(&root).unwrap_err();
    assert!(errs.iter().any(|e| e.contains("mutable")), "{:?}", errs);
    fs::remove_dir_all(&root).unwrap();
}

struct RerollOnce {
    fired: bool,
    target: Option<(String, String, String)>,
}

/// 无限回合后由测试自行在指定边界中止，避免重掷失败后原地等一个永远不来的回合上限。
struct AbortAtBoundary { calls: u32, at: u32 }

impl PlayerCommandSink for AbortAtBoundary {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == self.at {
            Some(PlayerCommand::AbortWorld { reason: "测试收束：重掷后不再推进".into() })
        } else {
            None
        }
    }
    fn report(&mut self, _outcome: &maingodspace_engine::CommandOutcome) {}
}

impl PlayerInterventionHook for RerollOnce {
    fn reroll_decision(&mut self, context: &RerollContext) -> Option<PlayerCommand> {
        if self.fired {
            return None;
        }
        if let Some((action_id, check_id, character_id)) = &self.target {
            if context.action_id != *action_id || context.check_id != *check_id
                || context.character_id != *character_id
            {
                return None;
            }
        }
        self.fired = true;
        Some(PlayerCommand::Reroll {
            character_id: context.character_id.clone(),
            action_id: context.action_id.clone(),
            check_id: context.check_id.clone(),
        })
    }
}

#[test]
fn p7_reroll_window_keeps_old_check_and_charges_once() {
    let root = temp_dir("reroll");
    let save = root.join("save");
    let hook = RerollOnce { fired: false, target: None };
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data_dir(),
            source: Box::new(default_w01_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save.clone()),
            intervention: None,
            resume: false,
            player_intervention: Some(Box::new(hook)),
            // 每回合开始/结束各 drain 一次：第 5 次是第 3 回合开始，已在第 2 回合力门检定触发重掷。
            player_commands: Some(Box::new(AbortAtBoundary { calls: 0, at: 5 })),
            progression_commands: None,

                initial_lineup: None,},
    ).unwrap_or_else(|e| panic!("重掷运行失败：{}", e.join("；")));
    let checks: Vec<&EventEntry> = report.events.entries.iter()
        .filter(|e| e.event_type == "CheckResolved").collect();
    let rerolled: Vec<&&EventEntry> = checks.iter()
        .filter(|e| e.payload.get("re_roll_index").and_then(Value::as_u64) == Some(1)).collect();
    assert_eq!(rerolled.len(), 1, "同一检定最多重掷 1 次，且保留原 CheckResolved");
    assert!(checks.len() >= 2);
    let used: Vec<&EventEntry> = report.events.entries.iter()
        .filter(|e| e.event_type == "InterventionUsed" && e.payload["kind"] == "reroll").collect();
    assert_eq!(used.len(), 1);
    assert_eq!(used[0].payload["cost"], 40);
    assert_eq!(report.final_state.interventions_used, 2); // 一次重掷 + 第 3 回合开始的测试中止指令
    // 重掷扣 40 后 960/660；重掷改变检定走向，第 3 回合开始前由测试指令主动中止世界（无保底收益）。
    assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("player_aborted"));
    assert_eq!(report.final_state.treasury.vault_balance, 960);
    assert_eq!(report.final_state.treasury.run_available, 660);
    assert_eq!(report.final_state.treasury.run_spent, 40);
    assert_eq!(report.final_state.phase, Phase::WorldEnd);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p7_ui_projection_and_review_readonly_filters() {
    let (mut state, mut events) = fresh_state(5);
    events.push("CommunicationSent", Some("R01"), Some("R02"),
        json!({"kind": "private", "body": "PRIVATE_SECRET_92831"}),
        "private", "ai_intent", 1, "r1-private_reply-R01", 1);
    events.push("MemoryCreated", Some("R02"), None,
        json!({"read_unreplied": true}), "main_god_only", "program", 1, "r1-private_reply-R02", 1);
    let view = project_ui(&state, &events);
    assert_eq!(view.world_id, "W01");
    assert_eq!(view.characters.len(), 3);
    assert_eq!(view.treasury["vault_balance"], 1000);
    assert_eq!(view.interventions_used, 0);
    assert_eq!(view.interventions_remaining, 3);
    assert_eq!(view.death_override_remaining, 2);
    assert!(view.intervention_entries.iter().any(|e| e.kind == "air_drop" && e.price == 30));
    assert!(view.intervention_entries.iter().any(|e| e.kind == "reroll" && e.price == 40));
    assert!(view.prompt.is_none());
    // 主神复盘三档过滤：含私聊全文，公开档不含正文，第三方上下文不可见。
    let review_all = view.events.iter().filter(|_| true).count();
    assert_eq!(review_all, 2);
    let public_only = view.events.iter().filter(|e| e.visibility == "public").count();
    assert_eq!(public_only, 0);
    assert!(view.events.iter().any(|e| e.payload.to_string().contains("PRIVATE_SECRET_92831")));
    let third_party = events.entries_for_role("R03");
    assert!(third_party.iter().all(|e| !e.payload.to_string().contains("PRIVATE_SECRET_92831")));
    assert!(events.to_jsonl().find("PRIVATE_SECRET_92831").is_none());

    // 免死弹窗投影：队列首位、倒计时与两个明确选择由 UI 呈现，Engine 状态不变。
    state.phase = Phase::Resolve;
    state.character_mut("R01").unwrap().status.hp = 0;
    prompt_death_if_needed(&mut state, &mut events, "R01", "r1-resolve-R01");
    let view = project_ui(&state, &events);
    assert_eq!(state.phase, Phase::AwaitingIntervention);
    let prompt = view.prompt.unwrap();
    assert_eq!(prompt.character_id, "R01");
    assert_eq!(prompt.decision_id, decision_id_for(1, "R01"));
    assert_eq!(prompt.remaining_seconds, 60.0);
    assert_eq!(prompt.queue_position, 1);
    assert_eq!(prompt.queue_size, 1);
    assert!(!intervention_available(&state));
    let before_hash = events.hash();
    apply_intervention_decision(
        &mut state, &mut events,
        &InterventionDecision {
            decision_id: prompt.decision_id,
            character_id: "R01".into(),
            choice: InterventionChoice::Decline,
        },
        "r1-awaiting_intervention-R01",
    ).unwrap();
    assert_ne!(events.hash(), before_hash);
    assert_eq!(state.character("R01").unwrap().status.hp, 0);
}

struct QueuedCommands {
    pending: Vec<PlayerCommand>,
    outcomes: Vec<maingodspace_engine::CommandOutcome>,
}

impl PlayerCommandSink for QueuedCommands {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        if self.pending.is_empty() { None } else { Some(self.pending.remove(0)) }
    }
    fn report(&mut self, outcome: &maingodspace_engine::CommandOutcome) {
        self.outcomes.push(outcome.clone());
    }
}

#[test]
fn p7_player_command_sink_executes_at_stage_boundary() {
    let root = temp_dir("sink");
    let save = root.join("save");
    let sink = QueuedCommands {
        pending: vec![
            PlayerCommand::AirDrop { item_id: "I05".into(), target_character_id: None },
            PlayerCommand::AbortWorld { reason: "玩家中止".into() },
        ],
        outcomes: Vec::new(),
    };
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data_dir(),
            source: Box::new(default_w01_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save.clone()),
            intervention: None,
            resume: false,
            player_intervention: None,
            player_commands: Some(Box::new(sink)),
            progression_commands: None,

                initial_lineup: None,},
    ).unwrap_or_else(|e| panic!("指令队列运行失败：{}", e.join("；")));
    assert_eq!(report.final_state.interventions_used, 2);
    assert_eq!(report.final_state.treasury.vault_balance, 970);
    assert_eq!(report.final_state.treasury.run_available, 670);
    assert_eq!(report.final_state.treasury.run_spent, 30);
    assert!(report.final_state.player_aborted);
    assert_eq!(report.final_state.world_ended.as_ref().unwrap().reason, "player_aborted");
    assert_eq!(report.events.entries.iter().filter(|e| e.event_type == "WorldEnded").count(), 1);
    assert!(report.events.entries.iter().any(|e| {
        e.event_type == "WorldAdvanced" && e.payload.get("air_drop_trace").is_some()
    }));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p7_acceptance_17_27_architecture_no_second_process_and_core_independent() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tauri_toml = fs::read_to_string(root.join("apps/desktop/src-tauri/Cargo.toml")).unwrap();
    let tauri_main = fs::read_to_string(root.join("apps/desktop/src-tauri/src/main.rs")).unwrap();
    let core_lib = fs::read_to_string(root.join("packages/core/src/lib.rs")).unwrap();
    assert!(tauri_toml.contains("maingodspace-engine = { path = \"../../engine\" }"));
    assert!(tauri_main.contains("maingodspace_engine"), "桌面壳必须直接链接 Engine 库");
    assert!(!tauri_main.contains("Command::new"), "不得另起第二个进程");
    assert!(!tauri_main.contains("localhost"), "不得通过 localhost 服务通信");
    assert!(!core_lib.contains("desktop"), "Core 不得依赖桌面 UI（验收 17）");
}
