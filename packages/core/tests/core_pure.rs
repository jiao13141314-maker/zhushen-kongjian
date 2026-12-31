// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P1 / P2 集成测试：断网运行，全部以 data/ 中的真实配置与数据为输入。

use maingodspace_core::check::{check_3d6, total_modifier};
use maingodspace_core::conflict::{order_actions, ActionOrderInput};
use maingodspace_core::dice::{derive_check_rolls, initiative};
use maingodspace_core::model::{Difficulty, Phase, Priority, SaveSnapshot, Treasury, Clocks};
use maingodspace_core::price::{intervention_price, run_budget, InterventionKind};
use maingodspace_core::schema::{load_data_dir, validate_snapshot};

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

#[test]
fn data_files_pass_schema_validation() {
    let data = load_data_dir(&data_dir()).expect("data/ 应通过全部 schema 校验");
    assert_eq!(data.characters.len(), 3);
    assert_eq!(data.worlds.len(), 2);
    assert_eq!(data.worlds[0].world_id, "W01");
    assert_eq!(data.worlds[0].scenes.len(), 3);
    assert_eq!(data.worlds[1].world_id, "W02");
    assert_eq!(data.worlds[1].scenes.len(), 3);
    assert_eq!(data.constants.constants_version, "1.4.0");
    assert_eq!(data.rules.phase_enum.len(), 8);
}

#[test]
fn attr_modifier_table_and_check_3d6() {
    let data = load_data_dir(&data_dir()).unwrap();
    let c = &data.constants.checks;
    for (attr, expected) in [(1, -1), (2, 0), (3, 1), (4, 2), (5, 3)] {
        assert_eq!(maingodspace_core::check::attr_modifier(attr, c.attr_modifier_base), expected);
    }
    // R03 阿岚：观察 3 (+1)、急救 2 (+2)、随身药包对 treat_injury +1 => +4
    let r03 = data.characters.iter().find(|c| c.id == "R03").unwrap();
    let mod_ = total_modifier(
        r03.attributes.get(maingodspace_core::model::CheckAttr::Observation),
        *r03.skills.get("急救").unwrap(),
        &r03.equipment,
        "treat_injury",
        &[],
        c,
    );
    assert_eq!(mod_, 4);
    assert_eq!(maingodspace_core::check::difficulty_target(Difficulty::Normal, c), 14);
    assert!(check_3d6(&[4, 5, 6], mod_, 14).success);
}

#[test]
fn conflict_order_is_deterministic_100_repeats() {
    let inputs = vec![
        ActionOrderInput { action_id: "observe".into(), character_id: "R01".into(), priority: Priority::Recon, initiative: 8 },
        ActionOrderInput { action_id: "force_door".into(), character_id: "R03".into(), priority: Priority::Acquire, initiative: 9 },
        ActionOrderInput { action_id: "strike".into(), character_id: "R02".into(), priority: Priority::Lethal, initiative: 10 },
        ActionOrderInput { action_id: "force_door".into(), character_id: "R01".into(), priority: Priority::Acquire, initiative: 8 },
    ];
    let expected = order_actions(&inputs);
    assert_eq!(expected[0].character_id, "R02");
    assert_eq!(expected[1].character_id, "R03");
    assert_eq!(expected[2].character_id, "R01");
    for _ in 0..100 {
        assert_eq!(order_actions(&inputs), expected);
    }
}

#[test]
fn dice_derivation_is_independent_of_arrival_order() {
    let data = load_data_dir(&data_dir()).unwrap();
    let rules = &data.constants.checks;
    let ordered = order_actions(&[
        ActionOrderInput { action_id: "strike".into(), character_id: "R02".into(), priority: Priority::Lethal, initiative: initiative(4, 2) },
        ActionOrderInput { action_id: "observe".into(), character_id: "R01".into(), priority: Priority::Recon, initiative: initiative(2, 4) },
    ]);
    let first_rolls: Vec<Vec<u8>> = ordered
        .iter()
        .map(|o| derive_check_rolls(42, 1, o.action_order, &o.character_id, "strike-1", 0, rules))
        .collect();
    for _ in 0..100 {
        let again: Vec<Vec<u8>> = ordered
            .iter()
            .map(|o| derive_check_rolls(42, 1, o.action_order, &o.character_id, "strike-1", 0, rules))
            .collect();
        assert_eq!(again, first_rolls);
    }
    assert_eq!(first_rolls.len(), 2);
    assert!(first_rolls.iter().all(|r| r.len() == 3 && r.iter().all(|&d| (1..=6).contains(&d))));
}

#[test]
fn prices_are_driven_by_external_constants_json() {
    let mut data = load_data_dir(&data_dir()).unwrap();
    assert_eq!(intervention_price(&data.constants.interventions, InterventionKind::DeathOverride), 100);
    assert_eq!(run_budget(1000, &data.constants.treasury), 700);
    data.constants.interventions.death_override = 123;
    assert_eq!(intervention_price(&data.constants.interventions, InterventionKind::DeathOverride), 123);
}

#[test]
fn v1_4_snapshot_fields_are_validated() {
    let data = load_data_dir(&data_dir()).unwrap();
    let snapshot = SaveSnapshot {
        schema_version: 1,
        save_seq: 7,
        phase: Phase::AwaitingIntervention,
        round: 3,
        world_id: "W01".into(),
        seed: Some(42),
        resolve_cursor: vec!["strike".into()],
        pending_prompts: vec!["R02".into(), "R03".into()],
        handled_decision_ids: vec!["dec-1".into()],
        characters: data.characters.clone(),
        treasury: Treasury { vault_balance: 1100, run_available: 800, run_spent: 100 },
        interventions: serde_json::json!({}),
        permanent_growth: serde_json::json!({}),
        memory_bodies: vec![],
        inheritance_records: vec![],
        progress: serde_json::json!({}),
        data_version_lock: serde_json::json!({}),
        clocks: Clocks {
            intervention_clock_remaining: Some(45.0),
            ai_clock_remaining: Some(19.0),
        },
    };
    assert!(validate_snapshot(&snapshot, &data.rules).is_empty());
    let mut bad = snapshot.clone();
    bad.save_seq = 0;
    bad.phase = Phase::WorldEnd;
    bad.clocks.intervention_clock_remaining = None;
    bad.clocks.ai_clock_remaining = None;
    let errs = validate_snapshot(&bad, &data.rules);
    assert!(errs.iter().any(|e| e.contains("save_seq")));
    assert!(errs.iter().any(|e| e.contains("两个时钟")));
}

// ---------------- P2 验收专项（14.1.1：3 / 20 / 21 / 22 / 42 / 43 / 44） ----------------

#[test]
fn p2_acceptance_21_attr_skill_equipment_bounds_and_caps() {
    use maingodspace_core::check::{attr_modifier, clamp_total_modifier, equipment_modifier, skill_modifier};
    use maingodspace_core::model::CheckAttr;

    let data = load_data_dir(&data_dir()).unwrap();
    let r = &data.constants.checks;
    for (attr, expected) in [(1, -1), (2, 0), (3, 1), (4, 2), (5, 3)] {
        assert_eq!(attr_modifier(attr, r.attr_modifier_base), expected);
    }
    for (level, expected) in [(0, 0), (1, 1), (2, 2), (3, 3)] {
        assert_eq!(skill_modifier(level, r.skill_modifier_per_level), expected);
    }
    for c in &data.characters {
        assert!(c.attributes.get(CheckAttr::Body) >= r.attr_min && c.attributes.get(CheckAttr::Body) <= r.attr_max);
        for eq in &c.equipment {
            assert!((0..=2).contains(&eq.modifier));
        }
    }
    let equip = &data.characters.iter().find(|c| c.id == "R03").unwrap().equipment;
    assert_eq!(equipment_modifier(equip, "treat_injury", r.equipment_modifier_cap), 1);
    assert_eq!(equipment_modifier(equip, "force_door", r.equipment_modifier_cap), 0);
    assert_eq!(clamp_total_modifier(10, r), 6);
    assert_eq!(clamp_total_modifier(-10, r), -3);
    // 真实角色卡叠加：属性 3(+1) + 技能 3(+3) + 装备 +2 + 其他 +2 => +6 封顶
    assert_eq!(total_modifier(3, 3, equip, "treat_injury", &[1, 1], r), 6);
    // 属性 1(-1) + 技能 0 + 无装备 + 无其他 => -1；下限 -3 由封顶函数保证
    assert_eq!(total_modifier(1, 0, &[], "wait", &[], r), -1);
}

#[test]
fn p2_acceptance_22_conflict_order_same_door_100_repeats() {
    use maingodspace_core::conflict::OrderBasis;

    let data = load_data_dir(&data_dir()).unwrap();
    let scene = data.worlds[0].scenes.iter().find(|s| s.scene_id == "S02").unwrap();
    let door = scene.legal_actions.iter().find(|a| a.action_id == "force_door").unwrap();
    let r02 = data.characters.iter().find(|c| c.id == "R02").unwrap();
    let r03 = data.characters.iter().find(|c| c.id == "R03").unwrap();
    let inputs = vec![
        ActionOrderInput {
            action_id: door.action_id.clone(),
            character_id: r03.id.clone(),
            priority: door.priority,
            initiative: initiative(r03.attributes.body, r03.attributes.observation),
        },
        ActionOrderInput {
            action_id: door.action_id.clone(),
            character_id: r02.id.clone(),
            priority: door.priority,
            initiative: initiative(r02.attributes.body, r02.attributes.observation),
        },
    ];
    let expected = order_actions(&inputs);
    assert_eq!(expected[0].character_id, "R02"); // 同 acquire，initiative 10 > 9
    assert_eq!(expected[1].character_id, "R03");
    assert_eq!(expected[0].basis, OrderBasis::Priority);
    assert_eq!(expected[1].basis, OrderBasis::Initiative);
    for _ in 0..100 {
        assert_eq!(order_actions(&inputs), expected);
    }
}

#[test]
fn p2_acceptance_43_dice_derivation_100_repeats_and_check_id_separation() {
    use maingodspace_core::check::resolve_check;
    use maingodspace_core::check::CheckContext;

    let data = load_data_dir(&data_dir()).unwrap();
    let r = &data.constants.checks;
    let ordered = order_actions(&[
        ActionOrderInput { action_id: "force_door".into(), character_id: "R03".into(), priority: Priority::Acquire, initiative: initiative(3, 3) },
        ActionOrderInput { action_id: "force_door".into(), character_id: "R02".into(), priority: Priority::Acquire, initiative: initiative(4, 2) },
    ]);
    let snapshot: Vec<(u32, String, Vec<u8>)> = ordered
        .iter()
        .map(|o| (o.action_order, o.character_id.clone(), derive_check_rolls(42, 3, o.action_order, &o.character_id, "force_door-1", 0, r)))
        .collect();
    for _ in 0..100 {
        let again: Vec<(u32, String, Vec<u8>)> = ordered
            .iter()
            .map(|o| (o.action_order, o.character_id.clone(), derive_check_rolls(42, 3, o.action_order, &o.character_id, "force_door-1", 0, r)))
            .collect();
        assert_eq!(again, snapshot);
    }
    assert!(snapshot.iter().all(|(_, _, rolls)| rolls.len() == 3 && rolls.iter().all(|&d| (1..=6).contains(&d))));
    let first = &snapshot[0];
    let other_check = derive_check_rolls(42, 3, first.0, &first.1, "force_door-2", 0, r);
    assert_ne!(first.2, other_check); // 同一次行动多次检定不得复用骰值

    let r02 = data.characters.iter().find(|c| c.id == "R02").unwrap();
    let resolved = resolve_check(
        &CheckContext {
            seed: 42,
            round: 3,
            action_order: 0,
            character_id: "R02",
            check_id: "force_door-1",
            attr_value: r02.attributes.body,
            skill_level: 0,
            equipment: &r02.equipment,
            action_id: "force_door",
            other_modifiers: &[],
            difficulty: Difficulty::Hard,
            re_roll_index: 0,
        },
        r,
    );
    assert_eq!(resolved.rolls, snapshot[0].2);
    assert_eq!(resolved.outcome.target, 17);
}

#[test]
fn p2_acceptance_44_budget_logical_vs_request_attempts() {
    use maingodspace_core::budget::{
        reserve_attempt, retry_allowance_per_role_per_round, run_logical_call_limit,
        run_request_attempt_limit, warning_reached,
    };

    let data = load_data_dir(&data_dir()).unwrap();
    let b = &data.constants.ai_budget;
    let roles = data.characters.len() as u32;
    let max_rounds = data.worlds[0].max_rounds;
    assert_eq!(b.calls_per_role_per_round, 5);
    assert_eq!(roles, 3);
    assert_eq!(max_rounds, 12);
    let attempt_limit = run_request_attempt_limit(roles, max_rounds, b);
    let logical_limit = run_logical_call_limit(roles, max_rounds, b);
    assert_eq!(attempt_limit, 180);
    assert_eq!(logical_limit, 108);
    assert_eq!(retry_allowance_per_role_per_round(b), 2);

    // 单角色单回合：3 次合法调用 + 2 次纠错 = 5 次请求，logical_calls 保持 3。
    let mut reserved = 0u32;
    let mut logical_calls = 0u32;
    for _ in 0..b.logical_calls_per_role_per_round {
        reserved = reserve_attempt(reserved, attempt_limit).unwrap();
        logical_calls += 1;
    }
    for _ in 0..retry_allowance_per_role_per_round(b) {
        reserved = reserve_attempt(reserved, attempt_limit).unwrap();
    }
    assert_eq!((reserved, logical_calls), (5, 3));
    assert!(warning_reached(reserved, 5, b));
    assert_eq!(reserve_attempt(reserved, 5), None);
    let mut full = 0;
    while let Some(n) = reserve_attempt(full, attempt_limit) {
        full = n;
    }
    assert_eq!(full, 180);
    assert_eq!(reserve_attempt(full, attempt_limit), None);
}

#[test]
fn p2_acceptance_42_stage_deadlines_and_timeout_truncation() {
    use maingodspace_core::budget::{
        effective_request_timeout, is_response_late, stage_limit, validate_budget, CallStage,
    };

    let data = load_data_dir(&data_dir()).unwrap();
    let b = &data.constants.ai_budget;
    assert!(validate_budget(b, &data.constants.context).is_empty());
    assert_eq!(stage_limit(CallStage::Communication, b), 25);
    assert_eq!(stage_limit(CallStage::PrivateReply, b), 25);
    assert_eq!(stage_limit(CallStage::Action, b), 35);
    assert_eq!(effective_request_timeout(CallStage::Action, 20, b), 20);
    assert_eq!(effective_request_timeout(CallStage::Action, 6, b), 6);
    assert!(!is_response_late(25, CallStage::Communication, 25, b));
    assert!(is_response_late(26, CallStage::Communication, 26, b));
    let mut bad = b.clone();
    bad.stage_limits_seconds.action = 80; // 三阶段和 130 > 90，应拒绝加载
    assert!(!validate_budget(&bad, &data.constants.context).is_empty());
}

#[test]
fn p2_acceptance_20_event_chain_is_replayable() {
    use maingodspace_core::check::{resolve_check, CheckContext};
    use maingodspace_core::event::audit_action_chain;
    use maingodspace_core::model::EventEntry;

    let data = load_data_dir(&data_dir()).unwrap();
    let r = &data.constants.checks;
    let resolved = resolve_check(
        &CheckContext {
            seed: 42, round: 1, action_order: 0, character_id: "R02",
            check_id: "force_door-1", attr_value: 4, skill_level: 0,
            equipment: &[], action_id: "force_door", other_modifiers: &[],
            difficulty: Difficulty::Hard, re_roll_index: 0,
        },
        r,
    );
    let event = |event_type: &str, save_seq: u64, payload: serde_json::Value| EventEntry {
        event_id: format!("evt-{}", event_type),
        timestamp: "2026-12-26T00:00:00Z".into(),
        event_type: event_type.into(),
        actor_id: Some("R02".into()),
        target_id: None,
        payload,
        visibility: "public".into(),
        source: "program".into(),
        round_id: 1,
        correlation_id: "corr-force-door".into(),
        parent_event_id: None,
        save_seq,
    };
    let chain = [
        event("ActionSubmitted", 1, serde_json::json!({"action_id": "force_door", "intent": "强行推开禁区门"})),
        event("ActionOrdered", 2, serde_json::json!({"action_order": 0, "basis": "initiative"})),
        event("CheckResolved", 3, serde_json::json!({
            "rolls": resolved.rolls, "modifier": resolved.modifier,
            "total": resolved.outcome.total, "target": resolved.outcome.target,
            "success": resolved.outcome.success
        })),
        event("WorldFactChanged", 4, serde_json::json!({"fact_id": "door_locked", "old": true, "new": !resolved.outcome.success})),
    ];
    let refs: Vec<&EventEntry> = chain.iter().collect();
    assert!(audit_action_chain(&refs, "corr-force-door").is_empty());
    let missing_rolls = vec![refs[0], refs[1], refs[3]];
    assert!(audit_action_chain(&missing_rolls, "corr-force-door").iter().any(|e| e.contains("骰点")));
}

#[test]
fn p2_acceptance_3_price_table_and_check_chain_deterministic() {
    use maingodspace_core::check::{resolve_check, CheckContext};
    use maingodspace_core::price::RewardKind;

    let mut data = load_data_dir(&data_dir()).unwrap();
    let table = &data.constants.interventions;
    assert_eq!(intervention_price(table, InterventionKind::AirDrop), 30);
    assert_eq!(intervention_price(table, InterventionKind::RewriteFact), 50);
    assert_eq!(intervention_price(table, InterventionKind::Reroll), 40);
    assert_eq!(intervention_price(table, InterventionKind::DeathOverride), 100);
    assert_eq!(maingodspace_core::price::reward_price(table, RewardKind::AttributePlus1), 120);
    assert_eq!(maingodspace_core::price::reward_price(table, RewardKind::SkillPlus1), 80);
    assert_eq!(maingodspace_core::price::reward_price(table, RewardKind::Bloodline), 300);
    data.constants.interventions.air_drop = 31;
    assert_eq!(intervention_price(&data.constants.interventions, InterventionKind::AirDrop), 31);

    let ctx = CheckContext {
        seed: 42, round: 1, action_order: 0, character_id: "R01",
        check_id: "survey_room-1", attr_value: 4, skill_level: 1,
        equipment: &[], action_id: "survey_room", other_modifiers: &[],
        difficulty: Difficulty::Simple, re_roll_index: 0,
    };
    let first = resolve_check(&ctx, &data.constants.checks);
    for _ in 0..100 {
        assert_eq!(resolve_check(&ctx, &data.constants.checks), first);
    }
}

#[test]
fn p8_core_recruitment_and_inheritance_are_pure_and_deterministic() {
    use maingodspace_core::progression::{
        apply_inheritance_to_card, evaluate_achievements, generate_recruit_candidates,
        inheritance_plan, validate_character_behavioral, validate_progression_config,
        InheritanceRecord, ProgressionConfig,
    };
    use std::collections::{BTreeMap, BTreeSet};

    let cfg: ProgressionConfig = serde_json::from_str(
        &std::fs::read_to_string(data_dir().join("progression.json")).unwrap()
    ).unwrap();
    assert!(validate_progression_config(&cfg).is_empty());

    let existing: BTreeSet<String> = load_data_dir(&data_dir()).unwrap().characters
        .iter().map(|c| c.id.clone()).collect();
    let a = generate_recruit_candidates(&cfg, "empathetic", 5, 1, 1, &existing).unwrap();
    let b = generate_recruit_candidates(&cfg, "empathetic", 5, 1, 1, &existing).unwrap();
    assert_eq!(a, b, "招募必须由确定性种子生成，不得消费系统随机源");
    assert_eq!(a.len(), 3);
    for card in &a {
        assert!(validate_character_behavioral(card).is_empty());
    }
    let mut bad = a[0].clone();
    bad.personality = "性格开朗，乐于助人，重视伙伴。".into();
    assert!(!validate_character_behavioral(&bad).is_empty(), "4.1.1 反例必须被拒绝");
    bad = a[0].clone();
    bad.boundaries.clear();
    assert!(!validate_character_behavioral(&bad).is_empty());

    let mut target = load_data_dir(&data_dir()).unwrap().characters[2].clone();
    let memory = maingodspace_core::progression::freeze_memory(
        &a[0], "W01", 1, "MEM-TEST-1".into(), vec![], vec!["生前经历".into()],
    );
    let plan = inheritance_plan(&memory, &target, "attribute", "观察", &cfg, &[]).unwrap();
    assert_eq!(plan.before_value, 3);
    assert_eq!(plan.after_value, 4);
    apply_inheritance_to_card(&mut target, &plan).unwrap();
    assert_eq!(target.attributes.observation, 4);

    let records = vec![InheritanceRecord {
        record_id: "INH-0001".into(),
        source_memory_id: "MEM-TEST-1".into(),
        target_character_id: target.id.clone(),
        copied_kind: "attribute".into(),
        copied_name: "观察".into(),
        before_value: 3,
        after_value: 4,
        cost: 100,
        round: 1,
    }];
    assert!(inheritance_plan(&memory, &target, "attribute", "观察", &cfg, &records).is_err());
    target.attributes.body = 5;
    assert!(inheritance_plan(&memory, &target, "attribute", "体魄", &cfg, &[]).is_err());

    let mut counters = BTreeMap::new();
    counters.insert("worlds_cleared".into(), 1);
    assert_eq!(evaluate_achievements(&counters, &cfg), vec!["worlds_cleared"]);
}
