//! D-029：data/worlds/ 是自动扫描的剧本文件夹；新文件无需改代码就会进入读取结果。

use std::fs;
use std::path::{Path, PathBuf};

use maingodspace_core::schema::{load_data_dir, world_files};
use maingodspace_engine::persistence::data_version_lock;
use serde_json::Value;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let to = dst.join(entry.file_name());
        if entry.path().is_dir() { copy_dir(&entry.path(), &to); }
        else { fs::copy(entry.path(), to).unwrap(); }
    }
}

#[test]
fn new_json_file_in_worlds_folder_is_loaded_and_version_locked() {
    let root = std::env::temp_dir().join(format!("mgs_scenarios_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let data = root.join("data");
    copy_dir(&data_dir(), &data);
    let files = world_files(&data).unwrap();
    assert_eq!(files.len(), 2, "default folder has W01/W02");

    let mut world: Value = serde_json::from_str(
        &fs::read_to_string(data.join("worlds").join("W01.json")).unwrap()
    ).unwrap();
    world["world_id"] = Value::String("W99".into());
    world["name"] = Value::String("新剧本·自动扫描".into());
    fs::write(data.join("worlds").join("ZZZ_new_story.json"), serde_json::to_string_pretty(&world).unwrap()).unwrap();
    // 非 JSON（例如说明文件）不会被当成剧本。
    fs::write(data.join("worlds").join("README.md"), "not a scenario").unwrap();

    let loaded = load_data_dir(&data).unwrap();
    assert_eq!(loaded.worlds.len(), 3);
    assert_eq!(loaded.worlds.iter().map(|w| w.world_id.as_str()).collect::<Vec<_>>(), vec!["W01", "W02", "W99"]);
    let lock = data_version_lock(&data, "W99").unwrap();
    assert!(lock["data_hashes"].get("worlds/ZZZ_new_story.json").is_some());
    let _ = fs::remove_dir_all(root);
}
