// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P6 存档与事件日志验收集成测试（规格 14.1.1 / 第 16 章）：
//! 15、39、41、51，以及原子写、单文件资产状态、加载校验顺序、日志截断与续跑幂等。
//! 全部断网、确定性、使用临时目录，不污染 data/ 与工作区。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use maingodspace_core::model::{EventEntry, Phase, SaveSnapshot};
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::default_w01_script;
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::intervention::{
    apply_intervention_decision, InterventionChoice, InterventionDecision, InterventionResponse,
    InterventionSource,
};
use maingodspace_engine::persistence::{
    data_version_lock, load_logs_truncated, load_snapshot, recover_slot, save_snapshot,
    LoadErrorKind, MANIFEST_FILE, PUBLIC_LOG_FILE, REVIEW_LOG_FILE, SLOT_A, SLOT_B,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

static TEST_ID: AtomicU64 = AtomicU64::new(0);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn temp_dir(tag: &str) -> PathBuf {
    let id = TEST_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "mgs_p6_{}_{}_{}", tag, std::process::id(), id
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let target = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// D-027 后无限回合；P6 的存档测试沿用旧 12 回合窗口，测试自己收束。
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

fn run_saved(data: PathBuf, save: PathBuf, seed: u64, resume: bool) -> maingodspace_engine::RunReport {
    run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed,
            data_dir: data,
            source: Box::new(default_w01_script()),
            strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions { save_dir: Some(save), intervention: None, resume, player_intervention: None,
            player_commands: Some(Box::new(StopAfter12 { calls: 0 })), progression_commands: None,
                initial_lineup: None,},
    )
    .unwrap_or_else(|errs| panic!("P6 运行失败：{}", errs.join("；")))
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// 文本替换以保留 JSON 首字段 schema_version（serde_json::Value 会按字母重排键）。
fn patch_text(path: &Path, from: &str, to: &str) -> Vec<u8> {
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "未找到替换目标 {}：{}", from, path.display());
    let bytes = text.replacen(from, to, 1).into_bytes();
    fs::write(path, &bytes).unwrap();
    bytes
}

#[test]
fn p6_acceptance_15_save_roundtrip() {
    let root = temp_dir("15");
    let save = root.join("save");
    let data = data_dir();
    let report = run_saved(data.clone(), save.clone(), 5, false);
    assert!(report.save_receipts.len() > 10, "每阶段与游标追加应多次落盘");
    assert!(report.save_receipts.iter().any(|r| r.slot == SLOT_A));
    assert!(report.save_receipts.iter().any(|r| r.slot == SLOT_B), "双槽轮换");
    for w in report.save_receipts.windows(2) {
        assert!(w[1].save_seq > w[0].save_seq, "save_seq 必须单调递增");
        assert_ne!(w[1].slot, w[0].slot, "新快照必须写入非当前有效槽");
    }
    // 无临时文件残留；首个字段为 schema_version；资产状态单文件。
    let names: Vec<String> = fs::read_dir(&save).unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert!(names.iter().all(|n| !n.ends_with(".tmp")), "不得残留 .tmp：{:?}", names);
    for name in [MANIFEST_FILE, PUBLIC_LOG_FILE, REVIEW_LOG_FILE, "slot_A.json", "slot_B.json"] {
        assert!(names.contains(&name.to_string()), "缺少存档文件 {}", name);
    }
    let active = read_json(&save.join(MANIFEST_FILE))["active_slot"].as_str().unwrap().to_string();
    let slot_text = fs::read_to_string(save.join(format!("{}.json", active))).unwrap();
    assert!(slot_text.trim_start().starts_with("{\"schema_version\":"), "首字段必须是 schema_version");
    let snap: SaveSnapshot = serde_json::from_str(&slot_text).unwrap();
    for key in ["vault_balance", "run_available", "run_spent"] {
        assert!(serde_json::to_value(&snap.treasury).unwrap().get(key).is_some(), "资产字段 {} 应在同一快照", key);
    }
    assert!(snap.interventions.get("used").is_some());
    assert!(snap.progress.get("objectives_completed").is_some());
    assert!(snap.progress.get("logical_calls").is_some());

    // 程序关闭后重新加载：状态重建只读快照，与运行结束状态完全一致。
    let loaded = load_data_dir(&data).unwrap();
    let lock = data_version_lock(&data, "W01").unwrap();
    let stored = load_snapshot(&save, &loaded.rules, &lock).unwrap();
    let restored = EngineState::from_snapshot(&stored.snapshot, loaded.constants, loaded.rules, loaded.worlds[0].clone()).unwrap();
    assert_eq!(restored.phase, report.final_state.phase);
    assert_eq!(restored.round, report.final_state.round);
    assert_eq!(restored.characters, report.final_state.characters);
    assert_eq!(restored.treasury, report.final_state.treasury);
    assert_eq!(restored.world_ended, report.final_state.world_ended);
    assert_eq!(restored.seed, 5);
    assert_eq!(stored.used_slot, active);

    // 已结束存档续跑：不重算、不改判。
    let resumed = run_saved(data, save.clone(), 5, true);
    assert_eq!(resumed.final_state.world_ended, report.final_state.world_ended);
    assert_eq!(resumed.final_state.treasury, report.final_state.treasury);
    assert_eq!(resumed.final_state.save_seq, stored.snapshot.save_seq);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p6_acceptance_39_world_data_version_lock() {
    let root = temp_dir("39");
    let data = root.join("data");
    let save = root.join("save");
    copy_dir(&data_dir(), &data);
    run_saved(data.clone(), save.clone(), 42, false);
    let loaded = load_data_dir(&data).unwrap();
    let lock = data_version_lock(&data, "W01").unwrap();

    // 只改价格、不改 constants_version：哈希变化必须拒绝加载，禁止静默套用新版数据。
    let constants_path = data.join("constants.json");
    let original = fs::read_to_string(&constants_path).unwrap();
    let modified = original.replace("\"air_drop\": 30", "\"air_drop\": 999");
    assert_ne!(original, modified);
    fs::write(&constants_path, &modified).unwrap();
    let err = load_snapshot(&save, &loaded.rules, &data_version_lock(&data, "W01").unwrap()).unwrap_err();
    assert_eq!(err.kind, LoadErrorKind::VersionLockMismatch);
    assert!(err.detail.contains("禁止自动套用最新版"), "{}", err.detail);

    // 恢复原文件后加载成功。
    fs::write(&constants_path, &original).unwrap();
    assert!(load_snapshot(&save, &loaded.rules, &lock).is_ok());

    // 改版本字符串也必须拒绝。
    let bumped = original.replace("\"constants_version\":", "\"constants_version\": \"9.9.9\",\n  \"unused\":");
    fs::write(&constants_path, &bumped).unwrap();
    let err2 = load_snapshot(&save, &loaded.rules, &data_version_lock(&data, "W01").unwrap()).unwrap_err();
    assert_eq!(err2.kind, LoadErrorKind::VersionLockMismatch);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p6_acceptance_41_save_slot_recovery() {
    let root = temp_dir("41");
    let save = root.join("save");
    let data = data_dir();
    let report = run_saved(data.clone(), save.clone(), 5, false);
    let loaded = load_data_dir(&data).unwrap();
    let lock = data_version_lock(&data, "W01").unwrap();
    let healthy = load_snapshot(&save, &loaded.rules, &lock).unwrap();
    let active = healthy.used_slot.clone();
    let backup = if active == SLOT_A { SLOT_B } else { SLOT_A };
    let backup_path = save.join(format!("{}.json", backup));
    let backup_bytes = fs::read(&backup_path).unwrap();
    let manifest_before = fs::read(save.join(MANIFEST_FILE)).unwrap();
    let backup_seq = healthy.manifest.slots.get(backup).unwrap().save_seq;

    // 损坏当前有效槽：半截 JSON。
    let active_path = save.join(format!("{}.json", active));
    fs::write(&active_path, "{\"schema_version\":1,\"save_seq\":").unwrap();
    let err = load_snapshot(&save, &loaded.rules, &lock).unwrap_err();
    assert!(matches!(err.kind, LoadErrorKind::SnapshotCorrupt | LoadErrorKind::ChecksumMismatch));
    assert_eq!(err.file, active_path.display().to_string());
    assert_eq!(err.recoverable_slot.as_deref(), Some(backup), "必须指出可恢复槽位：{}", err);
    assert_eq!(fs::read(&backup_path).unwrap(), backup_bytes, "不得覆盖唯一有效备份");
    assert_eq!(fs::read(save.join(MANIFEST_FILE)).unwrap(), manifest_before, "不得静默重置 manifest");

    // 显式恢复备份槽。
    let recovered = recover_slot(&save, backup, &loaded.rules, &lock).unwrap();
    assert_eq!(recovered.used_slot, backup);
    assert_eq!(recovered.snapshot.save_seq, backup_seq);
    assert_eq!(read_json(&save.join(MANIFEST_FILE))["active_slot"], backup);
    assert_eq!(fs::read(&backup_path).unwrap(), backup_bytes, "恢复只改 manifest，不覆盖槽文件");

    // 校验和篡改（保持合法 JSON 与首字段 schema_version）必须被明确检出。
    let old_round = serde_json::from_slice::<Value>(&backup_bytes).unwrap()["round"].as_u64().unwrap();
    patch_text(&backup_path, &format!("\"round\":{}", old_round), "\"round\":999");
    let err2 = load_snapshot(&save, &loaded.rules, &lock).unwrap_err();
    assert_eq!(err2.kind, LoadErrorKind::ChecksumMismatch);
    assert_eq!(err2.file, backup_path.display().to_string());
    assert!(report.save_receipts.len() > 1);
    fs::remove_dir_all(&root).unwrap();
}

#[derive(Default)]
struct ScriptedIntervention {
    responses: Vec<InterventionResponse>,
    calls: usize,
}

impl InterventionSource for ScriptedIntervention {
    fn decide(&mut self, _character_id: &str, _decision_id: &str, _remaining_seconds: f64) -> InterventionResponse {
        let idx = self.calls;
        self.calls += 1;
        self.responses.get(idx).cloned().unwrap_or(InterventionResponse::Timeout)
    }
}

/// 在 S01 注入两个必中的伤害动作，使 R01/R02 同回合濒死，按 character_id 顺序弹窗。
fn fatal_world_data() -> PathBuf {
    let root = temp_dir("51_data");
    copy_dir(&data_dir(), &root);
    let world_path = root.join("worlds/W01.json");
    let mut world: Value = read_json(&world_path);
    let actor = |id: &str, role: &str| json!({
        "action_id": id,
        "name": id,
        "description": "测试用致命动作",
        "target_type": "none",
        "preconditions": [],
        "check_type": "none",
        "difficulty": "simple",
        "costs": {},
        "priority": "lethal",
        "success_effects": ["damage:99"],
        "failure_effects": [],
        "visibility": "public",
        "allowed_roles": [role]
    });
    if let Some(scenes) = world["scenes"].as_array_mut() {
        if let Some(s01) = scenes.iter_mut().find(|s| s["scene_id"] == "S01") {
            s01["legal_actions"].as_array_mut().unwrap().push(actor("fatal_r01", "R01"));
            s01["legal_actions"].as_array_mut().unwrap().push(actor("fatal_r02", "R02"));
        }
    }
    fs::write(&world_path, serde_json::to_string_pretty(&world).unwrap()).unwrap();
    root
}

fn fatal_script() -> maingodspace_engine::command::FixtureDecisionSource {
    use maingodspace_engine::command::{ActionIntent, CallType, FixtureDecisionSource, ScriptPayload};
    let mut src = FixtureDecisionSource::default().with_default_skip();
    for (role, action) in [("R01", "fatal_r01"), ("R02", "fatal_r02"), ("R03", "wait")] {
        src.insert(1, role, CallType::Action, 0, ScriptPayload::Action(ActionIntent {
            character_id: role.into(), action_id: action.into(), target: None,
            intent_text: "测试动作".into(),
        }));
    }
    src
}

#[test]
fn p6_acceptance_51_resume_idempotent() {
    let data = fatal_world_data();
    let save = temp_dir("51_save");
    let lock = data_version_lock(&data, "W01").unwrap();
    let loaded = load_data_dir(&data).unwrap();

    // 首个弹窗选干预；第二个弹窗到达时模拟进程强杀（第一个决策已落盘）。
    let first_source = ScriptedIntervention {
        responses: vec![
            InterventionResponse::Decision(InterventionDecision {
                decision_id: "decision-r1-R01".into(),
                character_id: "R01".into(),
                choice: InterventionChoice::Intervene,
            }),
            InterventionResponse::CrashAfterSave,
        ],
        calls: 0,
    };
    let err = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data.clone(),
            source: Box::new(fatal_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save.clone()),
            intervention: Some(Box::new(first_source)),
            resume: false,
            player_intervention: None, player_commands: Some(Box::new(StopAfter12 { calls: 0 })), progression_commands: None,

                initial_lineup: None,},
    ).unwrap_err();
    assert!(err.join("；").contains("simulated_crash_after_save"), "{:?}", err);

    // 崩溃点存档：phase、弹窗队列、游标、handled_decision_ids 与三个资产数自洽。
    let checkpoint = load_snapshot(&save, &loaded.rules, &lock).unwrap().snapshot;
    assert_eq!(checkpoint.phase, Phase::AwaitingIntervention);
    assert_eq!(checkpoint.pending_prompts, vec!["R02".to_string()]);
    assert_eq!(checkpoint.handled_decision_ids, vec!["decision-r1-R01".to_string()]);
    assert_eq!(checkpoint.resolve_cursor.len(), 3, "本回合 3 个行动已全部结算");
    assert_eq!(checkpoint.treasury.vault_balance, 900);
    assert_eq!(checkpoint.treasury.run_available, 600);
    assert_eq!(checkpoint.treasury.run_spent, 100);
    assert_eq!(checkpoint.interventions["used"], 1);
    assert_eq!(checkpoint.interventions["death_override_used"], 1);
    assert_eq!(checkpoint.characters.iter().find(|c| c.id == "R01").unwrap().status.hp, 1);
    assert_eq!(checkpoint.characters.iter().find(|c| c.id == "R02").unwrap().status.hp, 0);

    // 重启续跑：剩余弹窗续弹、结算从 resolve_cursor 继续；重复 decision_id 只生效一次。
    let second_source = ScriptedIntervention {
        responses: vec![InterventionResponse::Decision(InterventionDecision {
            decision_id: "decision-r1-R02".into(),
            character_id: "R02".into(),
            choice: InterventionChoice::Intervene,
        })],
        calls: 0,
    };
    let resumed = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data.clone(),
            source: Box::new(fatal_script()), strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            save_dir: Some(save.clone()),
            intervention: Some(Box::new(second_source)),
            resume: true,
            player_intervention: None, player_commands: Some(Box::new(StopAfter12 { calls: 0 })), progression_commands: None,

                initial_lineup: None,},
    ).unwrap_or_else(|e| panic!("续跑失败：{}", e.join("；")));
    let st = &resumed.final_state;
    assert_eq!(st.characters.iter().find(|c| c.id == "R01").unwrap().status.hp, 1);
    assert_eq!(st.characters.iter().find(|c| c.id == "R02").unwrap().status.hp, 1);
    // 两次干预后 800/500；两人复活后 R03 仍活着，D-027 无限回合，测试在第 12 回合边界中止世界（无结算收入）。
    assert_eq!(st.treasury.vault_balance, 800);
    assert_eq!(st.treasury.run_available, 500);
    assert_eq!(st.treasury.run_spent, 200);
    assert_eq!(st.settlement_paid, true);
    assert_eq!(st.interventions_used, 3); // 两次免死 + 第 12 回合边界的测试中止
    assert_eq!(st.death_override_used, 2);
    assert!(st.pending_prompts.is_empty());
    assert_eq!(st.handled_decision_ids.len(), 2);
    let prompted = resumed.events.entries.iter().filter(|e| e.event_type == "InterventionPrompted").count();
    let used = resumed.events.entries.iter().filter(|e| e.event_type == "InterventionUsed").count();
    assert_eq!(prompted, 2, "两个弹窗各出现一次");
    assert_eq!(used, 3, "两次免死干预各扣一次神力，另有第 12 回合边界的测试中止指令");
    let damage = resumed.events.entries.iter().filter(|e| e.event_type == "DamageApplied").count();
    assert_eq!(damage, 2, "续跑未重复结算伤害");

    // 再次提交已处理的 decision_id：写 DuplicateDecisionIgnored，不改任何资源。
    let stored = load_snapshot(&save, &loaded.rules, &lock).unwrap();
    let mut state = EngineState::from_snapshot(&stored.snapshot, loaded.constants, loaded.rules, loaded.worlds[0].clone()).unwrap();
    let mut events = EventBuilder::default();
    apply_intervention_decision(
        &mut state, &mut events,
        &InterventionDecision {
            decision_id: "decision-r1-R01".into(),
            character_id: "R01".into(),
            choice: InterventionChoice::Intervene,
        },
        "r1-awaiting_intervention-R01",
    ).unwrap();
    assert_eq!(events.entries.len(), 1);
    assert_eq!(events.entries[0].event_type, "DuplicateDecisionIgnored");
    assert_eq!(state.treasury, st.treasury);
    assert_eq!(state.interventions_used, st.interventions_used);
    fs::remove_dir_all(&data).unwrap();
    fs::remove_dir_all(&save).unwrap();
}

#[test]
fn p6_load_validation_order_and_log_tail_truncated() {
    let root = temp_dir("order");
    let save = root.join("save");
    let data = data_dir();
    run_saved(data.clone(), save.clone(), 5, false);
    let loaded = load_data_dir(&data).unwrap();
    let lock = data_version_lock(&data, "W01").unwrap();
    let good = load_snapshot(&save, &loaded.rules, &lock).unwrap();
    let seq = good.snapshot.save_seq;
    let active = good.used_slot;
    let slot_path = save.join(format!("{}.json", active));
    let manifest_path = save.join(MANIFEST_FILE);

    // 1) schema_version 不符（manifest 与快照）。
    let mut m = read_json(&manifest_path);
    m["schema_version"] = json!(2);
    fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    assert_eq!(load_snapshot(&save, &loaded.rules, &lock).unwrap_err().kind, LoadErrorKind::SchemaVersionMismatch);
    m["schema_version"] = json!(1);
    fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();

    // 2) save_seq 与 manifest 不一致（同步校验和以检验顺序）。
    let bytes = patch_text(&slot_path, &format!("\"save_seq\":{}", seq), &format!("\"save_seq\":{}", seq + 3));
    m["slots"][&active]["sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
    fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    assert_eq!(load_snapshot(&save, &loaded.rules, &lock).unwrap_err().kind, LoadErrorKind::SaveSeqMismatch);

    // 3) phase 枚举非法。
    let _ = patch_text(&slot_path, &format!("\"save_seq\":{}", seq + 3), &format!("\"save_seq\":{}", seq));
    let bytes = patch_text(&slot_path, &format!("\"phase\":\"{}\"", good.snapshot.phase.as_str()), "\"phase\":\"not_a_phase\"");
    let mut m2 = read_json(&manifest_path);
    m2["slots"][&active]["sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
    fs::write(&manifest_path, serde_json::to_vec_pretty(&m2).unwrap()).unwrap();
    assert_eq!(load_snapshot(&save, &loaded.rules, &lock).unwrap_err().kind, LoadErrorKind::InvalidPhase);

    // 恢复健康存档，再追加超过存档 save_seq 的日志尾部。
    save_snapshot(&save, &good.snapshot, &loaded.rules, &lock).unwrap();
    let log_path = save.join(REVIEW_LOG_FILE);
    let mut log = fs::read_to_string(&log_path).unwrap();
    let tail: Vec<EventEntry> = (1..=3).map(|i| EventEntry {
        event_id: format!("evt-tail-{}", i),
        timestamp: "round-99".into(),
        event_type: "WorldAdvanced".into(),
        actor_id: Some("system".into()),
        target_id: None,
        payload: json!({"tail": i}),
        visibility: "public".into(),
        source: "system".into(),
        round_id: 99,
        correlation_id: "tail".into(),
        parent_event_id: None,
        save_seq: seq + i,
    }).collect();
    for e in &tail {
        log.push_str(&serde_json::to_string(e).unwrap());
        log.push('\n');
    }
    fs::write(&log_path, &log).unwrap();
    let (entries, truncated, max_seq) = load_logs_truncated(&save, seq).unwrap();
    assert_eq!(truncated, 3);
    assert_eq!(max_seq, seq + 3);
    assert!(entries.iter().all(|e| e.save_seq <= seq));

    let resumed = run_saved(data, save.clone(), 5, true);
    let trunc = resumed.events.entries.iter()
        .find(|e| e.event_type == "LogTailTruncated").expect("应记 LogTailTruncated");
    assert_eq!(trunc.payload["truncated_lines"], 3);
    assert_eq!(trunc.payload["max_save_seq"], seq + 3);
    assert_eq!(resumed.final_state.treasury, good.snapshot.treasury, "状态重建只读存档");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p6_resolve_cursor_checkpoint_per_action() {
    let root = temp_dir("cursor");
    let save = root.join("save");
    let data = data_dir();
    let report = run_saved(data.clone(), save.clone(), 5, false);
    let loaded = load_data_dir(&data).unwrap();
    let lock = data_version_lock(&data, "W01").unwrap();

    // 每次落盘 save_seq 单调 +1、槽严格轮换，写入次数显著多于每回合阶段数（含游标追加写）。
    for w in report.save_receipts.windows(2) {
        assert_eq!(w[1].save_seq, w[0].save_seq + 1, "每次落盘 save_seq +1");
        assert_ne!(w[1].slot, w[0].slot, "双槽轮换");
    }
    let final_seq = report.save_receipts.last().unwrap().save_seq;
    assert!(final_seq > u64::from(report.final_state.round) * 5, "应包含 resolve 游标追加写盘");
    let stored = load_snapshot(&save, &loaded.rules, &lock).unwrap();
    assert_eq!(stored.snapshot.save_seq, final_seq);
    assert_eq!(stored.manifest.save_seq, final_seq);
    assert!(stored.snapshot.resolve_cursor.is_empty(), "进入 round_end/world_end 后游标清空");
    assert!(fs::read_dir(&save).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".tmp")));
    fs::remove_dir_all(&root).unwrap();
}
