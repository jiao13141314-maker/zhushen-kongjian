// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! D-012：真实玩家路径模拟游玩剧本（可复跑回归工具）。
//! 直接驱动 apps/desktop/src-tauri/src/session.rs，覆盖：
//! 启动 → 合法/非法主神干预 → 提前成长拒绝 → 通关 → 局间成长序列
//! → 选择下一周目世界（含跨世界数据版本锁重算）→ 从双槽存档恢复并通关。
//! 用法：cargo run --offline --manifest-path tools/playthrough/Cargo.toml --
//!       [--world W01|W02] [--next-world W01|W02] [--seed 5] [--save-dir /tmp/...]

#![allow(dead_code)]
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use maingodspace_engine::intervention::InterventionChoice;
use maingodspace_engine::persistence::{active_world_id, data_version_lock, load_snapshot};
use maingodspace_engine::player_intervention::PlayerCommand;
use maingodspace_engine::progression::ProgressionCommand;
use serde_json::json;

#[path = "../../../apps/desktop/src-tauri/src/session.rs"]
mod session;

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

fn wait_until<F: Fn() -> bool>(deadline_secs: u64, cond: F) -> bool {
    let deadline = Instant::now() + Duration::from_secs(deadline_secs);
    while Instant::now() < deadline {
        if cond() { return true; }
        std::thread::sleep(Duration::from_millis(40));
    }
    false
}

fn summarize(tag: &str, state: &session::SessionState) {
    let v = match state.ui_view() {
        Ok(v) => v,
        Err(e) => panic!("[{}] ui_view 失败：{}", tag, e),
    };
    let g = &v.growth;
    let mut types: BTreeMap<String, usize> = BTreeMap::new();
    for e in &v.events {
        *types.entry(e.event_type.clone()).or_default() += 1;
    }
    println!("[{}] world={} round={}/{} phase={} save_seq={} world_ended={}",
        tag, v.world_id, v.round, v.max_rounds, v.phase, v.save_seq, g.world_ended);
    println!("  treasury={} interventions_used={}/{} death_override_used={}/{}",
        v.treasury, v.interventions_used, v.interventions_remaining,
        v.death_override_used, v.death_override_remaining);
    println!("  growth: level={} title={} slots={} tier={} talent_slots={} achievements={:?} counters={}",
        g.space_level, g.space_title, g.character_slots, g.world_tier, g.talent_slots,
        g.achievements.iter().map(|a| (a.key.clone(), a.current, a.threshold, a.unlocked)).collect::<Vec<_>>(),
        serde_json::to_string(&g.counters).unwrap());
    println!("  memories={} candidates={} inheritance_records={} events={}",
        g.memory_bodies.len(), g.recruit_candidates.len(), g.inheritance_records.len(), v.events.len());
    println!("  event_types={:?}", types);
    println!("  player_outcomes={:?}", state.recent_outcomes());
    println!("  progression_outcomes={:?}", state.recent_progression_outcomes());
    println!("  last_error={:?}", state.last_error());
}

fn world_specific(world_id: &str) -> (&'static str, &'static str, &'static str, serde_json::Value) {
    match world_id {
        "W02" => ("I21", "S12", "F13", json!(true)),
        _ => ("I05", "S02", "F03", json!("unlocked")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let world_id = arg_value(&args, "--world").unwrap_or_else(|| "W01".into());
    let next_world = arg_value(&args, "--next-world").unwrap_or_else(|| "W01".into());
    let seed = arg_value(&args, "--seed").and_then(|s| s.parse::<u64>().ok()).unwrap_or(5);
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let dir = arg_value(&args, "--save-dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join(format!("mgs_playthrough_{}_{}", world_id, std::process::id())));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("MGS_DATA_DIR", &data_dir);
    let (legal_item, rewrite_scene, rewrite_fact, rewrite_value) = world_specific(&world_id);
    let data = maingodspace_core::schema::load_data_dir(&data_dir).unwrap();
    assert!(data.worlds.iter().any(|w| w.world_id == world_id), "未知起始世界 {}", world_id);
    assert!(data.worlds.iter().any(|w| w.world_id == next_world), "未知下一周目世界 {}", next_world);
    let state = session::SessionState::default();

    println!("=== 第一周目：启动 {} seed {} ===", world_id, seed);
    state.start(session::StartOptions {
        seed,
        save_dir: dir.to_string_lossy().into(),
        resume: false,
        world_id: Some(world_id.clone()),
        participant_ids: None,
        from_manual: false,
        manual_slot: None,
    }).unwrap();
    let t0 = Instant::now();
    assert!(wait_until(10, || dir.join("manifest.json").exists()), "manifest 未生成");

    let mut sent: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut death_choices = 0;
    let deadline = Instant::now() + Duration::from_secs(45);
    while Instant::now() < deadline {
        if !state.inner.lock().unwrap().running { break; }
        let elapsed = t0.elapsed().as_millis();
        if let Ok(v) = state.ui_view() {
            if elapsed > 100 && sent.insert("airdrop_ok".to_string()) {
                let r = state.submit_command(PlayerCommand::AirDrop {
                    item_id: legal_item.into(), target_character_id: Some("R01".into()),
                });
                println!("[t={}ms] 提交合法空投 {} -> {:?}", elapsed, legal_item, r);
            }
            if elapsed > 200 && sent.insert("rewrite_ok".to_string()) {
                let r = state.submit_command(PlayerCommand::RewriteFact {
                    scene_id: rewrite_scene.into(), fact_id: rewrite_fact.into(),
                    new_value: rewrite_value.clone(),
                });
                println!("[t={}ms] 提交合法改写 {}:{}={} -> {:?}", elapsed, rewrite_scene, rewrite_fact, rewrite_value, r);
            }
            if elapsed > 300 && sent.insert("airdrop_bad".to_string()) {
                let r = state.submit_command(PlayerCommand::AirDrop {
                    item_id: "I99".into(), target_character_id: None,
                });
                println!("[t={}ms] 提交非法空投 I99 -> {:?}", elapsed, r);
            }
            if elapsed > 400 && sent.insert("upgrade_early".to_string()) {
                let r = state.submit_progression_command(ProgressionCommand::UpgradeSpaceLevel);
                println!("[t={}ms] 提交提前升级 -> {:?}", elapsed, r);
            }
            if elapsed > 500 && sent.insert("recruit_early".to_string()) {
                let r = state.submit_progression_command(ProgressionCommand::Recruit { tendency: "cautious".into() });
                println!("[t={}ms] 提交提前招募 -> {:?}", elapsed, r);
            }
            if let Some(prompt) = &v.prompt {
                let key = format!("death_{}", prompt.decision_id);
                if sent.insert(key) {
                    println!("[t={}ms] 免死弹窗：{}/{} 队列 {}/{} 剩余 {:.1}s",
                        elapsed, prompt.decision_id, prompt.character_id,
                        prompt.queue_position, prompt.queue_size, prompt.remaining_seconds);
                    let choice = if death_choices == 0 {
                        InterventionChoice::Intervene
                    } else {
                        InterventionChoice::Decline
                    };
                    death_choices += 1;
                    let r = state.submit_death_choice(
                        prompt.decision_id.clone(), prompt.character_id.clone(), choice,
                    );
                    println!("[t={}ms] 提交免死决策 {:?} -> {:?}", elapsed, choice, r);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    assert!(!state.inner.lock().unwrap().running, "第一周目未在 45s 内结束");
    println!("第一周目耗时 {:.2}s", t0.elapsed().as_secs_f64());
    summarize("第一周目终局", &state);
    let first_view = state.ui_view().unwrap();
    assert_eq!(first_view.world_id, world_id);
    assert_eq!(first_view.growth.world_ended, true, "第一周目必须通关");
    let outcomes = state.recent_outcomes();
    assert!(outcomes.iter().any(|o| o.status == maingodspace_engine::player_intervention::CommandStatus::Applied),
        "合法干预必须被应用：{:?}", outcomes);
    assert!(outcomes.iter().any(|o| o.status == maingodspace_engine::player_intervention::CommandStatus::Rejected),
        "非法空投必须被拒绝：{:?}", outcomes);
    let early = state.recent_progression_outcomes();
    assert!(early.iter().any(|o| !o.accepted), "提前成长指令必须被拒绝：{:?}", early);

    println!("\n=== 局间永久成长序列 ===");
    let first_lock = data_version_lock(&data_dir, &world_id).unwrap();
    let pre = load_snapshot(&dir, &data.rules, &first_lock).unwrap();
    println!("招募前快照 treasury={:?} save_seq={}", pre.snapshot.treasury, pre.snapshot.save_seq);
    let commands = vec![
        ("升级空间等级", ProgressionCommand::UpgradeSpaceLevel),
        ("激活天赋 T_CHECK_PLUS1", ProgressionCommand::ActivateTalent {
            talent_id: "T_CHECK_PLUS1".into(), character_id: "R01".into(),
        }),
        ("招募 cautious", ProgressionCommand::Recruit { tendency: "cautious".into() }),
        ("刷新候选", ProgressionCommand::RefreshCandidates { tendency: "cautious".into() }),
    ];
    for (label, cmd) in commands {
        let r = state.submit_progression_command(cmd.clone()).unwrap();
        println!("[{}] {:?}", label, r);
        // 升级与天赋为第一周目通关后的必达里程碑；招募/刷新受双账本神力约束，
        // 余额不足时按规则拒绝（见 D-008 / D-011），不作为剧本失败条件。
        if matches!(cmd, ProgressionCommand::UpgradeSpaceLevel | ProgressionCommand::ActivateTalent { .. }) {
            assert!(r.accepted, "{} 失败：{}", label, r.message);
        }
    }
    let v = state.ui_view().unwrap();
    if let Some(cand) = v.growth.recruit_candidates.first() {
        let cid = cand["id"].as_str().unwrap_or("").to_string();
        let r = state.submit_progression_command(ProgressionCommand::HireCandidate { candidate_id: cid.clone() }).unwrap();
        println!("[录用候选 {}] {:?}", cid, r);
    }
    let v = state.ui_view().unwrap();
    if let Some(mem) = v.growth.memory_bodies.iter().find(|m| !m.consumed) {
        let mid = mem.memory_id.clone();
        let attr = mem.attributes.as_object().and_then(|o| o.keys().next().cloned())
            .unwrap_or_else(|| "体魄".into());
        let r = state.submit_progression_command(ProgressionCommand::ApplyInheritance {
            memory_id: mid.clone(), target_character_id: "R01".into(),
            kind: "attribute".into(), name: attr.clone(),
        }).unwrap();
        println!("[继承 {} 属性 {}] {:?}", mid, attr, r);
    }
    let sel = state.submit_progression_command(
        ProgressionCommand::SelectWorld { world_id: next_world.clone(), participant_ids: None },
    ).unwrap();
    println!("[选择下一周目世界 {}] {:?}", next_world, sel);
    assert!(sel.accepted, "切换世界失败：{}", sel.message);
    assert_eq!(active_world_id(&dir).unwrap(), next_world, "存档活动世界必须已切换");
    let next_lock = data_version_lock(&data_dir, &next_world).unwrap();
    assert_ne!(first_lock, next_lock, "新世界必须启用新数据版本锁");
    let loaded_next = load_snapshot(&dir, &data.rules, &next_lock).unwrap();
    assert_eq!(loaded_next.snapshot.world_id, next_world);
    summarize("成长序列后", &state);

    println!("\n=== 第二周目：从双槽存档恢复 {} ===", next_world);
    state.start(session::StartOptions {
        seed,
        save_dir: dir.to_string_lossy().into(),
        resume: true,
        world_id: None, // 省略时从当前活动槽自动判定世界
        participant_ids: None,
        from_manual: false,
        manual_slot: None,
    }).unwrap();
    let t1 = Instant::now();
    assert!(wait_until(45, || !state.inner.lock().unwrap().running), "第二周目未结束");
    println!("第二周目耗时 {:.2}s", t1.elapsed().as_secs_f64());
    summarize("第二周目终局", &state);
    let second_view = state.ui_view().unwrap();
    assert_eq!(second_view.world_id, next_world);
    assert_eq!(second_view.growth.world_ended, true, "第二周目必须通关");
    assert_eq!(second_view.growth.counters.get("worlds_cleared").copied(), Some(2));
    assert_eq!(second_view.growth.space_level, 2);
    assert!(state.last_error().is_none(), "会话不应有未处理错误：{:?}", state.last_error());

    println!("\n模拟游玩剧本通过：{} → {}，seed={}，save_dir={}", world_id, next_world, seed, dir.display());
}
