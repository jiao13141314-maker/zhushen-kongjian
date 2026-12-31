//! 一次性全流程验收：新存档 → 主神选人 → W01 通关 → 个人点数消费
//! → 升级空间 → 换 W02 → 带血统/天赋/训练继续通关 → 自动消费 → 再选世界。

#![allow(dead_code)]

use std::env;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use maingodspace_engine::player_intervention::UiView;
use maingodspace_engine::progression::ProgressionCommand;

#[path = "../../../../apps/desktop/src-tauri/src/session.rs"]
mod session;
use session::{SessionState, StartOptions};

fn wait_done(state: &SessionState, secs: u64) -> bool {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < deadline {
        if !state.inner.lock().unwrap().running { return true; }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

fn view(state: &SessionState) -> UiView {
    state.ui_view().expect("ui_view")
}

fn ch<'a>(v: &'a UiView, id: &str) -> &'a serde_json::Value {
    v.characters.iter().find(|c| c["id"] == id).expect("character")
}

fn points(v: &UiView, id: &str) -> i64 {
    ch(v, id)["personal_points"].as_i64().unwrap_or(-1)
}

fn cmd(state: &SessionState, label: &str, command: ProgressionCommand) {
    let r = state.submit_progression_command(command).expect("progression call");
    println!("[PROGRESSION] {label}: accepted={} {}", r.accepted, r.message);
    assert!(r.accepted, "progression rejected: {label}: {}", r.message);
}

fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data_dir = repo.join("data");
    env::set_var("MGS_DATA_DIR", &data_dir);
    let dir = env::temp_dir().join("mgs_flow_v011_fresh");
    if dir.exists() { std::fs::remove_dir_all(&dir).expect("remove old test save"); }
    let state = SessionState::default();

    println!("=== 1. FRESH SAVE: W01 with R01/R02 only ===");
    state.start(StartOptions {
        seed: 5,
        save_dir: dir.to_string_lossy().into(),
        resume: false,
        world_id: Some("W01".into()),
        participant_ids: Some(vec!["R01".into(), "R02".into()]),
        from_manual: false,
        manual_slot: None,
    }).unwrap();
    assert!(wait_done(&state, 30), "W01 did not finish");
    assert!(state.last_error().is_none(), "W01 error: {:?}", state.last_error());
    let v = view(&state);
    println!("W01 ended={} world={} round={} points R01={} R02={} R03={}",
        v.growth.world_ended, v.world_id, v.round, points(&v, "R01"), points(&v, "R02"), points(&v, "R03"));
    assert!(v.growth.world_ended, "W01 should be cleared");
    assert_eq!(points(&v, "R01"), 100);
    assert_eq!(points(&v, "R02"), 100);
    assert_eq!(points(&v, "R03"), 0, "R03 was not deployed and must not get points");
    assert_eq!(ch(&v, "R01")["in_lineup"], true);
    assert_eq!(ch(&v, "R03")["in_lineup"], false);
    let w01_grade = v.events.iter().rev()
        .find(|e| e.event_type == "ProgressCounterUpdated" && e.payload["reason"] == "world_end")
        .map(|e| e.payload["settlement"]["grade"].clone());
    println!("W01 grade={:?}", w01_grade);
    let purchases = v.events.iter().filter(|e| e.event_type == "ShopPurchase").count();
    println!("W01 events={} ShopPurchase={} PPAward={}", v.events.len(), purchases,
        v.events.iter().filter(|e| e.event_type == "PersonalPointsAwarded").count());

    println!("\n=== 2. SPEND PERSONAL POINTS BETWEEN WORLDS ===");
    cmd(&state, "R01 train observation (45)", ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "TRAIN_OBSERVATION".into() });
    cmd(&state, "R01 shop scope (30)", ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "SHOP_SCOPE".into() });
    cmd(&state, "R01 stim (25)", ProgressionCommand::BuyShopItem { character_id: "R01".into(), item_id: "SHOP_STIM".into() });
    cmd(&state, "R02 bloodline ember (60)", ProgressionCommand::BuyShopItem { character_id: "R02".into(), item_id: "BL_EMBER".into() });
    cmd(&state, "R02 gauntlet (40)", ProgressionCommand::BuyShopItem { character_id: "R02".into(), item_id: "SHOP_GAUNTLET".into() });
    let v = view(&state);
    println!("after shop: R01 obs={} maxhp={} equip={:?} points={}",
        ch(&v, "R01")["attributes"]["观察"], ch(&v, "R01")["max_hp"],
        ch(&v, "R01")["equipment"].as_array().map(|a| a.iter().map(|e| e["id"].clone()).collect::<Vec<_>>()),
        points(&v, "R01"));
    println!("after shop: R02 bloodline={} maxhp={} combat={} points={}",
        ch(&v, "R02")["bloodline"], ch(&v, "R02")["max_hp"], ch(&v, "R02")["combat"], points(&v, "R02"));
    assert_eq!(ch(&v, "R01")["attributes"]["观察"], 5);
    assert_eq!(ch(&v, "R01")["max_hp"], 12);
    assert_eq!(ch(&v, "R02")["bloodline"], "BL_EMBER");
    assert_eq!(ch(&v, "R02")["max_hp"], 14);
    assert_eq!(ch(&v, "R02")["combat"]["attack"], 12);
    assert_eq!(points(&v, "R01"), 0);
    assert_eq!(points(&v, "R02"), 0);
    assert_eq!(v.events.iter().filter(|e| e.event_type == "ShopPurchase").count(), 5);

    println!("\n=== 3. UPGRADE SPACE AND SELECT W02 (ALL THREE) ===");
    cmd(&state, "upgrade space to level 2", ProgressionCommand::UpgradeSpaceLevel);
    let v = view(&state);
    assert_eq!(v.growth.space_level, 2);
    assert!(v.growth.worlds.iter().any(|w| w.world_id == "W02"));
    cmd(&state, "select W02 / lineup R01,R02,R03", ProgressionCommand::SelectWorld {
        world_id: "W02".into(),
        participant_ids: Some(vec!["R01".into(), "R02".into(), "R03".into()]),
    });
    let v = view(&state);
    println!("after select: world={} ended={} R01 line={} R03 line={} R01 obs={} R02 bloodline={}",
        v.world_id, v.growth.world_ended, ch(&v, "R01")["in_lineup"], ch(&v, "R03")["in_lineup"],
        ch(&v, "R01")["attributes"]["观察"], ch(&v, "R02")["bloodline"]);
    assert_eq!(v.world_id, "W02");
    assert!(!v.growth.world_ended);
    assert_eq!(ch(&v, "R01")["attributes"]["观察"], 5, "training must survive cycle reset");
    assert_eq!(ch(&v, "R02")["bloodline"], "BL_EMBER", "bloodline must survive cycle reset");
    assert_eq!(ch(&v, "R03")["in_lineup"], true);

    println!("\n=== 4. SECOND WORLD WITH UPGRADES ===");
    state.start(StartOptions {
        seed: 5,
        save_dir: dir.to_string_lossy().into(),
        resume: true,
        world_id: None,
        participant_ids: None,
        from_manual: false,
        manual_slot: None,
    }).unwrap();
    assert!(wait_done(&state, 30), "W02 did not finish");
    assert!(state.last_error().is_none(), "W02 error: {:?}", state.last_error());
    let v = view(&state);
    println!("W02 ended={} round={} points R01={} R02={} R03={}",
        v.growth.world_ended, v.round, points(&v, "R01"), points(&v, "R02"), points(&v, "R03"));
    assert!(v.growth.world_ended, "W02 should be cleared");
    assert!(points(&v, "R01") > 0 && points(&v, "R01") == points(&v, "R02"));
    assert_eq!(points(&v, "R01"), points(&v, "R02"));
    assert_eq!(points(&v, "R02"), points(&v, "R03"));
    let total_before_auto: i64 = ["R01", "R02", "R03"].iter().map(|id| points(&v, id)).sum();

    println!("\n=== 5. AUTO SHOP AFTER SECOND WORLD ===");
    cmd(&state, "auto_shop profile 100%", ProgressionCommand::AutoShop { strategy: "profile".into(), budget_percent: 100 });
    let v = view(&state);
    let total_after_auto: i64 = ["R01", "R02", "R03"].iter().map(|id| points(&v, id)).sum();
    println!("points before auto={} after={}", total_before_auto, total_after_auto);
    println!("talents R01={:?} R02={:?} R03={:?}", ch(&v, "R01")["personal_talents"], ch(&v, "R02")["personal_talents"], ch(&v, "R03")["personal_talents"]);
    println!("bloodlines R01={} R02={} R03={}", ch(&v, "R01")["bloodline"], ch(&v, "R02")["bloodline"], ch(&v, "R03")["bloodline"]);
    println!("auto completions={}", v.events.iter().filter(|e| e.event_type == "AutoShopCompleted").count());
    assert!(total_after_auto < total_before_auto, "auto shop must spend points");
    assert!(v.events.iter().any(|e| e.event_type == "AutoShopCompleted"));
    assert!(["R01", "R02", "R03"].iter().any(|id| {
        ch(&v, id)["personal_talents"].as_array().map(|a| !a.is_empty()).unwrap_or(false)
            || ch(&v, id)["bloodline"].as_str().is_some()
            || ch(&v, id)["equipment"].as_array().map(|a| a.len() > 0).unwrap_or(false)
    }), "auto shop must change some held item");

    println!("\n=== 6. SELECT W01 AGAIN with R01/R03; upgrades survive ===");
    cmd(&state, "select W01 / lineup R01,R03", ProgressionCommand::SelectWorld {
        world_id: "W01".into(),
        participant_ids: Some(vec!["R01".into(), "R03".into()]),
    });
    let v = view(&state);
    println!("after second select: world={} R01 line={} R02 line={} R03 line={} R01 obs={} R02 bloodline={}",
        v.world_id, ch(&v, "R01")["in_lineup"], ch(&v, "R02")["in_lineup"], ch(&v, "R03")["in_lineup"],
        ch(&v, "R01")["attributes"]["观察"], ch(&v, "R02")["bloodline"]);
    assert_eq!(v.world_id, "W01");
    assert_eq!(ch(&v, "R01")["in_lineup"], true);
    assert_eq!(ch(&v, "R02")["in_lineup"], false);
    assert_eq!(ch(&v, "R03")["in_lineup"], true);
    assert_eq!(ch(&v, "R01")["attributes"]["观察"], 5);
    assert!(ch(&v, "R02")["bloodline"].as_str().is_some());
    assert_eq!(v.growth.counters.get("worlds_cleared").copied(), Some(2));
    assert!(state.last_error().is_none());

    println!("\nFLOW OK — save_dir={}", dir.display());
}
