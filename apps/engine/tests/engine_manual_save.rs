//! D-030：自动双槽之外的手动存档位（可主动写、可读取恢复，手动存档本身不被自动覆盖）。

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::default_w01_script;
use maingodspace_engine::manual_save;
use maingodspace_engine::persistence::{
    data_version_lock, load_logs_truncated, load_snapshot, MANIFEST_FILE, PUBLIC_LOG_FILE,
    REVIEW_LOG_FILE, SLOT_A, SLOT_B,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

#[test]
fn three_fixed_manual_slots_stay_independent() {
    let root = std::env::temp_dir().join(format!("mgs_manual_slots_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let save = root.join("save");
    fs::create_dir_all(&save).unwrap();
    let data_dir = data_dir();
    run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data_dir.clone(),
            source: Box::new(default_w01_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions { save_dir: Some(save.clone()), ..RunOptions::default() },
    ).unwrap();
    let one = manual_save::save_slot(&save, &data_dir, 1, None).unwrap();
    let three = manual_save::save_slot(&save, &data_dir, 3, None).unwrap();
    assert_eq!(one, three);
    assert_eq!(manual_save::info_slot(&save, &data_dir, 1).unwrap(), Some(one.clone()));
    assert!(manual_save::info_slot(&save, &data_dir, 2).unwrap().is_none());
    assert!(save.join("manual_1").join(MANIFEST_FILE).exists());
    assert!(save.join("manual_3").join(MANIFEST_FILE).exists());
    assert!(manual_save::save_slot(&save, &data_dir, 0, None).is_err());
    assert!(manual_save::save_slot(&save, &data_dir, 4, None).is_err());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn manual_save_is_independent_and_restore_overwrites_only_auto_slot() {
    let root = std::env::temp_dir().join(format!("mgs_manual_save_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let save = root.join("save");
    fs::create_dir_all(&save).unwrap();
    let data_dir = data_dir();
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed: 5,
            data_dir: data_dir.clone(),
            source: Box::new(default_w01_script()),
            strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions { save_dir: Some(save.clone()), ..RunOptions::default() },
    ).unwrap();
    assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"));
    assert!(manual_save::info(&save, &data_dir).unwrap().is_none());

    let saved_info = manual_save::save(&save, &data_dir, None).unwrap();
    assert_eq!(saved_info.world_id, "W01");
    assert!(saved_info.round > 0);
    assert!(save.join("manual").join(MANIFEST_FILE).exists());
    assert!(manual_save::info(&save, &data_dir).unwrap().is_some());

    let manual_dir = save.join("manual");
    let lock = data_version_lock(&data_dir, "W01").unwrap();
    let manual_loaded = load_snapshot(&manual_dir, &load_data_dir(&data_dir).unwrap().rules, &lock).unwrap();
    let manual_snapshot = serde_json::to_value(&manual_loaded.snapshot).unwrap();
    let (manual_logs, _, _) = load_logs_truncated(&manual_dir, manual_loaded.snapshot.save_seq).unwrap();

    // 模拟自动槽被之后的游戏覆盖/损坏；手动存档必须不受影响。
    for name in [MANIFEST_FILE, "slot_A.json", "slot_B.json", PUBLIC_LOG_FILE, REVIEW_LOG_FILE] {
        let _ = fs::remove_file(save.join(name));
    }
    assert!(manual_save::info(&save, &data_dir).unwrap().is_some(), "手动位仍在");

    let restored = manual_save::restore(&save, &data_dir).unwrap();
    assert_eq!(restored, saved_info);
    let rules = load_data_dir(&data_dir).unwrap().rules;
    let auto_loaded = load_snapshot(&save, &rules, &lock).unwrap();
    assert_eq!(serde_json::to_value(&auto_loaded.snapshot).unwrap(), manual_snapshot);
    let (auto_logs, _, _) = load_logs_truncated(&save, auto_loaded.snapshot.save_seq).unwrap();
    assert_eq!(auto_logs.len(), manual_logs.len());
    assert!(save.join(format!("{}.json", SLOT_A)).exists() || save.join(format!("{}.json", SLOT_B)).exists());
    let _ = fs::remove_dir_all(root);
}
