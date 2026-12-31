//! D-032：正式剧本按标题命名，W01/W02 不再出现在生产 data 中。

use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_engine::command::default_script_for_world;
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::progression::ProgressionCommand;
use maingodspace_engine::progression::apply_progression_command_to_save;
use maingodspace_engine::persistence::{data_version_lock, load_snapshot, save_snapshot};
use maingodspace_engine::{run_world, run_world_with_options, RunOptions, RunRequest};
use maingodspace_core::schema::{load_data_dir, world_files};

fn production_data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

#[test]
fn both_named_scenarios_clear_with_their_fixture_scripts() {
    for world_id in ["无光的灯塔", "闹鬼屋"] {
        let report = run_world(RunRequest {
            world_id: world_id.into(),
            seed: 5,
            data_dir: production_data(),
            source: Box::new(default_script_for_world(world_id)),
            strict: false,
            clock: Arc::new(VirtualClock::new()),
        }).unwrap_or_else(|e| panic!("{world_id} 运行失败：{}", e.join("；")));
        let state = &report.final_state;
        let view = maingodspace_engine::project_ui(state, &report.events);
        let expected: Vec<_> = state.world.objectives.iter()
            .filter(|goal| !goal.hidden)
            .map(|goal| goal.description.as_str())
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(view.public_objectives.iter()
            .map(|goal| goal["description"].as_str().unwrap()).collect::<Vec<_>>(), expected);
        for (projected, goal) in view.public_objectives.iter()
            .zip(state.world.objectives.iter().filter(|goal| !goal.hidden))
        {
            assert_eq!(projected["completed"].as_bool(),
                Some(state.objectives_completed.contains(&goal.objective_id)));
        }
        assert_eq!(view.scenarios_played, state.scenarios_played);
        assert_eq!(view.team_wipe_pending, state.team_wipe_pending);
        assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"),
            "{world_id} default fixture should clear, round={} events={:?}", report.final_state.round,
            report.final_state.objectives_completed);
    }
}

#[test]
fn scenario_is_once_per_team_and_wipe_reset_happens_on_next_selection() {
    let data_dir = production_data();
    let root = std::env::temp_dir().join(format!("mgs_named_once_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let save_dir = root.join("save");
    let run = |world: &str, resume: bool| {
        run_world_with_options(RunRequest {
            world_id: world.into(), seed: 5, data_dir: data_dir.clone(),
            source: Box::new(default_script_for_world(world)), strict: false,
            clock: Arc::new(VirtualClock::new()),
        }, RunOptions { save_dir: Some(save_dir.clone()), resume, ..RunOptions::default() }).unwrap()
    };
    assert_eq!(run("无光的灯塔", false).final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"));
    assert!(apply_progression_command_to_save(&save_dir, &data_dir, "无光的灯塔", &ProgressionCommand::SelectWorld {
        world_id: "闹鬼屋".into(), participant_ids: None,
    }).unwrap().accepted);
    assert_eq!(run("闹鬼屋", true).final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"));
    let rejected = apply_progression_command_to_save(&save_dir, &data_dir, "闹鬼屋", &ProgressionCommand::SelectWorld {
        world_id: "无光的灯塔".into(), participant_ids: None,
    }).unwrap();
    assert!(!rejected.accepted);
    assert!(rejected.message.contains("已经跑过"), "{}", rejected.message);

    // 模拟全体阵亡后的“待换队”状态；下一次有效选择将开启新队并清空一次性记录。
    let lock = data_version_lock(&data_dir, "闹鬼屋").unwrap();
    let mut snap = load_snapshot(&save_dir, &load_data_dir(&data_dir).unwrap().rules, &lock).unwrap().snapshot;
    snap.progress["team_wipe_pending"] = serde_json::json!(true);
    save_snapshot(&save_dir, &snap, &load_data_dir(&data_dir).unwrap().rules, &lock).unwrap();
    let accepted = apply_progression_command_to_save(&save_dir, &data_dir, "闹鬼屋", &ProgressionCommand::SelectWorld {
        world_id: "无光的灯塔".into(), participant_ids: None,
    }).unwrap();
    assert!(accepted.accepted, "{}", accepted.message);
    let after = load_snapshot(&save_dir, &load_data_dir(&data_dir).unwrap().rules,
        &data_version_lock(&data_dir, "无光的灯塔").unwrap()).unwrap().snapshot;
    assert_eq!(after.progress["scenarios_played"], serde_json::json!(["无光的灯塔"]));
    assert_eq!(after.progress["team_wipe_pending"], serde_json::json!(false));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn production_folder_has_only_named_scenarios() {
    let data = production_data();
    let files = world_files(&data).unwrap();
    let names: Vec<String> = files.iter().map(|p| p.file_stem().unwrap().to_string_lossy().to_string()).collect();
    for required in ["无光的灯塔", "闹鬼屋"] {
        assert!(names.iter().any(|n| n == required), "缺少首发本 {required}");
    }
    let loaded = load_data_dir(&data).expect("new scenarios must pass schema validation");
    let ids: Vec<&str> = loaded.worlds.iter().map(|w| w.world_id.as_str()).collect();
    assert_eq!(ids, names);
    assert!(loaded.worlds.iter().all(|w| w.world_id == w.name && !w.name.is_empty()
        && !matches!(w.world_id.as_str(), "W01" | "W02")));
    for w in loaded.worlds.iter().filter(|w| matches!(w.world_id.as_str(), "无光的灯塔" | "闹鬼屋")) {
        assert_eq!(w.scenes.len(), 4);
    }
    assert!(loaded.worlds.iter().all(|w| !w.objective_rules.is_empty()));
}
