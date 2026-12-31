// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P8 永久成长与多周目自动化验收（规格 11.1～11.6 / 4.1.1 / 4.5 / 验收 16）。

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use maingodspace_core::progression::{
    evaluate_achievements, validate_character_behavioral, validate_progression_config,
    ATTRIBUTE_NAMES,
};
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::default_w01_script;
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::persistence::{
    data_version_lock, load_logs_truncated, load_snapshot, save_snapshot, write_logs,
};
use maingodspace_engine::player_intervention::project_ui;
use maingodspace_engine::progression::{
    apply_progression_command, apply_progression_command_to_save, apply_world_end_progression,
    carry_progression, load_progression_config, restore_progression, talent_check_modifier,
    try_first_death_exemption, ProgressionCommand, ProgressionCommandSink, ProgressionOutcome,
};
use maingodspace_engine::state::{EngineState, WorldEndRecord};
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn fresh_state() -> (EngineState, EventBuilder) {
    let dir = data_dir();
    let data = load_data_dir(&dir).unwrap();
    let cfg = load_progression_config(&dir).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, data.worlds[0].clone(), data.characters);
    state.seed = 5;
    state.progression = cfg;
    (state, EventBuilder::default())
}

fn end_world(state: &mut EngineState, events: &mut EventBuilder, reason: &str) {
    state.world_ended = Some(WorldEndRecord {
        reason: reason.into(),
        dropped_reasons: vec![],
        round: state.round,
    });
    apply_world_end_progression(state, events, "p8-world-end");
}

#[test]
fn p8_acceptance_16_inheritance_changes_stats() {
    let (mut state, mut events) = fresh_state();
    // 死亡角色生成记忆体，且绝不复活。
    if let Some(r02) = state.characters.iter_mut().find(|c| c.id == "R02") {
        r02.status.hp = 0;
        r02.alive = false;
    }
    end_world(&mut state, &mut events, "world_cleared");
    assert!(!state.characters.iter().find(|c| c.id == "R02").unwrap().alive);
    assert_eq!(state.memory_bodies.len(), 1);
    let memory_id = state.memory_bodies[0].memory_id.clone();
    assert_eq!(state.memory_bodies[0].character_id, "R02");
    assert!(events.entries.iter().any(|e| e.event_type == "MemoryCreated"
        && e.payload.get("is_resurrection").and_then(|v| v.as_bool()) == Some(false)));

    let before = state.character("R03").unwrap().attributes.observation;
    assert_eq!(before, 3);
    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ApplyInheritance {
            memory_id: memory_id.clone(),
            target_character_id: "R03".into(),
            kind: "attribute".into(),
            name: "观察".into(),
        },
        "p8-inheritance",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    let after = state.character("R03").unwrap().attributes.observation;
    assert_eq!(after, 4, "验收 16：继承必须真实改变新角色属性");

    let ev = events.entries.iter().find(|e| e.event_type == "InheritanceApplied").unwrap();
    assert_eq!(ev.payload["source_memory_id"], memory_id);
    assert_eq!(ev.payload["copied_kind"], "attribute");
    assert_eq!(ev.payload["copied_name"], "观察");
    assert_eq!(ev.payload["before_value"], 3);
    assert_eq!(ev.payload["after_value"], 4);
    assert_eq!(state.inheritance_records.len(), 1);
    assert_eq!(state.inheritance_records[0].after_value, 4);
    assert!(state.memory_bodies[0].consumed);
    assert_eq!(state.counters.get("inheritance_applied").copied(), Some(1));
    // 未完成任何目标且有人死亡 → D-015 通关 C 级 +50（无奖金），随后继承扣 100：1050-100=950 / 750-100=650。
    assert_eq!(state.treasury.vault_balance, 950);
    assert_eq!(state.treasury.run_available, 650);

    // 每角色最多继承 1 次，且记忆体已消耗。
    let again = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ApplyInheritance {
            memory_id,
            target_character_id: "R03".into(),
            kind: "attribute".into(),
            name: "观察".into(),
        },
        "p8-inheritance-repeat",
    );
    assert!(!again.accepted);
}

#[test]
fn p8_inheritance_skill_and_caps_are_enforced() {
    let (mut state, mut events) = fresh_state();
    let mut memory = state.memory_bodies.first().cloned().unwrap_or_else(|| {
        let r02 = state.character("R02").unwrap().clone();
        maingodspace_core::progression::freeze_memory(
            &r02, "W01", 1, "MEM-R02-1".into(), vec![], vec!["生前记忆".into()],
        )
    });
    memory.frozen.skills.insert("强袭".into(), 2);
    memory.frozen.attributes.body = 5;
    state.memory_bodies.push(memory.clone());

    let skill_ok = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ApplyInheritance {
            memory_id: memory.memory_id.clone(),
            target_character_id: "R02".into(),
            kind: "skill".into(),
            name: "强袭".into(),
        },
        "p8-skill",
    );
    assert!(skill_ok.accepted, "{}", skill_ok.message);
    assert_eq!(state.character("R02").unwrap().skills.get("强袭"), Some(&3));

    // 属性已达上限 5，不得继续叠加（使用尚无继承记录的 R03 与独立记忆体）。
    let mut cap_memory = memory.clone();
    cap_memory.memory_id = "MEM-CAP-1".into();
    cap_memory.consumed = false;
    state.memory_bodies.push(cap_memory.clone());
    if let Some(c) = state.characters.iter_mut().find(|c| c.id == "R03") {
        c.attributes.body = 5;
    }
    let cap_reject = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ApplyInheritance {
            memory_id: cap_memory.memory_id,
            target_character_id: "R03".into(),
            kind: "attribute".into(),
            name: "体魄".into(),
        },
        "p8-cap",
    );
    assert!(!cap_reject.accepted);
    assert_eq!(state.character("R03").unwrap().attributes.body, 5);
    assert!(cap_reject.message.contains("上限 5"));

    // 已消耗记忆体不可再次作为来源。
    let consumed_reject = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ApplyInheritance {
            memory_id: memory.memory_id,
            target_character_id: "R03".into(),
            kind: "attribute".into(),
            name: "观察".into(),
        },
        "p8-consumed",
    );
    assert!(!consumed_reject.accepted);
}

#[test]
fn p8_recruitment_is_programmatic_and_bounded() {
    let (mut state, mut events) = fresh_state();
    state.growth.space_level = 2;

    let locked = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::Recruit { tendency: "cautious".into() },
        "p8-recruit-lock",
    );
    assert!(locked.accepted);
    assert_eq!(state.recruit_candidates.len(), 3);
    assert_eq!(state.treasury.vault_balance, 900);
    let ranges = &state.progression.recruitment.attribute_ranges["cautious"];
    for card in &state.recruit_candidates {
        assert!(validate_character_behavioral(card).is_empty(), "招募角色卡必须行为可验证");
        assert!(card.boundaries.iter().any(|b| b.severity == maingodspace_core::model::Severity::Absolute));
        assert!((ranges["体魄"][0]..=ranges["体魄"][1]).contains(&card.attributes.body));
        assert!((ranges["观察"][0]..=ranges["观察"][1]).contains(&card.attributes.observation));
        assert!((ranges["交际"][0]..=ranges["交际"][1]).contains(&card.attributes.social));
        assert!((ranges["意志"][0]..=ranges["意志"][1]).contains(&card.attributes.will));
        for attr in ATTRIBUTE_NAMES {
            assert!((1..=5).contains(&card.attributes.get(match attr {
                "体魄" => maingodspace_core::model::CheckAttr::Body,
                "观察" => maingodspace_core::model::CheckAttr::Observation,
                "交际" => maingodspace_core::model::CheckAttr::Social,
                _ => maingodspace_core::model::CheckAttr::Will,
            })));
        }
    }
    let deterministic = state.recruit_candidates.clone();
    let first_id = deterministic[0].id.clone();

    let hired = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::HireCandidate { candidate_id: first_id.clone() },
        "p8-hire",
    );
    assert!(hired.accepted);
    assert!(state.characters.iter().any(|c| c.id == first_id));
    assert!(state.recruit_candidates.is_empty());
    assert!(events.entries.iter().any(|e| e.event_type == "CharacterRecruited"
        && e.target_id.as_deref() == Some(first_id.as_str())));
    assert_eq!(state.counters.get("recruited_characters").copied(), Some(1));

    // 有限刷新：每次招募最多刷新 1 次，不得无限刷新完美属性。
    let recruit2 = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::Recruit { tendency: "aggressive".into() },
        "p8-recruit-2",
    );
    assert!(recruit2.accepted);
    let refresh1 = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::RefreshCandidates { tendency: "aggressive".into() },
        "p8-refresh-1",
    );
    assert!(refresh1.accepted);
    let refresh2 = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::RefreshCandidates { tendency: "aggressive".into() },
        "p8-refresh-2",
    );
    assert!(!refresh2.accepted);
    assert!(refresh2.message.contains("刷新次数已用尽"));
    assert_ne!(state.recruit_candidates[0].id, first_id);
}

#[test]
fn p8_space_level_talents_and_achievements_follow_counters() {
    let (mut state, mut events) = fresh_state();
    assert_eq!(state.growth.space_level, 1);

    let denied = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::UpgradeSpaceLevel,
        "p8-upgrade-denied",
    );
    assert!(!denied.accepted);
    assert!(denied.message.contains("worlds_cleared"));

    state.counters.insert("worlds_cleared".into(), 1);
    let ok = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::UpgradeSpaceLevel,
        "p8-upgrade-ok",
    );
    assert!(ok.accepted, "{}", ok.message);
    assert_eq!(state.growth.space_level, 2);
    assert_eq!(state.treasury.vault_balance, 400);
    assert!(events.entries.iter().any(|e| e.event_type == "SpaceLevelUp"
        && e.payload["level"] == 2));

    let talent_ok = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ActivateTalent {
            talent_id: "T_CHECK_PLUS1".into(),
            character_id: "R01".into(),
        },
        "p8-talent",
    );
    assert!(talent_ok.accepted);
    assert_eq!(talent_check_modifier(&state, "R01"), 1);
    assert_eq!(talent_check_modifier(&state, "R02"), 0);
    assert!(events.entries.iter().any(|e| e.event_type == "TalentActivated"));

    // 2 级只有 1 个天赋槽。
    let talent_denied = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ActivateTalent {
            talent_id: "T_FIRST_DEATH_EXEMPTION".into(),
            character_id: "R02".into(),
        },
        "p8-talent-slot",
    );
    assert!(!talent_denied.accepted);

    // 成就由 Core 纯函数按计数器判定。
    let mut counters = state.counters.clone();
    counters.insert("zero_death_times".into(), 1);
    counters.insert("inheritance_applied".into(), 1);
    let achieved = evaluate_achievements(&counters, &state.progression);
    assert!(achieved.contains(&"worlds_cleared".to_string()));
    assert!(achieved.contains(&"zero_death_times".to_string()));
    assert!(achieved.contains(&"inheritance_applied".to_string()));
}

#[test]
fn p8_first_death_exemption_talent_respects_cost_and_once_per_career() {
    let (mut state, mut events) = fresh_state();
    state.growth.space_level = 3;
    assert!(apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::ActivateTalent {
            talent_id: "T_FIRST_DEATH_EXEMPTION".into(),
            character_id: "R02".into(),
        },
        "p8-exempt-activate",
    ).accepted);
    if let Some(c) = state.characters.iter_mut().find(|c| c.id == "R02") {
        c.status.hp = 0;
        c.alive = false;
    }
    assert!(try_first_death_exemption(&mut state, &mut events, "R02", "p8-exempt"));
    let c = state.character("R02").unwrap();
    assert!(c.alive);
    assert_eq!(c.status.hp, 1);
    assert_eq!(state.treasury.vault_balance, 900);
    assert_eq!(state.treasury.run_available, 600);
    assert!(events.entries.iter().any(|e| e.event_type == "TalentTriggered"
        && e.payload["talent_id"] == "T_FIRST_DEATH_EXEMPTION"));

    if let Some(c) = state.characters.iter_mut().find(|c| c.id == "R02") {
        c.status.hp = 0;
        c.alive = false;
    }
    assert!(!try_first_death_exemption(&mut state, &mut events, "R02", "p8-exempt-2"));
}

#[test]
fn p8_progression_persists_atomically_and_carries_across_cycles() {
    let dir = data_dir();
    let lock = data_version_lock(&dir, "W01").unwrap();
    let (mut state, mut events) = fresh_state();
    state.counters.insert("worlds_cleared".into(), 1);
    assert!(apply_progression_command(
        &mut state, &mut events, &ProgressionCommand::UpgradeSpaceLevel, "p8-persist-upgrade"
    ).accepted);
    if let Some(r01) = state.characters.iter_mut().find(|c| c.id == "R01") {
        r01.status.hp = 0;
        r01.alive = false;
    }
    end_world(&mut state, &mut events, "world_cleared");
    assert_eq!(state.counters.get("worlds_cleared").copied(), Some(2));

    let save_dir = std::env::temp_dir().join("mgs_p8_save_roundtrip");
    let _ = fs::remove_dir_all(&save_dir);
    let receipt = save_snapshot(&save_dir, &state.to_snapshot(), &state.rules, &lock).unwrap();
    write_logs(&save_dir, &events.to_jsonl(), &events.review_jsonl()).unwrap();
    assert_eq!(receipt.slot, "slot_A");
    let loaded = load_snapshot(&save_dir, &state.rules, &lock).unwrap();
    let restored = EngineState::from_snapshot(&loaded.snapshot, state.constants.clone(), state.rules.clone(), state.world.clone()).unwrap();
    assert_eq!(restored.growth.space_level, 2);
    assert_eq!(restored.counters.get("worlds_cleared").copied(), Some(2));
    assert_eq!(restored.memory_bodies.len(), 1);
    assert_eq!(restored.growth.unlocked_achievements, state.growth.unlocked_achievements);

    let carry = carry_progression(&restored);
    let mut next = fresh_state().0;
    restore_progression(&mut next, carry);
    assert_eq!(next.growth.space_level, 2);
    assert_eq!(next.memory_bodies.len(), 1);
    assert_eq!(next.counters.get("worlds_cleared").copied(), Some(2));
    let _ = fs::remove_dir_all(&save_dir);
}

#[derive(Default, Clone)]
struct QueuedProgression {
    queue: Arc<Mutex<VecDeque<ProgressionCommand>>>,
    outcomes: Arc<Mutex<Vec<ProgressionOutcome>>>,
}

impl ProgressionCommandSink for QueuedProgression {
    fn next_command(&self) -> Option<ProgressionCommand> {
        self.queue.lock().unwrap().pop_front()
    }
    fn report(&self, outcome: &ProgressionOutcome) {
        self.outcomes.lock().unwrap().push(outcome.clone());
    }
}

#[test]
fn p8_stage_boundary_sink_and_world_end_counter_not_duplicated_on_resume() {
    let dir = data_dir();
    let sink = QueuedProgression::default();
    sink.queue.lock().unwrap().push_back(ProgressionCommand::UpgradeSpaceLevel);
    sink.queue.lock().unwrap().push_back(ProgressionCommand::Recruit { tendency: "cautious".into() });
    let save_dir = std::env::temp_dir().join("mgs_p8_sink_run");
    let _ = fs::remove_dir_all(&save_dir);
    let request = RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_w01_script()),
        strict: false,
        clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
    };
    let report = run_world_with_options(request, RunOptions {
        save_dir: Some(save_dir.clone()),
        intervention: None,
        resume: false,
        player_intervention: None,
        player_commands: None,
        progression_commands: Some(Box::new(sink.clone())),

                initial_lineup: None,}).unwrap();
    let outcomes = sink.outcomes.lock().unwrap();
    assert_eq!(outcomes.len(), 2);
    assert!(!outcomes[0].accepted, "计数器未满足时升级应被裁定拒绝");
    assert!(!outcomes[1].accepted, "空间 1 级时招募应被裁定拒绝");
    assert_eq!(outcomes.len(), report.events.entries.iter()
        .filter(|e| e.event_type == "ProgressionCommandRejected").count());

    let counter_events = report.events.entries.iter()
        .filter(|e| e.event_type == "ProgressCounterUpdated"
            && e.payload.get("reason").and_then(|v| v.as_str()) == Some("world_end"))
        .count();
    assert_eq!(counter_events, 1);
    let saved_counters = report.final_state.counters.clone();

    let resume_request = RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_w01_script()),
        strict: false,
        clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
    };
    let resumed = run_world_with_options(resume_request, RunOptions {
        save_dir: Some(save_dir.clone()),
        intervention: None,
        resume: true,
        player_intervention: None,
        player_commands: None,
        progression_commands: None,

                initial_lineup: None,}).unwrap();
    assert_eq!(resumed.final_state.counters, saved_counters, "续跑不得重复累计计数器");
    let resume_counter_events = resumed.events.entries.iter()
        .filter(|e| e.event_type == "ProgressCounterUpdated"
            && e.payload.get("reason").and_then(|v| v.as_str()) == Some("world_end"))
        .count();
    assert_eq!(resume_counter_events, 1);
    let _ = fs::remove_dir_all(&save_dir);
}

#[test]
fn p8_progression_config_rejects_illegal_rules() {
    let dir = data_dir();
    let mut cfg = load_progression_config(&dir).unwrap();
    assert!(validate_progression_config(&cfg).is_empty());
    cfg.inheritance.copies_per_inheritance = 2;
    assert!(validate_progression_config(&cfg).iter().any(|e| e.contains("只复制 1 项")));
    cfg = load_progression_config(&dir).unwrap();
    cfg.recruitment.required_boundary_severity = "soft".into();
    assert!(validate_progression_config(&cfg).iter().any(|e| e.contains("absolute")));

    let tmp = std::env::temp_dir().join("mgs_p8_bad_config");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("schema")).unwrap();
    let mut bad: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join("progression.json")).unwrap()).unwrap();
    bad["inheritance"]["copies_per_inheritance"] = serde_json::json!(2);
    fs::write(tmp.join("progression.json"), serde_json::to_string(&bad).unwrap()).unwrap();
    fs::copy(dir.join("schema/progression.schema.json"), tmp.join("schema/progression.schema.json")).unwrap();
    assert!(load_progression_config(&tmp).is_err());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn p8_desktop_growth_projection_and_intercycle_command() {
    let dir = data_dir();
    let save_dir = std::env::temp_dir().join("mgs_p8_desktop_growth");
    let _ = fs::remove_dir_all(&save_dir);
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed: 5,
            data_dir: dir.clone(),
            source: Box::new(default_w01_script()),
            strict: false,
            clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save_dir.clone()),
            intervention: None,
            resume: false,
            player_intervention: None,
            player_commands: None,
            progression_commands: None,

                initial_lineup: None,},
    ).unwrap();
    let view = project_ui(&report.final_state, &report.events);
    assert_eq!(view.growth.space_level, 1);
    assert_eq!(view.growth.talent_slots, 0);
    assert!(view.growth.world_ended);
    assert!(view.growth.worlds.iter().any(|w| w.world_id == "W01" && w.unlocked));
    assert_eq!(view.growth.counters, report.final_state.counters);
    assert_eq!(view.growth.achievements.len(), 5);
    let upgrade = view.growth.upgrade.expect("1 级应有下一级升级投影");
    assert_eq!(upgrade.next_level, 2);
    assert_eq!(upgrade.cost, 600);
    // seed 5 通关后满足 2 级条件；ready 与 blockers 均由 Engine 判定给出，UI 不推断。
    assert!(upgrade.ready);
    assert!(upgrade.blockers.is_empty());

    let lock = data_version_lock(&dir, "W01").unwrap();
    let before = load_snapshot(&save_dir, &report.final_state.rules, &lock).unwrap().snapshot.save_seq;

    // 局间非法指令：由同一个 Engine 裁定函数拒绝、写事件、落盘，不改变状态。
    let rejected = apply_progression_command_to_save(
        &save_dir, &dir, "W01", &ProgressionCommand::Recruit { tendency: "cautious".into() },
    ).unwrap();
    assert!(!rejected.accepted);
    assert!(rejected.event_id.is_some());
    let after_reject = load_snapshot(&save_dir, &report.final_state.rules, &lock).unwrap().snapshot.save_seq;
    assert_eq!(after_reject, before + 1);

    // 局间合法指令：周目结束后的世界选择，写 CycleStarted 并随存档落盘。
    // 旧测试用 W01 连续两周目；按 D-032 一次性剧本规则先模拟“已重置的下一小队”。
    let mut replay = load_snapshot(&save_dir, &report.final_state.rules, &lock).unwrap().snapshot;
    replay.progress["scenarios_played"] = serde_json::json!([]);
    save_snapshot(&save_dir, &replay, &report.final_state.rules, &lock).unwrap();
    let accepted = apply_progression_command_to_save(
        &save_dir, &dir, "W01", &ProgressionCommand::SelectWorld { world_id: "W01".into(), participant_ids: None },
    ).unwrap();
    assert!(accepted.accepted);
    let after_accept = load_snapshot(&save_dir, &report.final_state.rules, &lock).unwrap().snapshot.save_seq;
    assert_eq!(after_accept, before + 2);
    let (logs, _, _) = load_logs_truncated(&save_dir, after_accept).unwrap();
    let events = EventBuilder::from_entries(logs);
    assert!(events.entries.iter().any(|e| e.event_type == "ProgressionCommandRejected"));
    assert!(events.entries.iter().any(|e| e.event_type == "CycleStarted"));
    let _ = fs::remove_dir_all(&save_dir);
}


/// D-015 结算收入：S/A/B/C 评级、全员存活与零死亡奖金、失败保底、中止不发与幂等。
#[test]
fn p8_settlement_grades_bonuses_and_idempotency_follow_program_facts() {
    let settle = |reason: &str, objectives: &[&str], dead: bool, deaths: u32| {
        let (mut state, mut events) = fresh_state();
        state.objectives_completed = objectives.iter().map(|s| s.to_string()).collect();
        if dead {
            state.characters[0].alive = false;
        }
        state.deaths_this_world = deaths;
        end_world(&mut state, &mut events, reason);
        (state, events)
    };
    let payload = |events: &EventBuilder| -> serde_json::Value {
        events.entries.iter()
            .find(|e| e.event_type == "ProgressCounterUpdated"
                && e.payload.get("reason").and_then(|v| v.as_str()) == Some("world_end"))
            .expect("世界结束应写 ProgressCounterUpdated")
            .payload["settlement"].clone()
    };

    // S：通关 + 全部目标 + 全员存活 + 零死亡 = 200 + 50 + 80 = 330。
    let (s, ev) = settle("world_cleared", &["O01", "O02"], false, 0);
    let p = payload(&ev);
    assert_eq!(p["grade"], "S");
    assert_eq!((p["base"].as_i64(), p["all_alive_bonus"].as_i64(), p["zero_death_bonus"].as_i64()), (Some(200), Some(50), Some(80)));
    assert_eq!(p["amount"], 330);
    assert_eq!(p["paid"], true);
    assert_eq!(s.treasury.vault_balance, 1330);
    assert_eq!(s.treasury.run_available, 1030);
    assert!(s.settlement_paid);

    // A：通关 + 全部目标 + 全员存活，但本局出现过死亡记录（已救回）= 150 + 50 = 200。
    let (a, ev) = settle("world_cleared", &["O01", "O02"], false, 1);
    let p = payload(&ev);
    assert_eq!(p["grade"], "A");
    assert_eq!(p["amount"], 200);
    assert_eq!(p["zero_death_bonus"], 0);
    assert_eq!(a.treasury.vault_balance, 1200);

    // B：通关 + 只完成主目标 + 全员存活 + 零死亡 = 100 + 50 + 80 = 230。
    let (b1, ev) = settle("world_cleared", &["O01"], false, 0);
    assert_eq!(payload(&ev)["grade"], "B");
    assert_eq!(b1.treasury.vault_balance, 1230);

    // B：通关 + 全部目标但有人死亡 = 100，无任何奖金。
    let (b2, ev) = settle("world_cleared", &["O01", "O02"], true, 1);
    assert_eq!(payload(&ev)["grade"], "B");
    assert_eq!(b2.treasury.vault_balance, 1100);

    // C：通关但只完成主目标且有人死亡 = 50。
    let (c, ev) = settle("world_cleared", &["O01"], true, 1);
    assert_eq!(payload(&ev)["grade"], "C");
    assert_eq!(c.treasury.vault_balance, 1050);

    // 未通关：即使全员存活且零死亡也只发保底 C（50），不发任何奖金。
    let (failed, ev) = settle("world_failed", &["O01", "O02"], false, 0);
    let p = payload(&ev);
    assert_eq!(p["grade"], "C");
    assert_eq!(p["amount"], 50);
    assert_eq!(p["all_alive"], true);
    assert_eq!(p["zero_death"], true);
    assert_eq!(p["all_alive_bonus"], 0);
    assert_eq!(p["zero_death_bonus"], 0);
    assert_eq!(failed.treasury.vault_balance, 1050);

    let (limit, ev) = settle("round_limit_reached", &["O01", "O02"], false, 0);
    assert_eq!(payload(&ev)["amount"], 50);
    assert_eq!(limit.treasury.vault_balance, 1050);

    // 中止世界：不结算任何神力收入，但仍标记 settlement_paid 防重复发放。
    let (aborted, ev) = settle("player_aborted", &["O01", "O02"], false, 0);
    let p = payload(&ev);
    assert_eq!(p["grade"], "none");
    assert_eq!(p["amount"], 0);
    assert_eq!(p["paid"], true);
    assert_eq!(aborted.treasury.vault_balance, 1000);
    assert_eq!(aborted.treasury.run_available, 700);
    assert!(aborted.settlement_paid);
    assert!(ev.entries.iter().any(|e| e.event_type == "ProgressCounterUpdated"
        && e.payload["summary"].as_str().is_some_and(|x| x.contains("中止"))));

    // 幂等：同一事件日志重复调用直接去重；换事件日志再调也只记事件、不再发钱。
    let (mut state, mut events) = settle("world_cleared", &["O01", "O02"], false, 0);
    apply_world_end_progression(&mut state, &mut events, "p8-settlement-again");
    assert_eq!(state.treasury.vault_balance, 1330);
    assert_eq!(state.treasury.run_available, 1030);
    let mut fresh_events = EventBuilder::default();
    apply_world_end_progression(&mut state, &mut fresh_events, "p8-settlement-again-2");
    assert_eq!(state.treasury.vault_balance, 1330, "settlement_paid 必须拦住重复发放");
    assert_eq!(state.treasury.run_available, 1030);
    let again = fresh_events.entries.iter()
        .find(|e| e.event_type == "ProgressCounterUpdated").unwrap();
    assert_eq!(again.payload["settlement"]["paid"], false);
}

/// D-015 端到端：默认 W01 seed 5 通关（全部目标、全员存活、零死亡）应按 S 级发放 330 神力。
#[test]
fn p8_settlement_pays_on_real_world_clear_end_to_end() {
    let report = maingodspace_engine::run_world(RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: data_dir(),
        source: Box::new(default_w01_script()),
        strict: false,
        clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
    }).unwrap();
    let st = &report.final_state;
    assert_eq!(st.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"));
    assert_eq!(st.objectives_completed, vec!["O01".to_string(), "O02".to_string()]);
    assert_eq!(st.deaths_this_world, 0);
    assert!(st.settlement_paid);
    let ev = report.events.entries.iter()
        .find(|e| e.event_type == "ProgressCounterUpdated"
            && e.payload.get("reason").and_then(|v| v.as_str()) == Some("world_end"))
        .expect("通关必须写 ProgressCounterUpdated");
    assert_eq!(ev.payload["settlement"]["grade"], "S");
    assert_eq!(ev.payload["settlement_income"], 330);
    assert_eq!(st.treasury.vault_balance, 1330);
    assert_eq!(st.treasury.run_available, 1030);
    // 结算事件只写一次且为公开事件，不含私聊正文。
    let end_events = report.events.entries.iter()
        .filter(|e| e.event_type == "ProgressCounterUpdated"
            && e.payload.get("reason").and_then(|v| v.as_str()) == Some("world_end"))
        .count();
    assert_eq!(end_events, 1);
}

/// 模拟游玩回归：升级后本局可用神力低于招募成本时，必须走正常拒绝裁定并写
/// ProgressionCommandRejected，而不是把 run_available 扣成负数导致存档校验失败（D-008）。
#[test]
fn p8_progression_never_writes_negative_treasury_on_insufficient_run_available() {
    let dir = data_dir();
    let save_dir = std::env::temp_dir().join("mgs_p8_negative_treasury");
    let _ = fs::remove_dir_all(&save_dir);

    // 内存路径：升级 / 招募 / 刷新 三条扣费分支均不得越过 run_available 下限。
    let (mut state, mut events) = fresh_state();
    state.counters.insert("worlds_cleared".into(), 1);
    state.treasury = maingodspace_core::model::Treasury {
        vault_balance: 700, run_available: 20, run_spent: 80,
    };
    let up = apply_progression_command(&mut state, &mut events,
        &ProgressionCommand::UpgradeSpaceLevel, "p8-no-neg-up");
    assert!(!up.accepted);
    assert!(up.message.contains("本局可用神力不足"));
    assert_eq!(state.treasury.run_available, 20);
    state.treasury.vault_balance = 320;
    state.growth.space_level = 2; // 升级被拒不会改变等级，直接置位以覆盖招募分支
    let recruit = apply_progression_command(&mut state, &mut events,
        &ProgressionCommand::Recruit { tendency: "cautious".into() }, "p8-no-neg-recruit");
    assert!(!recruit.accepted);
    assert!(recruit.message.contains("神力余额不足"));
    assert!(maingodspace_core::schema::validate_snapshot(&state.to_snapshot(), &state.rules).is_empty());
    assert_eq!(state.treasury.run_available, 20);
    assert_eq!(state.treasury.vault_balance, 320);

    // 局间落盘路径：复现模拟游玩中「升级 600 → 招募 100」的真实失败顺序。
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed: 5,
            data_dir: dir.clone(),
            source: Box::new(default_w01_script()),
            strict: false,
            clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save_dir.clone()),
            intervention: None,
            resume: false,
            player_intervention: None,
            player_commands: None,
            progression_commands: None,

                initial_lineup: None,},
    ).unwrap();
    let lock = data_version_lock(&dir, "W01").unwrap();
    let upgraded = apply_progression_command_to_save(
        &save_dir, &dir, "W01", &ProgressionCommand::UpgradeSpaceLevel,
    ).unwrap();
    assert!(upgraded.accepted);
    let mut snap = load_snapshot(&save_dir, &report.final_state.rules, &lock).unwrap().snapshot;
    snap.treasury = maingodspace_core::model::Treasury {
        vault_balance: 320, run_available: 20, run_spent: 80,
    };
    save_snapshot(&save_dir, &snap, &report.final_state.rules, &lock).unwrap();

    let rejected = apply_progression_command_to_save(
        &save_dir, &dir, "W01", &ProgressionCommand::Recruit { tendency: "cautious".into() },
    ).unwrap();
    assert!(!rejected.accepted);
    assert!(rejected.message.contains("神力余额不足"));
    assert!(rejected.event_id.is_some());
    let after = load_snapshot(&save_dir, &report.final_state.rules, &lock).unwrap().snapshot;
    assert!(maingodspace_core::schema::validate_snapshot(&after, &report.final_state.rules).is_empty());
    assert_eq!(after.treasury, snap.treasury);
    let (logs, _, _) = load_logs_truncated(&save_dir, after.save_seq).unwrap();
    let log_events = EventBuilder::from_entries(logs);
    assert!(log_events.entries.iter().any(|e| e.event_type == "ProgressionCommandRejected"));
    let _ = fs::remove_dir_all(&save_dir);
}

/// 模拟游玩回归（D-011）：SelectWorld 必须真正初始化新周目，
/// 刷新单局预算/干预额度/场景事实，同时携带永久成长与进度计数器，
/// 且后续 resume 必须进入新周目而非直接返回终局快照。
#[test]
fn p8_select_world_resets_run_state_and_carries_permanent_growth() {
    let dir = data_dir();
    let save_dir = std::env::temp_dir().join("mgs_p8_next_cycle");
    let _ = fs::remove_dir_all(&save_dir);
    let data = load_data_dir(&dir).unwrap();
    let lock = data_version_lock(&dir, "W01").unwrap();
    let request = RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_w01_script()),
        strict: false,
        clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
    };
    let report = run_world_with_options(request, RunOptions {
        save_dir: Some(save_dir.clone()),
        intervention: None,
        resume: false,
        player_intervention: None,
        player_commands: None,
        progression_commands: None,

                initial_lineup: None,}).unwrap();
    assert!(report.final_state.world_ended.is_some());
    assert!(apply_progression_command_to_save(
        &save_dir, &dir, "W01", &ProgressionCommand::UpgradeSpaceLevel,
    ).unwrap().accepted);
    assert!(apply_progression_command_to_save(
        &save_dir, &dir, "W01",
        &ProgressionCommand::ActivateTalent { talent_id: "T_CHECK_PLUS1".into(), character_id: "R01".into() },
    ).unwrap().accepted);
    // 在终局态制造干预与未决残留，验证新周目确实清零。
    let mut snap = load_snapshot(&save_dir, &data.rules, &lock).unwrap().snapshot;
    snap.interventions = serde_json::json!({"used": 2, "death_override_used": 1});
    // 该回归工具需要重开 W01；按 D-032 先模拟已全灭后重置的新小队。
    snap.progress["scenarios_played"] = serde_json::json!([]);
    save_snapshot(&save_dir, &snap, &data.rules, &lock).unwrap();

    let selected = apply_progression_command_to_save(
        &save_dir, &dir, "W01", &ProgressionCommand::SelectWorld { world_id: "W01".into(), participant_ids: None },
    ).unwrap();
    assert!(selected.accepted);
    let after = load_snapshot(&save_dir, &data.rules, &lock).unwrap().snapshot;
    assert!(maingodspace_core::schema::validate_snapshot(&after, &data.rules).is_empty());
    let state = EngineState::from_snapshot(
        &after, data.constants.clone(), data.rules.clone(), data.worlds[0].clone(),
    ).unwrap();
    assert_eq!(state.round, 1);
    assert_eq!(state.phase, maingodspace_core::model::Phase::Broadcast);
    assert!(state.world_ended.is_none());
    assert_eq!(state.interventions_used, 0);
    assert_eq!(state.death_override_used, 0);
    assert_eq!(state.treasury.run_spent, 0);
    let expected_budget = (f64::from(state.treasury.vault_balance) * data.constants.treasury.run_budget_ratio)
        .floor().max(0.0) as i32;
    assert_eq!(state.treasury.run_available, expected_budget);
    assert!(state.objectives_completed.is_empty());
    assert!(state.resolve_cursor.is_empty());
    assert!(state.pending_prompts.is_empty());
    assert!(state.handled_decision_ids.is_empty());
    assert!(state.scene_by_character.values().all(|s| s == &data.worlds[0].starting_scene_id));
    assert_eq!(state.characters[0].equipment, data.characters[0].equipment);
    // 永久携带：等级、天赋、计数器与成就均保留。
    assert_eq!(state.growth.space_level, 2);
    assert_eq!(state.growth.active_talents.get("T_CHECK_PLUS1").map(String::as_str), Some("R01"));
    assert_eq!(state.counters.get("worlds_cleared").copied(), Some(1));
    assert_eq!(state.counters.get("zero_death_times").copied(), Some(1));

    // 从新周目快照续跑：必须真正推进回合，而非直接返回终局快照。
    let request2 = RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_w01_script()),
        strict: false,
        clock: Arc::new(maingodspace_engine::schedule::VirtualClock::new()),
    };
    let report2 = run_world_with_options(request2, RunOptions {
        save_dir: Some(save_dir.clone()),
        intervention: None,
        resume: true,
        player_intervention: None,
        player_commands: None,
        progression_commands: None,

                initial_lineup: None,}).unwrap();
    assert!(report2.final_state.world_ended.is_some());
    assert_eq!(report2.final_state.counters.get("worlds_cleared").copied(), Some(2));
    let _ = fs::remove_dir_all(&save_dir);
}
