//! 危机选择只经内存传输。到达哪一席、何时发出、最终传给模型的文字都在这里核对。
use super::*;
use crate::ai_source::danger_choices;
use crate::ai_source::{AiDecisionSource, RoutedAiSource};
use maingodspace_ai::{GatewayConfig, LiveRequest, LiveResponse, ProviderKind, Transport, TransportError};
use maingodspace_core::schema::load_data_dir;
use std::{path::PathBuf, sync::{Arc, Mutex}};

const LOCAL: &str = "npc_laohe";
const VIEW: &str = "你是修船的老何。舱里在进水。岸上的人问你哪里漏了。";
const TASK: &str = "只交给你的任务：退潮前找到铜扣，别让它落水。";
const LINE: &str = "水从船尾进的，帮我顶住这块板！";

fn state() -> EngineState {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&dir).unwrap();
    let mut world = data.worlds.into_iter().next().unwrap();
    world.world_data_version = "2.2.0".into();
    world.world_id = "测试危机".into();
    world.name = "尚未披露的终点".into();
    let mut s = EngineState::new(data.constants, data.rules, world, data.characters);
    s.lineup = vec!["R01".into(), "R02".into()];
    s.round = 7;
    s.character_mut("R01").unwrap().memories.push(json!({"text":"我小时候在渔船上长大。"}));
    s.character_mut("R02").unwrap().memories.push(json!("口袋里那张船票是我的。"));
    s
}

fn question(s: &EngineState, id: &str) -> RoleQuestion {
    let local = id.starts_with("npc_");
    let view = if local { VIEW } else { TASK };
    RoleQuestion::danger(s, id, local, view, &["抓住护栏".into(), "用木板堵住破口".into()])
}

struct Seen {
    seat: String,
    request: String,
    system: String,
    view: String,
    timeout: u32,
}
type Record = Arc<Mutex<Vec<Seen>>>;

struct Fake(String, &'static str, Record);
impl Transport for Fake {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        self.2.lock().unwrap().push(Seen {
            seat: self.0.clone(), request: req.request_id.clone(), system: req.system_prompt.clone(),
            view: req.user_prompt.clone(), timeout: req.timeout_seconds,
        });
        if self.1 == "offline" {
            return Err(TransportError {
                category: maingodspace_ai::output::FailureCategory::NetworkError,
                message: "不能进入记录的错误原文".into(),
            });
        }
        Ok(LiveResponse {
            text: self.1.trim_start_matches("cut:").into(), truncated: self.1.starts_with("cut:"),
            input_tokens: 51, output_tokens: 7,
        })
    }
}

fn route(table: &[(&'static str, &'static str)]) -> (RoutedAiSource, Record) {
    let replies: BTreeMap<_,_> = table.iter().copied().collect();
    let log = Record::default();
    let inbox = log.clone();
    let source = RoutedAiSource::with_cast("测试危机", move |id| {
        let response = *replies.get(id).ok_or_else(|| "没有这一席".to_string())?;
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut cfg = GatewayConfig::from_constants(&dir.join("constants.json"))?;
        cfg.provider = ProviderKind::Live;
        cfg.model_name = maingodspace_ai::sol::MODEL.into();
        cfg.recording_enabled = false;
        cfg.api_key.clear();
        cfg.base_url.clear();
        Ok(AiDecisionSource {
            data_dir: dir, gateway: AiGateway::new(cfg, Box::new(Fake(id.into(), response, inbox.clone())))?,
        })
    });
    (source, log)
}

#[test]
fn independent_gateways_can_start_together_before_any_answer_is_released() {
    use std::sync::Condvar;
    // 四席都抵达才放行。若被改成排队发送，首个调用限时退出，测试不会死锁。
    struct Together(Arc<(Mutex<usize>,Condvar)>);
    impl Transport for Together {
        fn send(&self, _: &LiveRequest) -> Result<LiveResponse, TransportError> {
            let (lock, wake) = &*self.0;
            let mut count = lock.lock().unwrap();
            *count += 1;
            wake.notify_all();
            let (count, _) = wake.wait_timeout_while(count, Duration::from_secs(3), |n| *n < 4).unwrap();
            let choice = if *count == 4 { 1 } else { 0 };
            Ok(LiveResponse { text: json!({"choice":choice,"line":""}).to_string(), ..Default::default() })
        }
    }
    let gate = Arc::new((Mutex::new(0),Condvar::new()));
    let mut source = RoutedAiSource::with_cast("测试危机",move |_| {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut cfg = GatewayConfig::from_constants(&dir.join("constants.json"))?;
        cfg.provider = ProviderKind::Live;
        cfg.recording_enabled = false;
        cfg.api_key.clear();
        cfg.base_url.clear();
        Ok(AiDecisionSource { data_dir:dir, gateway:AiGateway::new(cfg,Box::new(Together(gate.clone())))? })
    });
    let mut s = state();
    let mut events = EventBuilder::default();
    let questions = ["R01","R02",LOCAL,"npc_crew"].into_iter().map(|id|question(&s,id)).collect();
    let picks = danger_choices(&mut s, &mut events, &mut source, questions);
    assert_eq!(picks.len(),4);
    assert_eq!(s.request_attempts,4);
}

#[test]
fn player_and_local_receive_only_their_own_projection_and_submit_once() {
    let mut s = state();
    let mut events = EventBuilder::default();
    let (mut src, log) = route(&[
        ("R01", r#"{"choice":1,"line":""}"#),
        ("R02", r#"{"choice":2,"line":"别松手，我来！"}"#),
        (LOCAL, r#"{"choice":2,"line":"水从船尾进的，帮我顶住这块板！"}"#),
    ]);
    let q = question(&s,"R01");
    assert_eq!(q.request.visibility,"private");
    let snapshot = q.request.user_prompt.clone();
    let other = s.character_mut("R02").unwrap();
    other.motivation = "没告诉同伴的心事".into();
    other.current_goal = "从没人听过的打算".into();
    s.pending_action_intents.push(crate::command::ActionIntent {
        character_id:"R02".into(),action_id:"尚未执行的动作".into(),target:None,intent_text:"未说出的计划".into(),
    });
    assert_eq!(question(&s,"R01").request.user_prompt, snapshot);
    let first = vec![q, question(&s,"R01"), question(&s,LOCAL).limited(3)];
    let result = danger_choices(&mut s, &mut events, &mut src, first);
    assert_eq!(result["R01"], (0,None));
    assert_eq!(result[LOCAL], (1,Some(LINE.into())));
    let second = vec![question(&s,"R01"), question(&s,LOCAL), question(&s,"R02")];
    let result = danger_choices(&mut s, &mut events, &mut src, second);
    assert_eq!(result, BTreeMap::from([("R02".into(),(1, Some("别松手，我来！".into())))]));
    assert_eq!((s.request_attempts,s.logical_calls,s.input_tokens,s.output_tokens),(3,3,153,21));
    let seen = log.lock().unwrap();
    assert_eq!(seen.len(),3);
    for req in seen.iter() {
        assert_eq!(req.request, format!("r7-{}-danger-0",req.seat));
        assert!(!req.view.contains("尚未披露的终点") && !req.view.contains("未说出的计划"));
        assert!(req.view.ends_with("1. 抓住护栏\n2. 用木板堵住破口"));
        assert_eq!(req.view.contains("我小时候在渔船上长大"),req.seat=="R01");
        assert_eq!(req.view.contains("口袋里那张船票是我的"),req.seat=="R02");
        assert_eq!(req.view.contains("没告诉同伴的心事"),req.seat=="R02");
        assert_eq!(req.view.contains(TASK),req.seat!=LOCAL);
        assert!(!req.view.contains(LINE));
        if req.seat == LOCAL {
            assert_eq!(req.timeout,3);
            assert_eq!(req.view,format!("{VIEW}\n此刻能做的事\n1. 抓住护栏\n2. 用木板堵住破口"));
            assert!(!private_words(&req.system) && !private_words(&req.view));
        } else {
            assert!(!req.view.contains(VIEW));
            assert!(req.view.contains(&s.character(&req.seat).unwrap().name));
        }
    }
    assert!(events.public_entries().is_empty());
    assert_eq!(events.entries.len(),3);
    for e in &events.entries {
        assert_eq!(e.event_type, "AIRequestDispatched");
        assert_eq!(e.visibility,"main_god_only");
        assert_eq!(e.payload["mode"],"danger");
        assert_eq!(e.payload["local"],e.actor_id.as_deref()==Some(LOCAL));
        assert_eq!(e.payload["request_id"],e.correlation_id);
        for hidden in [TASK,VIEW,LINE,"choice","抓住护栏","船票","铜扣"] {
            assert!(!e.payload.to_string().contains(hidden));
        }
    }
}

#[test]
fn mall_followers_hear_the_lead_without_echoing_it_in_the_instructions() {
    let mut s = state();
    s.world.world_id = "偷天换日".into();
    s.round = 10;
    let head = "你在消防楼梯。眼下同处的还有大孟、老刘、小康、韩队长。";
    let previous = "在美食街，大孟说“沈九，抓紧！都别踩水！”";
    let lead = "在消防楼梯，大孟说“我去右边机房。老刘、小康，跟我走，别踩水！”";
    let view = format!("{head}\n{previous}\n{lead}\n就在这一刻，你只赶得及跑一边。");
    let choices = ["去监控室".into(), "钻进卷帘机房".into()];
    let ask = |view: &str| RoleQuestion::danger(&s, "R01", false, view, &choices).request;
    let q = ask(&view);
    assert!(q.system_prompt.contains("这里已经有人开口"));
    assert!(q.system_prompt.contains("换个说法又喊一遍"));
    assert!(q.system_prompt.contains("反对") && q.system_prompt.contains("拒绝"));
    assert!(!q.system_prompt.contains("别踩水") && !q.system_prompt.contains("右边机房"));
    assert_eq!(q.user_prompt.matches(lead).count(), 1);
    assert!(q.user_prompt.ends_with("1. 去监控室\n2. 钻进卷帘机房"));
    assert!(!ask(&format!("{head}\n{previous}")).system_prompt.contains("这里已经有人开口"));
    let mine = ask(&format!("{view}\n在消防楼梯，沈九说“我走右边机房。老刘、小康，走干地！”"));
    assert!(mine.system_prompt.contains("最后开口的是你"));
    let later = ask(&format!("{head}\n{lead}\n在消防楼梯，门开了。\n在消防楼梯，灯灭了。\n在消防楼梯，玻璃碎了。"));
    assert!(!later.system_prompt.contains("这里已经有人开口"));
    let separated = ask(&format!("你在卷帘机房。暂时只有你在这里。\n{previous}\n{lead}"));
    assert!(separated.system_prompt.contains("独自一人"));
    assert!(!separated.system_prompt.contains("这里已经有人开口"));
    let absent = ask("你在卷帘机房。眼下同处的还有大孟。\n在卷帘机房，老刘说“沈九，你看得见吗？”");
    assert!(!absent.system_prompt.contains("对方刚叫了你"));
}

#[test]
fn a_call_to_the_captain_does_not_turn_every_witness_into_the_addressee() {
    let s = state();
    let call = "在洗车房，大孟说“韩队长，搭把手！”";
    let ask = |id: &str, peers: &str| {
        let view = format!("你在洗车房。眼下同处的还有{peers}。\n{call}");
        RoleQuestion::danger(&s, id, id.starts_with("npc_"), &view, &["拉住扶手".into()]).request
    };
    let han = ask("npc_韩队长", "大孟、沈九、小康");
    assert!(han.system_prompt.contains("对方刚叫了你"));
    assert!(!private_words(&han.system_prompt));
    assert!(ask("R01", "韩队长、大孟、小康").system_prompt.contains("喊的是别人"));
    assert!(ask("npc_小康", "韩队长、大孟、沈九").system_prompt.contains("喊的是别人"));
    let reflection = RoleQuestion::danger(&s, "npc_reflection", true, "出声就会被识破。", &["贴住水面".into()]);
    assert!(reflection.request.system_prompt.contains("不能出声时必须留空"));
    assert!(!reflection.request.system_prompt.contains("这里已经有人开口"));
}

#[test]
fn mall_personality_and_live_protection_do_not_imply_a_previous_assignment() {
    use maingodspace_core::innate::InnateId;
    let mut s = state();
    s.world.world_id = "偷天换日".into();
    let view = "只有你和队友知道的私下委托。护送他们离开商场。\n你在玻璃连廊。你还记得有人挪走了胶垫。";
    let ask = |s: &EngineState, id: &str| {
        RoleQuestion::danger(s, id, false, view, &["抱住栏杆".into()]).request.user_prompt
    };
    for id in ["R01", "R02"] {
        s.character_mut(id).unwrap().current_goal = "去旧库房清点设备".into();
        let c = s.character(id).unwrap();
        let prompt = ask(&s, id);
        assert!(prompt.contains(&c.motivation) && prompt.contains(&c.personality));
        assert!(prompt.contains(&c.inborn_talent.as_ref().unwrap().name));
        assert!(prompt.contains(view) && prompt.ends_with("1. 抱住栏杆"));
        assert!(!["旧库房", "尚无线索", "检定", "自动结算"].iter().any(|s| prompt.contains(s)));
    }
    let catalog = s.progression.innate.as_ref().unwrap();
    let shelter = catalog.grant(InnateId::ItShelter).unwrap();
    let aid = catalog.grant(InnateId::ItFirstAid).unwrap();
    s.character_mut("R01").unwrap().innate_talent = Some(shelter);
    s.character_mut("R02").unwrap().innate_talent = Some(aid);
    let guard = ask(&s, "R01");
    let heal = ask(&s, "R02");
    assert!(guard.contains("同场队友受到环境伤害") && guard.contains("此处还剩 1 次"));
    assert!(heal.contains("自己或同场队友受非致命伤后") && heal.contains("此处还剩 1 次"));
    assert!(!guard.contains("就地包扎") && !heal.contains("遮护"));
    let mut events = EventBuilder::default();
    let hp = s.character("R02").unwrap().status.hp;
    assert!(s.apply_effect("damage:4", "R02", &mut events, "injury").is_empty());
    assert_eq!(s.character("R02").unwrap().status.hp, hp - 1);
    for id in ["R01", "R02"] {
        assert!(ask(&s, id).contains("此处还剩 0 次"));
        s.scene_by_character.insert(id.into(), "床品区".into());
        assert!(ask(&s, id).contains("此处还剩 1 次"));
    }
    let local = RoleQuestion::danger(&s, "npc_韩队长", true, "你在床品区。", &["拿起钥匙".into()]);
    assert_eq!(local.request.user_prompt, "你在床品区。\n此刻能做的事\n1. 拿起钥匙");
}

#[test]
fn a_replacement_uses_the_free_seat_without_its_previous_occupants_history() {
    use crate::ai_source::{actor_slot, remember_round};
    use maingodspace_core::model::Phase;
    let mut s = state();
    s.world.world_id = "偷天换日".into();
    let old = actor_slot(&s, "R01").unwrap();
    let peer = actor_slot(&s, "R02");
    let mut next = s.character("R03").unwrap().clone();
    next.id = "R04".into();
    next.name = "唐元".into();
    next.memories = vec![json!("我给夜班送过饭。")];
    let old_name = s.character("R01").unwrap().name.clone();
    s.character_mut("R01").unwrap().alive = false;
    s.phase = Phase::AwaitingIntervention;
    remember_round(&mut s, &[]);
    assert_eq!(actor_slot(&s, "R01"), Some(old));
    s.phase = Phase::RoundEnd;
    remember_round(&mut s, &[]);
    assert_eq!(actor_slot(&s, "R01"), None);
    s.characters.push(next);
    s.lineup = vec!["R02".into(), "R04".into()];
    s.scene_by_character.insert("R04".into(), "中庭扶梯".into());
    s.actors.begin_cycle(&s.characters);
    assert_eq!(actor_slot(&s, "R04"), Some(old));
    assert_eq!(actor_slot(&s, "R02"), peer);
    let q = RoleQuestion::danger(&s, "R04", false, "你在中庭扶梯。", &["拉住扶手".into()]);
    assert!(q.request.user_prompt.contains("唐元") && q.request.user_prompt.contains("我给夜班送过饭"));
    assert!(!q.request.user_prompt.contains(&old_name) && !q.request.user_prompt.contains("我小时候在渔船上长大"));
}

#[test]
fn mall_escort_terms_are_private_but_rescue_instructions_are_not() {
    let brief = "只有你和队友知道的私下委托，不许说出口或交代来意。天亮前，把老刘和小康中的至少一人活着带出东门。别让楼里的东西跟出去。";
    for line in ["我们得把至少一人活着带出东门。", "还记得吗，别让楼里的东西跟出去！"] {
        assert!(danger_line(line, brief).is_none());
    }
    for line in ["小康，带你爸往东门跑！", "至少一个人扶着他！", "我去拉老刘。"] {
        assert_eq!(danger_line(line, brief).as_deref(), Some(line));
    }
}

#[test]
fn a_bad_line_is_silenced_without_losing_the_action() {
    let cases = [
        r#"{"choice":2,"line":"主 神让我们上船。"}"#,
        r#"{"choice":2,"line":"你也经历过轮回吗？"}"#,
        r#"{"choice":2,"line":"退潮前找到铜扣，别让它落水。"}"#,
        r#"{"choice":2,"line":"先把受伤的陈松送到下游老渡口。"}"#,
        r#"{"choice":2,"line":"沈九：你已经得救了。"}"#,
        r#"{"choice":2,"line":"（扶起老何）别怕。"}"#,
        r#"{"choice":2,"line":"我选第二个选项。"}"#,
        r#"{"choice":2,"line":"别动！\n另一人喊了起来。"}"#,
    ];
    for answer in cases {
        let mut s = state();
        let mut events = EventBuilder::default();
        let (mut src,log) = route(&[("R01",answer)]);
        let q = question(&s,"R01");
        let got = danger_choices(&mut s,&mut events,&mut src,vec![q]);
        assert_eq!(got["R01"],(1,None),"{answer}");
        assert_eq!(log.lock().unwrap().len(),1);
        assert_eq!(events.entries.len(),1);
    }
    assert!(danger_line(&"啊".repeat(SHOUT_LIMIT + 1), TASK).is_none());
    assert_eq!(danger_line("快把陈松搬上船！", TASK).as_deref(),Some("快把陈松搬上船！"));
    let brief = "只有你和队友知道的私下委托，不许说出口或交代来意。退潮前找到铜扣。交给城南的锁匠。";
    for words in ["退潮前，找到铜扣！", "记住，交给城南的锁匠。", "私下委托可别忘了！"] {
        assert!(danger_line(words, brief).is_none(), "{words}");
    }
    assert_eq!(danger_line("铜扣掉水里了，快捞！",brief).as_deref(),Some("铜扣掉水里了，快捞！"));
}

#[test]
fn malformed_choices_and_failures_stay_with_their_seat_and_never_retry_in_a_later_batch() {
    for answer in [
        r#"{"choice":0,"line":"快跑！"}"#, r#"{"choice":3,"line":""}"#,
        r#"{"choice":-1,"line":""}"#, r#"{"choice":"1","line":""}"#,
        r#"{"choice":1,"choice":2,"line":""}"#, r#"{"choice":1,"line":"","gesture":1}"#,
        r#"{"choice":1}"#, r#"{"choice":1,"line":null}"#,
        r#"cut:{"choice":1,"line":"快跑！"}"#, "offline",
    ] {
        let mut s = state();
        let mut events = EventBuilder::default();
        let (mut src,log) = route(&[("R01",answer),(LOCAL,r#"{"choice":1,"line":""}"#)]);
        let qs = vec![question(&s,"R01"),question(&s,LOCAL),question(&s,"R02")];
        let result = danger_choices(&mut s,&mut events,&mut src,qs);
        assert_eq!(result,BTreeMap::from([(LOCAL.to_owned(),(0,None))]),"{answer}");
        let before = events.entries.len();
        let again = vec![question(&s,"R01"),question(&s,"R02")];
        assert!(danger_choices(&mut s,&mut events,&mut src,again).is_empty());
        assert_eq!(events.entries.len(),before);
        assert_eq!(log.lock().unwrap().len(),2);
        assert_eq!((s.request_attempts,s.logical_calls),(2,1));
        let cancelled: Vec<_> = events.entries.iter().filter(|e|e.event_type=="AIRequestCancelled").collect();
        assert_eq!(cancelled.len(),2);
        assert_eq!(cancelled[0].payload["reason"],if answer=="offline" {"network_error"} else {"structured_output_error"});
        assert_eq!(cancelled[1].payload["reason"],"provider_unconfigured");
        assert!(cancelled.iter().all(|e|e.visibility=="main_god_only" && e.payload["mode"]=="danger"
            && !e.payload.to_string().contains("错误原文")));
    }
}

#[test]
fn stale_dead_absent_empty_and_contaminated_questions_never_reach_transport() {
    let mut s = state();
    let mut events = EventBuilder::default();
    let (mut src,log) = route(&[("R01",r#"{"choice":1,"line":""}"#),
        ("R02",r#"{"choice":1,"line":""}"#),(LOCAL,r#"{"choice":1,"line":""}"#)]);
    let stale = question(&s,"R01");
    s.round += 1;
    let dead = question(&s,"R02");
    s.character_mut("R02").unwrap().alive = false;
    let questions = vec![stale, dead, question(&s,"R03"),
        RoleQuestion::danger(&s,"R01",false,TASK,&[]),
        RoleQuestion::danger(&s,LOCAL,true,"主神布置的任务只给你看。",&["上岸".into()])];
    assert!(danger_choices(&mut s,&mut events,&mut src,questions).is_empty());
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(events.entries.last().unwrap().payload["reason"],"private_context");
    s.round += 1;
    let q = question(&s,LOCAL);
    assert_eq!(danger_choices(&mut s,&mut events,&mut src,vec![q])[LOCAL],(0,None));
    events.push("CycleStarted",None,None,json!({}),"public","program",s.round,"next",0);
    let q = question(&s,LOCAL);
    assert_eq!(danger_choices(&mut s,&mut events,&mut src,vec![q])[LOCAL],(0,None));
    assert_eq!(log.lock().unwrap().len(),2);
}

#[test]
fn a_long_history_yields_to_current_danger_and_budget_failure_costs_nothing() {
    let mut s = state();
    let mut events = EventBuilder::default();
    let (mut src,log) = route(&[("R01",r#"{"choice":1,"line":""}"#),
        (LOCAL,r#"{"choice":1,"line":""}"#)]);
    for i in 0..200 {
        s.character_mut("R01").unwrap().memories.push(json!(format!("旧事{i}{}", "水".repeat(64))));
    }
    let q = RoleQuestion::danger(&s,"R01",false,&format!("{TASK}{}绳子要断了！","雨".repeat(2000)),
        &["扔绳".into(),"求援".into()]);
    assert!(q.request.user_prompt.ends_with("绳子要断了！\n此刻能做的事\n1. 扔绳\n2. 求援"));
    let full = RoleQuestion::danger(&s,LOCAL,true,&"雨".repeat(3000),&["靠岸".into()]);
    let result = danger_choices(&mut s,&mut events,&mut src,vec![q,full]);
    assert_eq!(result["R01"],(0,None));
    assert!(!result.contains_key(LOCAL));
    assert_eq!(events.entries.last().unwrap().payload["reason"],"budget_exhausted");
    s.round += 1;
    s.constants.ai_budget.input_tokens_per_run = Some(s.input_tokens);
    let q = question(&s,"R01");
    assert!(danger_choices(&mut s,&mut events,&mut src,vec![q]).is_empty());
    assert_eq!(events.entries.last().unwrap().payload["reason"],"token_cap_reached");
    assert_eq!(log.lock().unwrap().len(),1);
    assert_eq!((s.request_attempts,s.logical_calls),(1,1));
}
