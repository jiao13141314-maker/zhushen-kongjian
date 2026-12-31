// D-025：轮回者池 / 出战名单 / 个人点数 / 局间商店 的回归。

use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::progression::{
    apply_progression_command, apply_world_end_progression, load_progression_config, ProgressionCommand,
};
use maingodspace_engine::shop::load_shop_catalog;
use maingodspace_engine::state::{EngineState, WorldEndRecord};
use maingodspace_engine::command::default_script_for_world;
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};

/// D-027 后只有单人出战会一直留在关卡；测试自己按旧 12 回合窗口收束。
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

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn fresh_state() -> (EngineState, EventBuilder) {
    let dir = data_dir();
    let data = load_data_dir(&dir).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, data.worlds[0].clone(), data.characters);
    state.seed = 5;
    state.progression = load_progression_config(&dir).unwrap();
    state.shop_catalog = load_shop_catalog(&dir).unwrap();
    (state, EventBuilder::default())
}

fn end_cleared(state: &mut EngineState, events: &mut EventBuilder) {
    state.round = 4;
    state.phase = maingodspace_core::model::Phase::WorldEnd;
    state.objectives_completed = state.world.objectives.iter().map(|o| o.objective_id.clone()).collect();
    state.world_ended = Some(WorldEndRecord {
        reason: "world_cleared".into(),
        dropped_reasons: vec![],
        round: state.round,
    });
    apply_world_end_progression(state, events, "shop-test-end");
}

#[test]
fn lineup_limits_awards_and_all_dead_to_deployed_participants() {
    let (mut state, mut events) = fresh_state();
    assert_eq!(state.alive_character_ids().len(), 3, "旧存档/未选名单默认全员");
    state.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    assert_eq!(state.alive_character_ids(), vec!["R01".to_string(), "R02".to_string()]);
    assert!(state.set_lineup(vec!["NOBODY".into()]).is_err());
    assert!(state.set_lineup(vec![]).is_err());

    end_cleared(&mut state, &mut events);
    // S 级：每人 100 个人点数，只发出战的 R01/R02；R03 留在池里不拿钱。
    assert_eq!(state.character("R01").unwrap().personal_points, 100);
    assert_eq!(state.character("R02").unwrap().personal_points, 100);
    assert_eq!(state.character("R03").unwrap().personal_points, 0);
    assert!(events.entries.iter().any(|e| e.event_type == "PersonalPointsAwarded"));
    let first_total: i32 = state.characters.iter().map(|c| c.personal_points).sum();
    apply_world_end_progression(&mut state, &mut events, "shop-test-end");
    assert_eq!(state.characters.iter().map(|c| c.personal_points).sum::<i32>(), first_total);

    // 出战名单内 R01/R02 都倒下才算 all_dead；池中待命的 R03 不计入本局。
    for id in ["R01", "R02"] {
        let c = state.characters.iter_mut().find(|c| c.id == id).unwrap();
        c.alive = false;
        c.status.hp = 0;
    }
    assert_eq!(state.decide_world_end().map(|(r, _)| r).as_deref(), Some("all_dead"));
}

#[test]
fn auto_shop_uses_personal_points_and_applies_real_effects() {
    let (mut state, mut events) = fresh_state();
    state.set_lineup(vec!["R01".into()]).unwrap();
    end_cleared(&mut state, &mut events);
    let before_card = state.character("R01").unwrap().clone();
    let before = state.character("R01").unwrap().personal_points;
    let outcome = apply_progression_command(
        &mut state,
        &mut events,
        &ProgressionCommand::AutoShop { strategy: "profile".into(), budget_percent: 100 },
        "shop-test-auto",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    let after = state.character("R01").unwrap();
    assert!(after.personal_points < before, "自动消费必须扣个人点数");
    // 新的商店会买装备/血统/天赋/训练中的任意一种，但必须真实写进角色卡。
    assert!(
        after.equipment != before_card.equipment
            || after.personal_talents != before_card.personal_talents
            || after.bloodline != before_card.bloodline
            || after.attributes != before_card.attributes
            || after.status.max_hp != before_card.status.max_hp,
        "自动消费必须带来真实属性或持有物变化"
    );
    assert!(events.entries.iter().any(|e| e.event_type == "ShopPurchase"));
    assert!(events.entries.iter().any(|e| e.event_type == "AutoShopCompleted"));
    // 主神的神力账本不参与个人消费。
    assert!(state.treasury.vault_balance > 0);

    // 消费只允许在世界结束后；下一周目重置时保留个人成长与 SHOP_ 装备。
    let kept_equipment = after.equipment.clone();
    let kept_talents = after.personal_talents.clone();
    let kept_bloodline = after.bloodline.clone();
    state.reset_for_next_cycle(&[]);
    let reset_card = state.characters.iter().find(|c| c.id == "R01").unwrap();
    assert_eq!(reset_card.personal_talents, kept_talents);
    assert_eq!(reset_card.bloodline, kept_bloodline);
    assert_eq!(kept_equipment.iter().filter(|e| e.id.starts_with("SHOP_")).count(),
        reset_card.equipment.iter()
            .filter(|e| e.id.starts_with("SHOP_")).count());
}

#[test]
fn wildcard_equipment_modifier_actually_applies_to_checks() {
    let data = load_data_dir(&data_dir()).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, data.worlds[0].clone(), data.characters);
    let r01 = state.character_mut("R01").unwrap();
    r01.equipment.push(maingodspace_core::model::Equipment {
        id: "SHOP_SCOPE".into(),
        name: "勘测镜".into(),
        modifier: 1,
        applicable_actions: vec!["survey_room".into()],
        damage_bonus: 0,
        armor_bonus: 0,
    });
    let equipment = r01.equipment.clone();
    assert!(maingodspace_core::check::equipment_modifier(&equipment, "survey_room", 2) > 0);
}

#[test]
fn initial_lineup_option_filters_the_first_run() {
    let dir = data_dir();
    let request = RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: dir,
        source: Box::new(default_script_for_world("W01")),
        strict: false,
        clock: Arc::new(VirtualClock::new()),
    };
    let report = run_world_with_options(
        request,
        RunOptions {
            initial_lineup: Some(vec!["R01".into()]),
            player_commands: Some(Box::new(StopAfter12 { calls: 0 })),
            ..RunOptions::default()
        },
    ).unwrap();
    assert_eq!(report.final_state.lineup, vec!["R01".to_string()]);
}
