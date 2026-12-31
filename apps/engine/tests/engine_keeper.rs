//! D-027：受约束 AI-KP 的 beat 候选、校验、拒绝兜底与回合集成。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::{
    default_w01_script, DecisionSource, FixtureDecisionSource,
};
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::keeper::{
    apply_choice, context_for, KeeperChoice, KeeperContext,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};
use serde_json::json;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn state_with_two_beats() -> EngineState {
    let data = load_data_dir(&data_dir()).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, data.worlds[0].clone(), data.characters);
    state.keeper_catalog = serde_json::from_value(json!({
        "schema_version": 1,
        "keeper_version": "test",
        "worlds": {"W01": {"beats": [
            {
                "beat_id": "K1", "title": "风暴前",
                "trigger": ["round_gte:1"],
                "instruction": "只写黑潮与坏天气，不造假线索",
                "fallback_narration": "黑潮拍在礁石上。"
            },
            {
                "beat_id": "K2", "title": "余波",
                "trigger": ["keeper_beat:K1"],
                "instruction": "只写 K1 之后的余波",
                "fallback_narration": "潮声退下去了。"
            }
        ]}}
    })).unwrap();
    state.round = 1;
    state
}

#[test]
fn keeper_only_sees_available_beats_and_invalid_choice_falls_back() {
    let mut state = state_with_two_beats();
    let ctx = context_for(&state).expect("K1 available");
    assert_eq!(ctx.candidates.len(), 1);
    assert_eq!(ctx.candidates[0].beat_id, "K1");
    let mut events = EventBuilder::default();
    // fixture source 不启用 KP 时返回 None：不触发、不写拒绝、不消耗 beat。
    assert!(!apply_choice(&mut state, &mut events, &ctx, Ok(None), "r1-keeper"));
    assert!(state.keeper_fired.is_empty());
    assert!(events.entries.is_empty());
    assert!(apply_choice(
        &mut state, &mut events, &ctx,
        Ok(Some(KeeperChoice {
            beat_id: "K1".into(), narration: "风里有盐味。".into(),
            input_tokens: 11, output_tokens: 7,
        })),
        "r1-keeper",
    ));
    assert!(state.keeper_fired.contains(&"K1".into()));
    assert!(maingodspace_engine::keeper::condition_holds(&state, "keeper_beat:K1"));
    assert_eq!(state.input_tokens, 11);
    assert!(events.entries.iter().any(|e| e.event_type == "KeeperBeatPlayed"
        && e.payload["narration"] == "风里有盐味。" && e.payload["source"] == "ai"));

    let ctx2 = context_for(&state).expect("K2 unlocks by keeper_beat:K1");
    assert_eq!(ctx2.candidates.iter().map(|c| c.beat_id.as_str()).collect::<Vec<_>>(), vec!["K2"]);
    assert!(apply_choice(
        &mut state, &mut events, &ctx2,
        Ok(Some(KeeperChoice { beat_id: "NOT_IN_CANDIDATES".into(), narration: "自由发挥".into(), ..Default::default() })),
        "r1-keeper",
    ));
    assert!(events.entries.iter().any(|e| e.event_type == "KeeperBeatRejected"));
    let played = events.entries.iter().rev().find(|e| e.event_type == "KeeperBeatPlayed").unwrap();
    assert_eq!(played.payload["beat_id"], "K2");
    assert_eq!(played.payload["narration"], "潮声退下去了。");
    assert_eq!(played.payload["source"], "script_fallback");
    assert!(context_for(&state).is_none(), "已播出的 beat 不再候选");
}

struct KeeperFixture {
    inner: FixtureDecisionSource,
}

impl DecisionSource for KeeperFixture {
    fn decide(
        &mut self,
        ctx: &maingodspace_engine::command::RoleContext<'_>,
    ) -> Result<maingodspace_engine::command::ScriptPayload, String> {
        self.inner.decide(ctx)
    }
    fn decide_keeper(&mut self, ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        self.inner.decide_keeper(ctx)
    }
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
fn keeper_stage_runs_before_broadcast_and_ai_choice_is_logged() {
    let root = std::env::temp_dir().join(format!("mgs_keeper_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let data = root.join("data");
    copy_dir(&data_dir(), &data);
    fs::write(data.join("keeper.json"), serde_json::to_string(&json!({
        "schema_version": 1, "keeper_version": "test",
        "worlds": {"W01": {"beats": [{
            "beat_id": "W01_BREATH", "title": "风暴前",
            "trigger": ["round_gte:1"],
            "instruction": "只描写黑潮和断门",
            "fallback_narration": "黑潮拍在礁石上。"
        }]}}
    })).unwrap()).unwrap();

    let mut source = default_w01_script();
    source.insert_keeper(1, KeeperChoice {
        beat_id: "W01_BREATH".into(),
        narration: "风从断门的缝里灌进来。".into(),
        ..Default::default()
    });
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(), seed: 5, data_dir: data,
            source: Box::new(KeeperFixture { inner: source }),
            strict: false, clock: Arc::new(VirtualClock::new()),
        },
        RunOptions::default(),
    ).unwrap();
    assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"));
    let keeper_events: Vec<_> = report.events.entries.iter()
        .filter(|e| e.event_type == "KeeperBeatPlayed").collect();
    assert_eq!(keeper_events.len(), 1, "each beat fires once");
    assert_eq!(keeper_events[0].payload["narration"], "风从断门的缝里灌进来。");
    assert_eq!(keeper_events[0].payload["source"], "ai");
    assert!(!report.events.entries.iter().any(|e| e.event_type == "KeeperBeatRejected"));
    let _ = fs::remove_dir_all(root);
}
