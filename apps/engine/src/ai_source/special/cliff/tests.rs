//! 仅向内存网关发出模拟席位请求，不依赖任何一期的正式地图或演出。
use super::super::*;
use crate::ai_source::{AiDecisionSource, RoutedAiSource};
use maingodspace_ai::{GatewayConfig, LiveRequest, LiveResponse, ProviderKind, Transport, TransportError};
use std::{path::PathBuf, sync::{Arc, Mutex}};

const ORDER: &str = "调查这座医院，设法让同伴活下去。";
const PHONE: &str = "请破解厉鬼的规则。该梦魇共有两条死亡规则。";
const ALERT: &str = "门外有人在拧把手。";
const OPTS: &[&str] = &["守在床边", "去门口扶人"];

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn state() -> EngineState {
    let data = maingodspace_core::schema::load_data_dir(&data_dir()).unwrap();
    let mut world = data.worlds.into_iter().next().unwrap();
    world.world_id = "长夜有崖".into();
    world.world_data_version = "2.2.2".into();
    world.world_rules = vec![ORDER.into()];
    world.description = "未公开的作者说明".into();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.round = 3;
    state.lineup = vec!["R01".into(), "R02".into()];
    state
}

fn ask(state: &EngineState, seat: &str, view: &str) -> RoleQuestion {
    let options: Vec<_> = OPTS.iter().map(|s| s.to_string()).collect();
    RoleQuestion::danger(state, seat, seat.starts_with("npc_"), view, &options)
}

type Log = Arc<Mutex<BTreeMap<String, (String, String)>>>;
struct MemoryGateway(String, Log);
impl Transport for MemoryGateway {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        let prompts = (req.system_prompt.clone(), req.user_prompt.clone());
        assert!(self.1.lock().unwrap().insert(req.request_id.clone(), prompts).is_none());
        Ok(LiveResponse { text: self.0.clone(), ..Default::default() })
    }
}

fn gateway(answers: &[(&str, usize, &str)]) -> (RoutedAiSource, Log) {
    let replies: BTreeMap<_, _> = answers.iter().map(|&(id, choice, line)|
        (id.to_owned(), json!({"choice":choice, "line":line}).to_string())).collect();
    let sent = Log::default();
    let log = sent.clone();
    let source = RoutedAiSource::with_cast("长夜有崖", move |id| {
        let dir = data_dir();
        let mut cfg = GatewayConfig::from_constants(&dir.join("constants.json"))?;
        cfg.provider = ProviderKind::Live;
        cfg.recording_enabled = false;
        cfg.api_key.clear();
        cfg.base_url.clear();
        let reply = replies.get(id).ok_or_else(|| format!("未预期的席位 {id}"))?;
        let gateway = AiGateway::new(cfg, Box::new(MemoryGateway(reply.clone(), log.clone())))?;
        Ok(AiDecisionSource { data_dir: dir, gateway })
    });
    (source, sent)
}

#[test]
fn action_only_keeps_the_choice_and_no_line_even_when_the_gateway_speaks() {
    let mut s = state();
    let mut events = EventBuilder::default();
    let (mut src, log) = gateway(&[
        ("R01", 2, "我来扶他！"), ("npc_王鹭", 1, "我留在这儿。"),
        ("npc_李拓", 2, "过来，我扶你。"),
    ]);
    let view = format!("你在病房。眼下同处的还有张宇。\n就在这一刻，【只做动作】{ALERT}");
    let questions = ["R01", "npc_王鹭"].map(|seat| ask(&s, seat, &view));
    let choices = danger_choices(&mut s, &mut events, &mut src, questions.into());
    assert_eq!(choices["R01"], (1, None));
    assert_eq!(choices["npc_王鹭"], (0, None));
    let open = ask(&s, "npc_李拓", ALERT);
    let reply = danger_choices(&mut s, &mut events, &mut src, vec![open]);
    assert_eq!(reply["npc_李拓"], (1, Some("过来，我扶你。".into())));
    let again = ask(&s, "R01", ALERT);
    assert!(danger_choices(&mut s, &mut events, &mut src, vec![again]).is_empty());
    assert_eq!((s.request_attempts, s.logical_calls), (3, 3));
    let sent = log.lock().unwrap();
    assert_eq!(sent.len(), 3);
    for (rid, (sys, user)) in sent.iter() {
        assert_eq!(sys.contains("line 必须为空"), !rid.contains("李拓"));
        assert!(user.contains(ALERT) && user.contains("2. 去门口扶人"));
        assert!(!sys.contains("【只做动作】") && !user.contains("【只做动作】"));
    }
    assert!(!events.review_jsonl().contains("我来扶他"));
}
