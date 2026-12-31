// D-026：血统 / 个人天赋 / 属性训练 / 确定性伤害。

use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::{
    default_w01_script, ActionIntent, CallType, ScriptPayload,
};
use maingodspace_engine::combat::{
    character_combat_stats, enemy_current_hp, load_combat_catalog,
};
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::progression::{
    apply_progression_command, load_progression_config, ProgressionCommand,
};
use maingodspace_engine::shop::load_shop_catalog;
use maingodspace_engine::state::{EngineState, WorldEndRecord};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};

/// 不再有 12 回合强制结算后，测试自己给未命中的 seed 发一次 abort，避免无限等待。
struct AbortAtRound { calls: u32, at: u32 }

impl PlayerCommandSink for AbortAtRound {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == self.at {
            Some(PlayerCommand::AbortWorld { reason: "test watchdog".into() })
        } else {
            None
        }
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
    state.combat_catalog = load_combat_catalog(&dir).unwrap();
    (state, EventBuilder::default())
}

#[test]
fn strike_damage_is_deterministic_and_retaliation_has_no_dice() {
    let (mut state, mut events) = fresh_state();
    let data = load_data_dir(&data_dir()).unwrap();
    state.world = data.worlds.iter().find(|w| w.world_id == "W02").unwrap().clone();
    state.scene_by_character.insert("R02".into(), "S12".into());
    let card = state.character("R02").unwrap();
    let stats = character_combat_stats(&state, card);
    // 2(基础) + 4(体魄) + 2(强袭) + 1(短棍) = 9；防御 1 + floor(4/2) = 3。
    assert_eq!(stats.attack, 9);
    assert_eq!(stats.defense, 3);
    assert_eq!(stats.initiative, 10);

    let errs = state.apply_effect("strike:ENF_W02_WARD", "R02", &mut events, "combat-1");
    assert!(errs.is_empty(), "{errs:?}");
    assert_eq!(enemy_current_hp(&state, "ENF_W02_WARD"), 5, "12 - (9 - 2) = 5");
    assert_eq!(state.character("R02").unwrap().status.hp, 11, "4 - 3 = 1 反击伤害");
    let damaged = events.entries.iter().rev().find(|e| e.event_type == "EnemyDamaged").unwrap();
    assert_eq!(damaged.payload["damage"], 7);
    assert_eq!(damaged.payload["rolls"].as_array().unwrap().len(), 0, "伤害不掷骰");
    let retal = events.entries.iter().rev().find(|e| e.event_type == "DamageApplied").unwrap();
    assert_eq!(retal.payload["damage"], 1);
    assert_eq!(retal.payload["source"], "enemy_retaliation");

    let errs = state.apply_effect("strike:ENF_W02_WARD", "R02", &mut events, "combat-2");
    assert!(errs.is_empty(), "{errs:?}");
    assert_eq!(enemy_current_hp(&state, "ENF_W02_WARD"), 0);
    assert_eq!(state.character("R02").unwrap().status.hp, 11, "击杀当次没有反击");
    assert!(events.entries.iter().any(|e| e.event_type == "EnemyDefeated"));
    let errs = state.apply_effect("strike:ENF_W02_WARD", "R02", &mut events, "combat-3");
    assert!(errs.iter().any(|e| e.contains("已被击败")));
}

#[test]
fn bloodline_personal_talent_training_and_armor_apply_to_stats() {
    let (mut state, mut events) = fresh_state();
    state.world_ended = Some(WorldEndRecord {
        reason: "world_cleared".into(), dropped_reasons: vec![], round: 2,
    });
    state.character_mut("R01").unwrap().personal_points = 2000;
    let base = character_combat_stats(&state, state.character("R01").unwrap());
    assert_eq!((base.attack, base.defense), (4, 2));
    let base_max_hp = state.character("R01").unwrap().status.max_hp;

    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "BL_DRAGON".into() },
        "growth-1",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    let after_bloodline = state.character("R01").unwrap();
    assert_eq!(after_bloodline.bloodline.as_deref(), Some("BL_DRAGON"));
    assert_eq!(after_bloodline.status.max_hp, base_max_hp + 3);
    let after_bloodline_stats = character_combat_stats(&state, after_bloodline);
    assert_eq!((after_bloodline_stats.attack, after_bloodline_stats.defense), (6, 3));

    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "PT_RAGE".into() },
        "growth-2",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    assert_eq!(state.character("R01").unwrap().personal_talents, vec!["PT_RAGE".to_string()]);
    assert_eq!(character_combat_stats(&state, state.character("R01").unwrap()).attack, 8);

    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "TRAIN_OBSERVATION".into() },
        "growth-3",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    assert_eq!(state.character("R01").unwrap().attributes.observation, 5);
    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "TRAIN_OBSERVATION".into() },
        "growth-4",
    );
    assert!(!outcome.accepted, "属性到 5 必须封顶");

    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "SHOP_VEST".into() },
        "growth-5",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    assert_eq!(character_combat_stats(&state, state.character("R01").unwrap()).defense, 5);
    assert!(state.character("R01").unwrap().equipment.iter().any(|e| e.id == "SHOP_VEST"));
    let shop_events = events.entries.iter().filter(|e| e.event_type == "ShopPurchase").count();
    assert_eq!(shop_events, 4, "失败的训练不写购物事件");
    assert!(state.character("R01").unwrap().personal_points < 2000);
}

#[test]
fn trait_check_bonus_is_included_in_combat_stats() {
    let (mut state, mut events) = fresh_state();
    state.world_ended = Some(WorldEndRecord {
        reason: "world_cleared".into(), dropped_reasons: vec![], round: 2,
    });
    state.character_mut("R01").unwrap().personal_points = 1000;
    let outcome = apply_progression_command(
        &mut state, &mut events,
        &ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "PT_QUICK_HANDS".into() },
        "growth-check",
    );
    assert!(outcome.accepted, "{}", outcome.message);
    let stats = character_combat_stats(&state, state.character("R01").unwrap());
    assert_eq!(stats.check_bonus, 1);
    assert_eq!(stats.armor_bonus, 1);
}

#[test]
fn strike_is_reachable_through_normal_turn_check_and_winner_flow() {
    let data = data_dir();
    let mut hit_seed = None;
    for seed in 1..=30 {
        let mut script = default_w01_script();
        // 默认 W01 fixture 第 4 回合 R02 是 wait；改成真正的 strike 动作。
        script.insert(4, "R02", CallType::Action, 0, ScriptPayload::Action(ActionIntent {
            character_id: "R02".into(),
            action_id: "strike".into(),
            target: None,
            intent_text: "我抡起短棍砸向巡检机".into(),
        }));
        let report = run_world_with_options(
            RunRequest {
                world_id: "W01".into(),
                seed,
                data_dir: data.clone(),
                source: Box::new(script),
                strict: false,
                clock: Arc::new(VirtualClock::new()),
            },
            RunOptions {
                player_commands: Some(Box::new(AbortAtRound { calls: 0, at: 13 })),
                ..RunOptions::default()
            },
        ).unwrap();
        if let Some(damaged) = report.events.entries.iter().find(|e| e.event_type == "EnemyDamaged") {
            assert_eq!(damaged.payload["attack"], 9);
            assert_eq!(damaged.payload["defense"], 1);
            assert_eq!(damaged.payload["damage"], 8);
            assert!(report.events.entries.iter().any(|e| e.event_type == "DamageApplied"
                && e.payload["source"] == "enemy_retaliation" && e.payload["damage"] == 1));
            assert_eq!(report.final_state.world_ended.as_ref().unwrap().reason, "world_cleared");
            assert_eq!(report.final_state.character("R02").unwrap().status.hp, 11);
            hit_seed = Some(seed);
            break;
        }
    }
    assert!(hit_seed.is_some(), "strike 应能通过正常 3D6 检定并命中敌人");
}
