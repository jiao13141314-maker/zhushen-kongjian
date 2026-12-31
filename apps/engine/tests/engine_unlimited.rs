//! D-027：世界不再因为回合数到达旧上限而自动结束；只有结算条件成立才收束。

use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::command::{
    default_w01_script, ActionIntent, CallType, ScriptPayload,
};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn act(role: &str, action_id: &str) -> ScriptPayload {
    ScriptPayload::Action(ActionIntent {
        character_id: role.into(),
        action_id: action_id.into(),
        target: None,
        intent_text: format!("{role} {action_id}"),
    })
}

/// 如果超时仍没通关，测试也不无限循环。
struct AbortAfterRound30 { calls: u32 }

impl PlayerCommandSink for AbortAfterRound30 {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == 60 {
            Some(PlayerCommand::AbortWorld { reason: "test watchdog".into() })
        } else { None }
    }
    fn report(&mut self, _outcome: &CommandOutcome) {}
}

#[test]
fn world_continues_past_twelve_rounds_and_clears_by_objective() {
    // 默认 W01 剧本本会在第 4 回合取走对讲机；这里把第 4–12 回合的 take_radio
    // 都改成 wait，直到第 13 回合才允许取。旧逻辑会在第 12 回合强行 round_limit_reached。
    let mut script = default_w01_script();
    for round in 4..=30u32 {
        for role in ["R01", "R02", "R03"] {
            script.insert(round, role, CallType::Action, 0, act(role, "wait"));
        }
        if round >= 13 {
            script.insert(round, "R01", CallType::Action, 0, act("R01", "take_radio"));
        }
    }
    let report = run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed: 5,
            data_dir: data_dir(),
            source: Box::new(script),
            strict: false,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            player_commands: Some(Box::new(AbortAfterRound30 { calls: 0 })),
            ..RunOptions::default()
        },
    ).unwrap();
    assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()), Some("world_cleared"));
    assert!(report.final_state.round > 12, "world must clear past the old 12-round boundary");
}

#[test]
fn round_count_alone_never_ends_a_world() {
    let data = load_data_dir(&data_dir()).unwrap();
    let world = data.worlds.iter().find(|w| w.world_id == "W01").cloned().unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.round = 99;
    assert!(state.decide_world_end().is_none(), "第 99 回合没有达成任何目标，不应因回合数结束");
}
