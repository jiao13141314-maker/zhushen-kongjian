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
        serde_json::from_str(include_str!("../../../../../data/season10/誓约之血.json")).unwrap();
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
    seed: u64,
    route: usize,
    dry: bool,
    same_room: bool,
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
        let action = match round {
            "r4" | "r40" | "r46" | "r52" if r02 && !p.same_room => 2,
            "r50" => p.route.max(1),
            "r11" | "r13" | "r16" | "r34" if !who.starts_with("npc_") => 2,
            "r36" if !p.dry => 2,
            "r19" if !who.starts_with("npc_") => 2,
            "r3" | "r48" => 3,
            "r53" if prompt.contains("直升机") && !who.starts_with("npc_") => 3,
            _ => 1,
        };
        let line = match (round, who) {
            ("r44", "npc_大师兄") => "不许出现在任何人耳中的话。",
            ("r4", "R01") => "我去大学。",
            ("r41", "R01") => "跟紧货车。",
            ("r41", "R02") => "水底有东西！",
            ("r47", "R02") => "我先把学生的汇款单拿出来！",
            _ => "",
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
    let source = RoutedAiSource::with_cast(WORLD, move |seat| {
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
    let mut state = start(if plan.seed == 0 { 188 } else { plan.seed });
    let mut log = EventBuilder::default();
    let (mut source, calls) = agents(plan);
    let mut saved: Option<Calls> = None;
    for round in 1..=last {
        state.round = round;
        super::super::step(&mut state, &mut log, &mut source).unwrap();
        if reload == round {
            state = restore(state);
            let next = agents(plan);
            source = next.0;
            saved = Some(next.1);
        }
        super::super::settle(&mut state, &mut log, &mut source).unwrap();
        if state.objectives_impossible || state.alive_character_ids().is_empty() {
            break;
        }
    }
    assert!(!log
        .entries
        .iter()
        .any(|e| e.event_type == "AIRequestCancelled"
            || e.payload["danger_decision"] == true && e.payload["source"] != "role"));
    if let Some(more) = saved {
        calls.lock().unwrap().append(&mut more.lock().unwrap())
    }
    Game { state, log, calls }
}

#[test]
fn city_and_tower_splits_only_share_what_people_say() {
    let g = run(Plan::default(), 47, 0);
    assert!(g.read("r4-R02-danger-0").contains("我去大学"));
    let a = g.read("r41-R01-danger-0");
    let b = g.read("r41-R02-danger-0");
    assert!(a.contains("门卫") && !a.contains("管道尽头") && !a.contains("水底有东西"));
    assert!(b.contains("管道尽头") && !b.contains("门卫正在") && !b.contains("跟紧货车"));
    let a = g.read("r47-R01-danger-0");
    let b = g.read("r47-R02-danger-0");
    assert!(a.contains("银盘") && !a.contains("三十笔学费"));
    assert!(b.contains("三十笔学费") && !b.contains("红背蜘蛛"));
    let hu = g.read("r43-npc_黄亚健-danger-0");
    assert!(hu.contains("年轻人") && !hu.contains("李鸿瑞") && !hu.contains("主神"));
    assert!(!g
        .log
        .entries
        .iter()
        .any(|e| e.payload.to_string().contains("不许出现在任何人耳中")));
    for (seat, text) in g.calls.lock().unwrap().values() {
        if seat.starts_with("npc_") {
            assert!(
                !text.contains("主神空间") && !text.contains("轮回者"),
                "{seat}"
            )
        }
    }
}
#[test]
fn a_saved_split_restarts_without_losing_the_other_room() {
    let first = run(Plan::default(), 56, 0);
    let next = run(Plan::default(), 56, 46);
    assert_eq!(
        first.state.scenario_state["hunt"],
        next.state.scenario_state["hunt"]
    );
    assert_eq!(*first.calls.lock().unwrap(), *next.calls.lock().unwrap());
    assert!(first.shot("count"));
    let props = &next.state.scenario_state["hunt"]["props"];
    assert!(props["charges"].as_i64().is_some_and(|n| n >= 0));
    let n = |key: &str| props[key].as_i64().unwrap_or(0);
    assert_eq!(n("bank_stock") + n("ship_stock"), n("charges"));
    assert_eq!((n("charges") + 9) / 10, n("vials"));
    assert_eq!(n("ending") == 1, n("hits") >= 7);
    assert_eq!(
        n("hits") >= 7,
        next.state.objectives_completed.iter().any(|x| x == "O02")
    )
}
#[test]
fn turning_away_never_extracts_a_living_party() {
    for route in [2, 3] {
        let g = run(
            Plan {
                route,
                ..Plan::default()
            },
            56,
            0,
        );
        assert_eq!(
            g.state.scenario_state["hunt"]["props"]["ending"],
            if route == 2 { 3 } else { 4 }
        );
        assert_eq!(g.shot("dial"), route == 2);
        assert!(g.shot("deluge") && g.state.alive_character_ids().is_empty());
        assert!(!g.state.objectives_completed.iter().any(|x| x == "O02"));
        assert!(g.state.characters.iter().any(|x| x.id == "R03" && x.alive));
    }
}
#[test]
fn no_green_medicine_means_no_fake_distribution_or_next_turn() {
    let mut g = run(Plan::default(), 51, 0);
    g.state.scenario_state["hunt"]["props"]["vials"] = json!(0);
    g.state.round = 52;
    let (mut source, calls) = agents(Plan::default());
    super::super::step(&mut g.state, &mut g.log, &mut source).unwrap();
    super::super::settle(&mut g.state, &mut g.log, &mut source).unwrap();
    assert!(calls.lock().unwrap().is_empty());
    assert!(g.shot("deluge"));
    assert_eq!(g.state.scenario_state["hunt"]["props"]["ending"], 2);
    assert!(g.state.alive_character_ids().is_empty());
}
