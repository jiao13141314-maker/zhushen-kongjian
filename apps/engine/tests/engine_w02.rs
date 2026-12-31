// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! D-012：可玩世界剧本 W02「断线的诊疗舱」全链路验收与跨世界版本锁回归。

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::model::Phase;
use maingodspace_core::schema::{load_data_dir, validate_world};
use maingodspace_engine::command::{default_script_for_world, validate_boundary, BoundaryDecision};
use maingodspace_engine::persistence::{active_world_id, data_version_lock, load_snapshot};
use maingodspace_engine::progression::{apply_progression_command_to_save, ProgressionCommand};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{run_world, run_world_with_options, RunOptions, RunRequest};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn save_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mgs_w02_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn w02_schema_validation_and_deterministic_clear() {
    let dir = data_dir();
    let data = load_data_dir(&dir).unwrap();
    let w02 = data.worlds.iter().find(|w| w.world_id == "W02").unwrap();
    assert!(validate_world(w02, &data.rules).is_empty());
    assert_eq!(w02.scenes.len(), 3);
    assert_eq!(w02.starting_scene_id, "S11");
    assert_eq!(w02.objective_rules.len(), 2);

    let run = || run_world(RunRequest {
        world_id: "W02".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_script_for_world("W02")),
        strict: false,
        clock: Arc::new(VirtualClock::new()),
    }).unwrap();
    let a = run();
    let b = run();
    assert_eq!(a.events.hash(), b.events.hash(), "W02 同 seed 日志哈希必须一致");
    assert_eq!(a.final_state.world_ended.as_ref().unwrap().reason, "world_cleared");
    assert_eq!(a.final_state.round, 7);
    assert_eq!(a.rejected_actions, 0);
    assert!(a.final_state.objectives_completed.contains(&"O01".into()));
    assert!(a.final_state.objectives_completed.contains(&"O02".into()));
    assert!(a.final_state.inventory.values().any(|v| v.iter().any(|i| i == "I21")));
    assert!(a.final_state.clues.values().any(|v| v.iter().any(|c| c == "c22")));
}

#[test]
fn w02_absolute_boundary_blocks_r03_from_forbidden_area() {
    let dir = data_dir();
    let data = load_data_dir(&dir).unwrap();
    let w02 = data.worlds.iter().find(|w| w.world_id == "W02").unwrap().clone();
    let mut state = EngineState::new(data.constants, data.rules, w02.clone(), data.characters);
    state.scene_by_character.insert("R03".into(), "S12".into());
    let action = w02.scenes.iter().find(|s| s.scene_id == "S12").unwrap()
        .legal_actions.iter().find(|a| a.action_id == "enter_forbidden_area").unwrap().clone();
    assert!(matches!(
        validate_boundary(&state, "R03", &action),
        BoundaryDecision::Reject { boundary_id, .. } if boundary_id == "R03-B01"
    ));
    // R01 无该绝对底线，恢复供电后可进入。
    assert!(matches!(
        validate_boundary(&state, "R01", &action),
        BoundaryDecision::Allow
    ));
}

#[test]
fn w02_objective_rules_are_data_driven() {
    let dir = data_dir();
    let data = load_data_dir(&dir).unwrap();
    let mut w02 = data.worlds.iter().find(|w| w.world_id == "W02").unwrap().clone();
    let mut state = EngineState::new(data.constants, data.rules, w02.clone(), data.characters);
    state.refresh_objectives();
    assert!(state.objectives_completed.is_empty(), "开局不得完成任何目标");

    // 仅取得隐藏线索 c22 不足以完成 O02，还须机制事实置位。
    state.clues.insert("R02".into(), vec!["c22".into()]);
    state.refresh_objectives();
    assert!(!state.objectives_completed.contains(&"O02".into()));

    w02.objective_rules.insert("O02".into(), vec!["clue:c22".into()]);
    state.world = w02;
    state.refresh_objectives();
    assert!(state.objectives_completed.contains(&"O02".into()));
}

#[test]
fn w02_select_world_relocks_data_version_and_resumes_clear() {
    let dir = data_dir();
    let data = load_data_dir(&dir).unwrap();
    let save = save_dir("relock");
    let w01_lock = data_version_lock(&dir, "W01").unwrap();
    let w02_lock = data_version_lock(&dir, "W02").unwrap();
    assert_ne!(w01_lock, w02_lock, "W01 与 W02 的数据版本锁必须不同");

    let first = run_world_with_options(RunRequest {
        world_id: "W01".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_script_for_world("W01")),
        strict: false,
        clock: Arc::new(VirtualClock::new()),
    }, RunOptions {
        save_dir: Some(save.clone()),
        intervention: None,
        resume: false,
        player_intervention: None,
        player_commands: None,
        progression_commands: None,

                initial_lineup: None,}).unwrap();
    assert_eq!(first.final_state.world_ended.as_ref().unwrap().reason, "world_cleared");
    assert_eq!(active_world_id(&save).unwrap(), "W01");

    assert!(apply_progression_command_to_save(
        &save, &dir, "W01", &ProgressionCommand::UpgradeSpaceLevel,
    ).unwrap().accepted);
    let selected = apply_progression_command_to_save(
        &save, &dir, "W01", &ProgressionCommand::SelectWorld { world_id: "W02".into(), participant_ids: None },
    ).unwrap();
    assert!(selected.accepted);

    // 切换后 manifest 与快照的锁都应为 W02，不再被 W01 哈希拒绝。
    assert_eq!(active_world_id(&save).unwrap(), "W02");
    let loaded = load_snapshot(&save, &data.rules, &w02_lock).unwrap();
    assert_eq!(loaded.snapshot.world_id, "W02");
    assert_eq!(loaded.snapshot.phase, Phase::Broadcast);
    assert_eq!(loaded.snapshot.round, 1);
    let state = EngineState::from_snapshot(
        &loaded.snapshot, data.constants.clone(), data.rules.clone(),
        data.worlds.iter().find(|w| w.world_id == "W02").unwrap().clone(),
    ).unwrap();
    assert_eq!(state.growth.space_level, 2);
    assert_eq!(state.counters.get("worlds_cleared").copied(), Some(1));
    assert!(state.scene_by_character.values().all(|s| s == "S11"));

    // 从 W02 新周目快照恢复并真实通关，永久成长继续累计。
    let second = run_world_with_options(RunRequest {
        world_id: "W02".into(),
        seed: 5,
        data_dir: dir.clone(),
        source: Box::new(default_script_for_world("W02")),
        strict: false,
        clock: Arc::new(VirtualClock::new()),
    }, RunOptions {
        save_dir: Some(save.clone()),
        intervention: None,
        resume: true,
        player_intervention: None,
        player_commands: None,
        progression_commands: None,

                initial_lineup: None,}).unwrap();
    assert_eq!(second.final_state.world_ended.as_ref().unwrap().reason, "world_cleared");
    assert_eq!(second.final_state.world.world_id, "W02");
    assert_eq!(second.final_state.counters.get("worlds_cleared").copied(), Some(2));
    assert_eq!(second.final_state.growth.space_level, 2);
    let _ = fs::remove_dir_all(&save);
}

#[test]
fn w02_growth_projection_lists_world_names_for_non_active_worlds() {
    let data = load_data_dir(&data_dir()).unwrap();
    let w01 = data.worlds.iter().find(|w| w.world_id == "W01").unwrap().clone();
    let mut state = EngineState::new(
        data.constants.clone(), data.rules.clone(), w01, data.characters.clone(),
    );
    state.growth.space_level = 2; // 2 级解锁 W02
    let growth = maingodspace_engine::growth_view::project_growth(&state);
    assert_eq!(growth.worlds.len(), 2);
    assert_eq!(growth.worlds[0].world_id, "无光的灯塔");
    assert_eq!(growth.worlds[0].name, "无光的灯塔");
    assert_eq!(growth.worlds[1].world_id, "闹鬼屋");
    assert_eq!(growth.worlds[1].name, "闹鬼屋");
}
