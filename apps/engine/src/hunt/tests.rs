//! 整局用内存中的独立角色网关，不连服务器。记录真实发出的视角与菜单，
//! 测试结果来自正式的裁定、死亡结算与存档格式。
use super::*;
use crate::ai_source::{AiDecisionSource, RoutedAiSource};
use maingodspace_ai::{
    gateway::AiGateway, GatewayConfig, LiveRequest, LiveResponse, ProviderKind, Transport,
    TransportError,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}
fn start(seed: u64) -> EngineState {
    let data = maingodspace_core::schema::load_data_dir(&data_dir()).unwrap();
    let world =
        serde_json::from_str(include_str!("../../../../data/season09/偷天换日.json")).unwrap();
    let mut s = EngineState::new(data.constants, data.rules, world, data.characters);
    s.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    s.seed = seed;
    assert!(active(&s));
    s
}
fn restore(s: EngineState) -> EngineState {
    let bytes = serde_json::to_vec(&s.to_snapshot()).unwrap();
    EngineState::from_snapshot(
        &serde_json::from_slice(&bytes).unwrap(),
        s.constants,
        s.rules,
        s.world,
    )
    .unwrap()
}
type Calls = Arc<Mutex<BTreeMap<String, (String, String)>>>;
#[derive(Clone, Copy, Default)]
struct Plan {
    pipe: bool,
    shoes: bool,
    stomp: bool,
    wet_rope: bool,
    run: bool,
    swap: bool,
    rope_cut: bool,
    leave: bool,
}
struct Actor {
    seat: String,
    plan: Plan,
    calls: Calls,
}
impl Transport for Actor {
    fn send(&self, request: &LiveRequest) -> Result<LiveResponse, TransportError> {
        let prompt = request.user_prompt.as_str();
        let p = self.plan;
        let who = self.seat.as_str();
        let round = request.request_id.split('-').next().unwrap();
        let r02 = who == "R02";
        let (action, line) = match (round, who) {
            ("r2", _) => (2, ""),
            ("r4", _) if prompt.contains("握住老刘的手腕") => (2, ""),
            ("r4", _) => (3, ""),
            ("r6", "npc_韩队长") => (2, "你别再往前了。"),
            ("r7", "npc_reflection") => (if p.pipe { 3 } else { 1 }, "不准出声的测试句"),
            ("r8", _) if prompt.contains("倒开洗地机") => (2, ""),
            ("r8", _) => (1, ""),
            ("r10", _) => (if r02 ^ p.swap { 2 } else { 1 }, ""),
            ("r11", _) if prompt.contains("拿起通话器") => (2, "我这边看见白鞋了。"),
            ("r11", _) => (2, "我关水泵。"),
            ("r13", "npc_老刘") => (1, "先拉我儿子！"),
            ("r13", _) if prompt.contains("一手抱栏杆") => (2, ""),
            ("r13", _) => (2, ""),
            ("r15", "npc_韩队长") => (3, ""),
            ("r15", _) => (1, ""),
            ("r17", "npc_小康") => (2, ""),
            ("r17", _) => (3, ""),
            ("r18", "npc_reflection") => (if p.shoes { 1 } else { 3 }, ""),
            ("r19", _) if prompt.contains("用扳手砸凹") => (3, ""),
            ("r19", _) => (if p.stomp { 2 } else { 1 }, ""),
            ("r21", _) => (1, ""),
            ("r23", "npc_韩队长") => (1, "跟我来！"),
            ("r23", _) => (3, ""),
            ("r24", "npc_reflection") => (if p.wet_rope { 2 } else { 1 }, ""),
            ("r25", _) if prompt.contains("把撬棍插进导轨") => {
                (if p.rope_cut { 3 } else { 1 }, "")
            }
            ("r25", _) => (3, ""),
            ("r26", _) => (
                if p.run {
                    1
                } else if p.leave {
                    3
                } else {
                    2
                },
                "",
            ),
            _ => (1, ""),
        };
        let previous = self.calls.lock().unwrap().insert(
            request.request_id.clone(),
            (self.seat.clone(), prompt.into()),
        );
        assert!(previous.is_none());
        Ok(LiveResponse {
            text: json!({"choice":action,"line":line}).to_string(),
            truncated: false,
            input_tokens: 71,
            output_tokens: 10,
        })
    }
}
fn agents(plan: Plan) -> (RoutedAiSource, Calls) {
    let log = Calls::default();
    let calls = log.clone();
    let source = RoutedAiSource::with_cast(MALL, move |seat| {
        let dir = data_dir();
        let mut g = GatewayConfig::from_constants(&dir.join("constants.json"))?;
        g.provider = ProviderKind::Live;
        g.model_name = maingodspace_ai::sol::MODEL.into();
        g.recording_enabled = false;
        g.api_key.clear();
        g.base_url.clear();
        Ok(AiDecisionSource {
            data_dir: dir,
            gateway: AiGateway::new(
                g,
                Box::new(Actor {
                    seat: seat.into(),
                    plan,
                    calls: calls.clone(),
                }),
            )?,
        })
    });
    (source, log)
}

struct Game {
    state: EngineState,
    log: EventBuilder,
    calls: Calls,
}
impl Game {
    fn shot(&self, kind: &str) -> bool {
        self.log
            .entries
            .iter()
            .any(|e| e.payload["hunt"]["motion"] == kind)
    }
    fn read(&self, id: &str) -> String {
        self.calls
            .lock()
            .unwrap()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .1
            .clone()
    }
}

fn run(plan: Plan, last: u32, reload: u32) -> Game {
    let mut state = start(123);
    let mut log = EventBuilder::default();
    let (mut source, calls) = agents(plan);
    for round in 1..=last {
        state.round = round;
        step(&mut state, &mut log, &mut source).unwrap();
        if reload == round {
            state = restore(state);
            source = agents(plan).0;
        }
        settle(&mut state, &mut log, &mut source).unwrap();
        if state.objectives_impossible || state.alive_character_ids().is_empty() {
            break;
        }
    }
    assert!(!log
        .entries
        .iter()
        .any(|e| e.event_type == "AIRequestCancelled"
            || e.payload["danger_decision"] == true && e.payload["source"] != "role"));
    Game { state, log, calls }
}

#[test]
fn mall_private_information_uses_only_the_actual_room() {
    for swap in [false, true] {
        let g = run(
            Plan {
                swap,
                ..Plan::default()
            },
            15,
            0,
        );
        let tv = g.read(if swap {
            "r11-R02-danger-0"
        } else {
            "r11-R01-danger-0"
        });
        let pump = g.read(if swap {
            "r11-R01-danger-0"
        } else {
            "r11-R02-danger-0"
        });
        assert!(tv.contains("扯掉连廊口的防滑垫") && !tv.contains("手轮藏在机柜后面"));
        assert!(pump.contains("手轮藏在机柜后面") && !pump.contains("扯掉连廊口的防滑垫"));
        assert!(!pump.contains("我这边看见白鞋了"));
        assert!(!g.read("r13-npc_老刘-danger-0").contains("我关水泵"));
        assert!(g.shot("neck") && g.shot("reverse") && g.shot("bridge_pull"));
        let order = g.state.world.world_rules.first().unwrap();
        for (who, view) in g.calls.lock().unwrap().values() {
            assert_eq!(view.contains(order), !who.starts_with("npc_"));
            if who == "npc_reflection" {
                assert!(!view.contains("沈九") && !view.contains("大孟"));
            }
        }
        assert!(!g.log.entries.iter().any(
            |e| e.visibility == "public" && e.payload.to_string().contains("不准出声的测试句")
        ));
    }
}
#[test]
fn a_stolen_tow_line_changes_the_ending() {
    let plan = Plan {
        wet_rope: true,
        run: true,
        ..Plan::default()
    };
    let escaped = run(plan, 27, 0);
    assert!(
        escaped.shot("rope_hand")
            && escaped.shot("outside_ghost")
            && escaped.state.objectives_impossible
    );
    let tail = escaped.state.scenario_state["hunt"]["props"]["tail"]
        .as_str()
        .unwrap();
    assert!(escaped
        .read(&format!("r26-{tail}-danger-0"))
        .contains("暂时只有你在这里"));
    let cut = run(
        Plan {
            rope_cut: true,
            ..plan
        },
        27,
        0,
    );
    assert!(cut.shot("sever") && !cut.shot("outside_ghost") && cut.shot("breakfast"));
    let held = run(
        Plan {
            run: false,
            leave: true,
            ..plan
        },
        27,
        0,
    );
    assert!(held.shot("stay") && held.shot("hem") && !held.shot("breath"));
}
#[test]
fn victim_and_attacker_do_not_share_the_same_fate() {
    let h = run(
        Plan {
            pipe: true,
            ..Plan::default()
        },
        8,
        0,
    );
    assert!(h.shot("hose_grip") && h.shot("still"));
    let props = &h.state.scenario_state["hunt"]["props"];
    let alive = h.state.alive_character_ids();
    assert_eq!(alive.len(), 1);
    assert_eq!(props["first_target"], alive[0]);
    let g = run(
        Plan {
            shoes: true,
            ..Plan::default()
        },
        19,
        0,
    );
    assert!(g.shot("lace") && g.shot("consume") && g.shot("still"));
    let saved = run(
        Plan {
            shoes: true,
            stomp: true,
            ..Plan::default()
        },
        19,
        0,
    );
    assert!(saved.shot("retreat") && !saved.shot("consume"));
}
#[test]
fn restoring_between_impact_and_settlement_does_not_reroll_the_ghost() {
    let p = Plan {
        shoes: true,
        ..Plan::default()
    };
    let ref_run = run(p, 27, 0);
    for checkpoint in [10, 13, 18, 19, 25] {
        let restored = run(p, 27, checkpoint);
        assert_eq!(
            restored.state.scenario_state["hunt"],
            ref_run.state.scenario_state["hunt"]
        );
        let shots = |g: &Game| {
            g.log
                .entries
                .iter()
                .filter(|e| e.payload["hunt"].is_object())
                .map(|e| e.payload.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(shots(&ref_run), shots(&restored));
    }
}
#[test]
fn crisis_calls_keep_the_name_and_the_intent() {
    let heard = vec!["在桥上，沈九说“韩队长，拉我！我去监控室。小康，往前爬！”".to_string()];
    let names = ["小康", "韩队长", "老刘"].map(str::to_string);
    for good in [
        "小康！",
        "老刘，拉我！",
        "我去监控室救人！",
        "我去监控室才怪！",
        "韩队长，拉我？",
    ] {
        assert_eq!(clear_call(good, Some(&heard), &names), good)
    }
    assert_eq!(
        clear_call("小康，快往前爬！老刘，松手！", Some(&heard), &names),
        "老刘，松手！"
    );
}

#[test]
fn no_way_home_before_a_verdict() {
    use crate::player_intervention::{
        apply_player_command, project_ui, CommandStatus, PlayerCommand,
    };
    use crate::progression::{apply_progression_command, ProgressionCommand};
    let g = run(Plan::default(), 10, 0);
    let mut s = restore(g.state);
    let mut log = g.log;
    let before = (
        s.interventions_used,
        s.treasury.run_available,
        s.treasury.vault_balance,
        s.lineup.clone(),
    );
    assert!(s
        .set_lineup(vec!["R02".to_string(), "R03".to_string()])
        .is_err());
    let verdict = apply_player_command(
        &mut s,
        &mut log,
        &PlayerCommand::AbortWorld {
            reason: "回大厅".into(),
        },
        "test",
    );
    assert_eq!(verdict.status, CommandStatus::Rejected);
    assert!(!s.player_aborted && s.world_ended.is_none());
    assert!(!project_ui(&s, &log)
        .intervention_entries
        .iter()
        .any(|e| e.kind == "abort_world"));
    let out = apply_progression_command(
        &mut s,
        &mut log,
        &ProgressionCommand::SelectWorld {
            world_id: MALL.into(),
            participant_ids: None,
        },
        "test",
    );
    assert!(!out.accepted);
    assert_eq!(
        before,
        (
            s.interventions_used,
            s.treasury.run_available,
            s.treasury.vault_balance,
            s.lineup.clone()
        )
    );
}

#[test]
fn a_failed_objective_ends_every_active_life_once_only() {
    use crate::progression::compute_settlement;
    let g = run(
        Plan {
            wet_rope: true,
            run: true,
            ..Plan::default()
        },
        27,
        27,
    );
    let mut s = restore(g.state);
    let mut events = g.log;
    assert!(s.objectives_impossible && s.alive_character_ids().is_empty());
    assert!(s.character("R03").unwrap().alive);
    let mut source = agents(Plan::default()).0;
    settle(&mut s, &mut events, &mut source).unwrap();
    assert!(s.pending_prompts.is_empty());
    assert_eq!(s.deaths_this_world, 2);
    assert_eq!(
        events
            .entries
            .iter()
            .filter(|e| e.event_type == "CharacterDied")
            .count(),
        2
    );
    assert_eq!(
        events
            .entries
            .iter()
            .filter(|e| e.payload["hunt"]["motion"] == "shutter")
            .count(),
        1
    );
    for who in ["R01", "R02"] {
        assert!(s.scenario_state["hunt"]["memories"][who].is_null());
        assert!(s.scenario_state["hunt"]["anchors"][who].is_null());
    }
    for who in ["老刘", "小康", "韩队长"] {
        let seen = s.scenario_state["hunt"]["memories"][who].to_string();
        assert!(!seen.contains("主神") && !seen.contains("轮回者") && !seen.contains("任务失败"));
    }
    s.lock_world_end();
    assert_eq!(s.world_ended.as_ref().unwrap().reason, "all_dead");
    assert_eq!(compute_settlement(&s).amount, 0);
}
