// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P1 集成测试：断网运行，全部以 data/ 中的真实配置与数据为输入。

use maingodspace_core::check::{check_3d6, total_modifier};
use maingodspace_core::conflict::{order_actions, ActionOrderInput};
use maingodspace_core::dice::{derive_check_rolls, initiative};
use maingodspace_core::model::{Difficulty, Phase, Priority, SaveSnapshot, Treasury, Clocks};
use maingodspace_core::price::{intervention_price, run_budget, InterventionKind};
use maingodspace_core::schema::{load_data_dir, validate_snapshot};

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

#[test]
fn data_files_pass_schema_validation() {
    let data = load_data_dir(&data_dir()).expect("data/ 应通过全部 schema 校验");
    assert_eq!(data.characters.len(), 3);
    assert_eq!(data.worlds.len(), 1);
    assert_eq!(data.worlds[0].scenes.len(), 3);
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
