//! 仅用内存事件和模拟传输检查说话人、听众和已证实的上下文。
mod sealed;
mod followup;

use super::*;
use crate::events::EventBuilder;
use maingodspace_core::{model::Phase, schema::load_data_dir};
use serde_json::json;

use maingodspace_ai::{LiveRequest, LiveResponse, ProviderKind, Transport, TransportError};

const ROOM: &str = "寄件柜台";
const OTHER: &str = "仓库";
const BRIEF: &str = "不要让人提前知道红雨衣的去向";
const QUESTION: &str = "这份快件有点沉。你要我搭把手吗？";
const DIRECT: &str = "大孟，柜台那边光线太暗了。你看见签收的人长什么样了吗？";
const ASK: &str = "周师傅，我一直在家等着。你把我的快件交给谁了？";
const ANSWER: &str = "楼下有个小伙子说他跟你住一块儿，我就让他签了。";

struct Fixed(Value);
impl Transport for Fixed {
    fn send(&self, _: &LiveRequest) -> Result<LiveResponse, TransportError> {
        Ok(LiveResponse {text:self.0.to_string(), ..Default::default()})
    }
}

fn room() -> EngineState {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&path).unwrap();
    let mut world = data.worlds.into_iter().next().unwrap();
    world.world_id = "测试站".into();
    world.world_data_version = "2.1.0".into();
    world.name = "测试站".into();
    world.starting_scene_id = ROOM.into();
    for o in &mut world.objectives { o.description = BRIEF.into(); o.hidden = false; }
    let mut desk = world.scenes.remove(0);
    desk.name = ROOM.into();
    desk.scene_id = ROOM.into();
    desk.description = "你陪朋友来取包裹。周师傅是这里的快递员。".into();
    desk.visible_information = vec!["签收单在桌上，墨水还没干。".into()];
    desk.facts.clear();
    desk.legal_actions.retain(|a| matches!(a.action_id.as_str(), "observe" | "wait"));
    let mut store = desk.clone();
    store.scene_id = OTHER.into();
    store.name = OTHER.into();
    world.scenes = vec![desk, store];
    let mut s = EngineState::new(data.constants, data.rules, world, data.characters);
    let script = crate::keeper::KeeperWorld { ensemble:true, assignment:BRIEF.into(), ..Default::default() };
    s.keeper_catalog.worlds.insert(s.world.world_id.clone(),script);
    s.lineup = ["R01","R02","R03"].map(str::to_owned).to_vec();
    s.round = 3;
    s.phase = Phase::Communication;
    s
}

fn stub(out: Value) -> AiDecisionSource {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut cfg = GatewayConfig::from_constants(&dir.join("constants.json")).unwrap();
    cfg.provider = ProviderKind::Live;
    cfg.recording_enabled = false;
    cfg.api_key.clear();
    cfg.base_url.clear();
    AiDecisionSource { data_dir:dir, gateway:AiGateway::new(cfg,Box::new(Fixed(out))).unwrap() }
}

fn view(s:&EngineState, log:&EventBuilder, who:&str, stage:CallType) -> String {
    let ctx = RoleContext::from_events(s,who,stage,0,&log.entries);
    let req = stub(Value::Null).build_request(&ctx).unwrap().0;
    let cost = maingodspace_ai::estimate_tokens(&req.system_prompt)+maingodspace_ai::estimate_tokens(&req.user_prompt);
    assert!(cost <= s.constants.context.input_token_limit);
    assert!(!req.user_prompt.contains(BRIEF));
    req.user_prompt
}

fn speak(s:&EngineState, log:&EventBuilder, who:&str, text:&str, to:Option<&str>) -> ScriptPayload {
    let channel = if to.is_some() { "private" } else { "public" };
    let mut src = stub(json!({"communication":{"channel":channel,"target_id":to,"body":text},"action":null}));
    let ctx = RoleContext::from_events(s,who,CallType::Communication,0,&log.entries);
    src.decide(&ctx).unwrap()
}

fn clerk(log:&mut EventBuilder, location:&str, to:&str, words:&str, parent:Option<String>) {
    let mut p = json!({"npc_name":"周师傅","npc_to":to,"npc_line":words,"scene_id":location,
        "narration":format!("周师傅放下手里的笔。\n周师傅：“{words}”")});
    if parent.is_some() { p["story_turn"] = json!("answer"); }
    log.push("KeeperBeatPlayed",Some("keeper"),None,p,"public","program",3,"desk",0);
    log.entries.last_mut().unwrap().parent_event_id = parent;
}

#[test]
fn explicit_listener_changes_the_reply_but_never_exposes_the_brief_or_next_step() {
    let s = room();
    let mut log = EventBuilder::default();
    clerk(&mut log,ROOM,"老方",QUESTION,None);
    let heard = view(&s,&log,"R02",CallType::Communication);
    assert!(heard.contains("周师傅在问老方") && heard.contains("等老方开口"));
    assert_eq!(heard.matches(QUESTION).count(),1);
    assert!(!heard.contains("按本轮分工") && !heard.contains("手边有别人没提过"));
    assert!(matches!(speak(&s,&log,"R02","不用，我自己拿得动。",None),ScriptPayload::Skip));
    // 旁听时仍能私下提醒自己的同伴，不能代收件人公开作答。
    assert!(matches!(speak(&s,&log,"R02","沈九，你的收件单还在我口袋里。",Some("R01")),
        ScriptPayload::Communication(c) if c.target_id.as_deref() == Some("R01")));
    log.entries[0].payload["npc_to"] = json!("大孟");
    let mine = view(&s,&log,"R02",CallType::Communication);
    assert_ne!(heard,mine);
    assert!(mine.contains("周师傅在问你"));
    assert!(matches!(speak(&s,&log,"R02","不用，我自己拿得动。",None),ScriptPayload::Communication(_)));
    for stage in [CallType::Action,CallType::PrivateReply] {
        let p = view(&s,&log,"R02",stage);
        assert!(p.contains("周师傅对大孟说") && !p.contains("分工建议"));
    }
}

#[test]
fn a_public_question_waits_for_its_witness_and_only_the_room_hears_the_answer() {
    let mut s = room();
    let mut log = EventBuilder::default();
    s.scene_by_character.insert("R03".into(),OTHER.into());
    clerk(&mut log,ROOM,"","你那件快递已经有人签收了。",None);
    crate::events::public_words(&s,&mut log,"R01",ASK,"ask");
    let q = log.entries.last().unwrap().event_id.clone();
    let before = view(&s,&log,"R02",CallType::Communication);
    assert!(before.contains("沈九在问周师傅") && before.contains(ASK) && !before.contains(ANSWER));
    assert!(matches!(speak(&s,&log,"R02","昨天来寄东西的人也穿了件蓝衣服。",None),ScriptPayload::Skip));
    clerk(&mut log,OTHER,"","别处的回话与这里无关。",Some(q.clone()));
    assert_eq!(view(&s,&log,"R02",CallType::Communication),before);
    let remote = view(&s,&log,"R03",CallType::Communication);
    assert!(!remote.contains(ASK) && !remote.contains("刚回答了沈九"));
    clerk(&mut log,ROOM,"",ANSWER,Some(q));
    let after = view(&s,&log,"R02",CallType::Communication);
    assert!(after.contains("周师傅刚回答了沈九"));
    assert!(after.find(ASK).unwrap() < after.find(ANSWER).unwrap());
    assert_eq!(after.matches(ANSWER).count(),1);
    assert!(!view(&s,&log,"R03",CallType::Communication).contains(ANSWER));
    assert!(matches!(speak(&s,&log,"R02","周师傅，跟他合租的人是我。我今天一直在厂里，哪有空来拿快递？",None),
        ScriptPayload::Communication(_)));
}

#[test]
fn a_name_then_a_reason_then_a_question_stay_together_across_rounds() {
    let mut s = room();
    let mut log = EventBuilder::default();
    crate::events::public_words(&s,&mut log,"R01",DIRECT,"question");
    let mine = view(&s,&log,"R02",CallType::Communication);
    assert_eq!(mine.matches(DIRECT).count(),1);
    assert!(mine.contains("这轮沈九公开点名问你"));
    let other = view(&s,&log,"R03",CallType::Communication);
    assert!(other.contains("等大孟开口") && !other.contains("公开点名问你"));
    let mut split = EventBuilder::default();
    crate::events::public_words(&s,&mut split,"R01","大孟，柜台太暗了。阿岚，你带手电了吗？","changed");
    assert!(!view(&s,&split,"R02",CallType::Communication).contains("点名问你"));
    let last = view(&s,&split,"R03",CallType::Communication);
    assert!(last.contains("沈九公开点名问你「阿岚，你带手电了吗？」"));
    assert_eq!(last.matches("你带手电了吗").count(),1);
    s.round += 1;
    assert!(view(&s,&log,"R02",CallType::Communication).contains("上轮沈九公开点名问你"));
    s.round -= 1;
    crate::events::public_words(&s,&mut log,"R02","沈九，我只看见他的背影。","reply");
    s.round += 1;
    assert!(!view(&s,&log,"R02",CallType::Communication).contains("上轮沈九公开点名问你"));
}

#[test]
fn a_long_description_cannot_swallow_the_question_or_duplicate_the_answer() {
    let s = room();
    let mut log = EventBuilder::default();
    clerk(&mut log,ROOM,"大孟",QUESTION,None);
    let p = &mut log.entries[0].payload;
    p["narration"] = json!(format!("{}\n周师傅：“{QUESTION}”","货架上的纸箱又落了一只。".repeat(23)));
    let text = view(&s,&log,"R02",CallType::Communication);
    assert_eq!(text.matches(QUESTION).count(),1);
    assert!(text.contains("周师傅对大孟说"));
    log.entries[0].payload["npc_line"] = json!("预排但没有说出口的追问");
    log.entries[0].payload["npc_to"] = json!("没有出场的人");
    let text = view(&s,&log,"R02",CallType::Communication);
    assert!(!text.contains("没有出场的人") && !text.contains("预排但没有说出口的追问"));
}

#[test]
fn a_bystander_waits_for_a_newly_introduced_witness_and_hears_the_actual_response() {
    let s = room();
    let mut log = EventBuilder::default();
    // 现场说明已经介绍过快递员，不要求他先开口，也不能查剧本里的待答名单。
    let question = "周师傅，这里太暗了。刚才您是怎么认出这个人的？";
    crate::events::public_words(&s,&mut log,"R01",question,"request");
    let before = view(&s,&log,"R02",CallType::Communication);
    assert!(before.contains("沈九在问周师傅") && before.contains("等周师傅开口"));
    assert!(matches!(speak(&s,&log,"R02","我没看见。",None),ScriptPayload::Skip));
    let q = log.entries.last().unwrap().event_id.clone();
    clerk(&mut log,ROOM,"沈九","没看清脸。我看他拿着你的取件码，就让他签了。",Some(q));
    let after = view(&s,&log,"R02",CallType::Communication);
    assert!(after.contains("周师傅刚回答了沈九") && !after.contains("等周师傅开口"));
    assert!(after.find(question).unwrap() < after.find("没看清脸").unwrap());
}

#[test]
fn a_departed_speaker_cannot_still_receive_a_reply_through_the_wall() {
    let mut s = room();
    let mut log = EventBuilder::default();
    crate::events::public_words(&s,&mut log,"R01",DIRECT,"asked");
    log.push("WorldAdvanced",Some("R01"),None,json!({"scene_from":ROOM,"scene_to":OTHER}),
        "public","program",s.round,"away",0);
    s.scene_by_character.insert("R01".into(),OTHER.into());
    s.round += 1;
    let heard = view(&s,&log,"R02",CallType::Communication);
    assert!(heard.contains(DIRECT) && !heard.contains("沈九公开点名问你"));
}

#[test]
fn overheard_words_keep_their_audience_after_loading_without_becoming_a_new_request() {
    let mut s = room();
    s.scene_by_character.insert("R03".into(),OTHER.into());
    let mut log = EventBuilder::default();
    clerk(&mut log,ROOM,"老方",QUESTION,None);
    s.phase = Phase::RoundEnd;
    remember_round(&mut s,&log.entries);
    let mut loaded = EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),
        s.rules.clone(),s.world.clone()).unwrap();
    loaded.keeper_catalog = s.keeper_catalog.clone();
    loaded.round += 5;
    loaded.phase = Phase::Communication;
    let empty = EventBuilder::default();
    let heard = view(&loaded,&empty,"R02",CallType::Communication);
    assert!(heard.contains("周师傅对老方说") && heard.contains(QUESTION));
    assert!(!heard.contains("等老方开口") && !heard.contains("周师傅在问你"));
    assert!(!view(&loaded,&empty,"R03",CallType::Communication).contains(QUESTION));
    loaded.reset_for_next_cycle(&loaded.characters.clone());
    log.push("CycleStarted",None,None,json!({}),"public","program",1,"again",0);
    assert!(!view(&loaded,&log,"R02",CallType::Communication).contains(QUESTION));
}

#[test]
fn private_thoughts_mail_and_unexecuted_actions_never_change_a_bystanders_prompt() {
    let mut s = room();
    let mut log = EventBuilder::default();
    clerk(&mut log,ROOM,"老方",QUESTION,None);
    let stages = [CallType::Communication,CallType::PrivateReply,CallType::Action];
    let prompts = |s:&EngineState,log:&EventBuilder| stages.map(|stage| view(s,log,"R02",stage));
    let before = prompts(&s,&log);
    let other = s.character_mut("R01").unwrap();
    other.current_goal = "要问清红雨衣的来历".into();
    other.cognition.push(json!("我认得那个签名"));
    other.memories.push(json!("昨天才到过这里"));
    other.trust_tendency = "不信任同伴".into();
    log.push("CommunicationSent",Some("R01"),Some("R03"),json!({"kind":"private",
        "body":"阿岚，车还停在后门吗？"}),"private","ai_intent",3,"letter",0);
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":ROOM,"npc_to":"大孟",
        "npc_name":"周师傅","npc_line":"有人动过车吗？","narration":"周师傅：“有人动过车吗？”"}),
        "main_god_only","program",3,"director",0);
    log.push("ActionSubmitted",Some("R03"),None,json!({"action_id":"observe",
        "intent":"我想偷偷看他把车钥匙放在哪儿了"}),"public","ai_intent",3,"intent",0);
    assert_eq!(prompts(&s,&log),before);
    assert!(matches!(speak(&s,&log,"R02","我没动过车。",None),ScriptPayload::Skip));
}

// 使用《偷天换日》已有的公开序章。下列现场和应答仅为内存输入，不代替正式案件数据。
const POST: &str = "保安岗";
const MONITORS: &str = "监控室";
const MALL_ASK: &str = "韩队长，我听小康说方师傅还在楼里。您几点送他去车站的？";
const MALL_REPLY: &str = "八点多。当时雨下得大，我把他送到了车站。";

fn mall(size: usize) -> EngineState {
    let intro: Value = serde_json::from_str(include_str!("../../../../data/season07/intros/偷天换日.json")).unwrap();
    let mut s = room();
    let brief = intro["question"].as_str().unwrap();
    let world = &mut s.world;
    world.name = "偷天换日".into();
    world.world_id = world.name.clone();
    world.starting_scene_id = POST.into();
    world.scenes[0].name = POST.into();
    world.scenes[0].scene_id = POST.into();
    world.scenes[0].description = intro["acts"][0]["body"].as_str().unwrap().to_owned();
    world.scenes[0].visible_information = vec!["保安小康把手机放在了窗台上，电话还通着。".into(),
        "你们得在天亮前找到楼里所有死者，查清各自身份。".into()];
    world.scenes[1].name = MONITORS.into();
    world.scenes[1].scene_id = MONITORS.into();
    world.scenes[1].description = "你正对着一排监视器。".into();
    world.scenes[1].visible_information.clear();
    for goal in &mut world.objectives { goal.description = brief.into() }
    let script = crate::keeper::KeeperWorld {
        ensemble:true, assignment:brief.into(),
        incidents:serde_json::from_value(json!([{
            "beat_id":"测试问车站","title":"测试","trigger":["at_scene:保安岗"],"asked":["车站"],
            "fallback_narration":"韩队长看了一眼手表。",
            "npc":{"name":"韩队长","line":MALL_REPLY,
                "replies":[{"when":["round_gte:99"],"line":"测试用未触发的另一份证词。"}]}
        }])).unwrap(),
        ..Default::default()
    };
    s.keeper_catalog.worlds.clear();
    s.keeper_catalog.worlds.insert(world.world_id.clone(),script);
    s.lineup.truncate(size);
    for i in 4..=size {
        let mut c = s.characters[0].clone();
        c.id = format!("EXTRA-{i}");
        c.name = format!("临时工{i}");
        s.lineup.push(c.id.clone());
        s.characters.push(c);
    }
    for id in &s.lineup { s.scene_by_character.insert(id.clone(),POST.into()); }
    s.actors.seat(&s.characters);
    s.round = 1;
    crate::drama::opening(&mut s);
    s
}

#[test]
fn mall_a_first_hand_private_answer_can_end_in_a_followup_without_echoing_another_inbox() {
    let s=mall(3);
    let mut e=EventBuilder::default();
    for (from,text) in [("R01","大孟，地上是什么？"),("R03","那把备用钥匙我没带。")] {
        e.push("CommunicationSent", Some(from), Some("R02"), json!({"kind":"private","body":text}),
            "private","ai_intent",s.round,"private",0);
    }
    let ctx=RoleContext::from_events(&s,"R02",CallType::PrivateReply,0,e.current_cycle());
    let check=|text:&str| dialogue::violation(&ctx,&maingodspace_ai::CommunicationOutput{
        channel:CommunicationChannel::Private,target_id:Some("R01".into()),body:text.into(),
    });
    for text in ["沈九，我摸到个刻着船锚的扣子，是你的吗？","我刚才捡到一张卡，能借点光吗？",
        "沈九，我没看清，你能把灯挪过来吗？","我不知道，你也听见了？"]{
        assert_eq!(check(text),None,"{text}");
    }
    for text in ["沈九，是你的吗？","沈九，收到，你捡到什么了？","要是我找到钥匙，你就走吗？",
        "我看见的是什么，你知道吗？","我看到过吗，你刚才说的是哪只手？","沈九，地上是什么？"]{
        assert_eq!(check(text),Some("unanswered_question"),"{text}");
    }
    assert_eq!(check("阿岚，我看到地上的手套了，是你的吗？"),Some("wrong_addressee"));
    assert_eq!(check("我听到那把备用钥匙我没带。"),Some("private_echo"));
    assert!(RoleContext::from_events(&s,"R03",CallType::Action,0,e.current_cycle()).received_private
        .iter().all(|entry|entry.actor_id.as_deref()!=Some("R01")));
}

#[test]
fn mall_automatic_record_is_known_only_after_the_actor_sees_it() {
    let mut s=mall(3);
    let mut e=EventBuilder::default();
    let line="簿上有名字，未必有人报过";
    e.push("KeeperBeatPlayed",Some("keeper"),Some("brief"),json!({
        "scene_id":POST,"narration":"对讲机上夹着交班簿。","field_note":"用对讲机报名字。"
    }),"public","program",1,"desk",0);
    assert!(!view(&s,&e,"R01",CallType::Communication).contains(line));
    s.scene_by_character.insert("R02".into(),MONITORS.into());
    s.round=2;
    e.push("KeeperBeatPlayed",Some("keeper"),Some("entry"),json!({
        "scene_id":POST,"narration":"还没按对讲机，交班簿上已经有名字了。",
        "field_note":"亲眼看见夜巡人死亡，交班簿自行写下了他的姓名。"
    }),"public","program",2,"seen",0);
    // 合流后不把另一间屋里的新经验补给缺席者。
    e.push("WorldAdvanced",Some("R02"),None,json!({
        "scene_from":MONITORS,"scene_to":POST
    }),"public","program",3,"move",0);
    s.scene_by_character.insert("R02".into(),POST.into());
    s.round=53;
    assert!(view(&s,&e,"R01",CallType::Communication).contains(line));
    assert!(!view(&s,&e,"R02",CallType::Communication).contains(line));
    assert!(!view(&s,&e,"R03",CallType::Action).contains(line));
    e.push("CycleStarted",None,None,json!({}),"public","program",1,"reset",0);
    assert!(!view(&s,&e,"R01",CallType::Communication).contains(line));
}

#[test]
fn mall_public_brief_is_not_the_guards_opening_and_only_the_appointed_person_answers() {
    for size in 2..=6 {
        let s = mall(size);
        let mut log = EventBuilder::default();
        let (lead, rest) = communication_waves(&s,&s.alive_character_ids());
        assert_eq!(lead.len(),1);
        assert_eq!(rest.len(),size-1);
        let brief = &crate::ensemble::script(&s).unwrap().assignment;
        assert!(!brief.is_empty());
        for who in &s.lineup {
            for stage in [CallType::Communication,CallType::PrivateReply,CallType::Action] {
                let p = view(&s,&log,who,stage);
                assert!(p.contains("韩队长") && p.contains("小康") && p.contains("巡夜"));
                assert!(p.contains("天亮前找到楼里所有死者") && p.contains("我的值班证照片完好"));
                for unseen in [brief.as_str(),"仰头认过人","曾回头","上次我报的是","赵霞","小满","未触发的另一份证词",MALL_REPLY] {
                    assert!(!p.contains(unseen),"{size} {who} {unseen}");
                }
            }
        }
        let words = "哪个方师傅？";
        log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,
            "npc_name":"韩队长","npc_to":"小康","npc_line":words,
            "narration":format!("韩队长按住钥匙。\n韩队长：“{words}”")}),
            "public","program",1,"hand",0);
        for who in &s.lineup {
            let p = view(&s,&log,who,CallType::Communication);
            assert!(p.contains("韩队长在问小康") && p.contains("等小康开口"));
            assert!(matches!(speak(&s,&log,who,"我不知道。",None),ScriptPayload::Skip));
        }
    }
}

#[test]
fn mall_first_wave_reply_is_heard_once_and_only_by_the_witnesses_at_the_post() {
    let mut s = mall(3);
    s.scene_by_character.insert("R03".into(),MONITORS.into());
    let mut log = EventBuilder::default();
    let remote = view(&s,&log,"R03",CallType::Communication);
    crate::events::public_words(&s,&mut log,"R01",MALL_ASK,"station");
    let question = log.entries.last().unwrap().event_id.clone();
    let wait = view(&s,&log,"R02",CallType::Communication);
    assert!(wait.contains("沈九在问韩队长") && wait.contains(MALL_ASK) && !wait.contains(MALL_REPLY));
    assert!(matches!(speak(&s,&log,"R02","没看见他上车。",None),ScriptPayload::Skip));
    crate::drama::interleave(&mut s,&mut log,true);
    let answer = log.entries.last().unwrap();
    assert_eq!(answer.parent_event_id.as_ref(),Some(&question));
    assert_eq!(answer.payload["story_turn"],"answer");
    assert_eq!(answer.payload["npc_to"],"沈九");
    let p = view(&s,&log,"R02",CallType::Communication);
    assert!(p.contains("韩队长刚回答了沈九") && !p.contains("等韩队长开口"));
    assert!(p.find(MALL_ASK).unwrap() < p.find(MALL_REPLY).unwrap());
    assert_eq!(p.matches(MALL_REPLY).count(),1);
    assert!(!p.contains("未触发的另一份证词"));
    assert_eq!(view(&s,&log,"R03",CallType::Communication),remote);
    let mut restored = EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),
        s.rules.clone(),s.world.clone()).unwrap();
    restored.keeper_catalog = s.keeper_catalog.clone();
    crate::drama::interleave(&mut restored,&mut log,true);
    assert_eq!(view(&restored,&log,"R02",CallType::Communication),p);
    assert_eq!(log.entries.iter().filter(|e| e.payload["story_turn"] == "answer").count(),1);
    log.push("WorldAdvanced",Some("R03"),None,json!({"scene_from":MONITORS,"scene_to":POST}),
        "public","program",1,"walk",0);
    restored.scene_by_character.insert("R03".into(),POST.into());
    restored.phase = Phase::RoundEnd;
    remember_round(&mut restored,&log.entries);
    restored.round = 8;
    let empty = EventBuilder::default();
    let heard = view(&restored,&empty,"R02",CallType::Communication);
    assert!(heard.contains("韩队长对沈九说") && heard.contains("·答话") && heard.contains(MALL_REPLY));
    assert!(!view(&restored,&empty,"R03",CallType::Communication).contains(MALL_REPLY));
}

#[test]
fn mall_shift_notes_are_private_across_all_three_stages_reload_and_role_replacement() {
    let mut s = mall(3);
    s.round = 11;
    let empty = EventBuilder::default();
    let prompts = |state:&EngineState, who:&str| {
        [CallType::Communication,CallType::PrivateReply,CallType::Action].map(|stage| {
            let ctx = RoleContext::from_events(state,who,stage,0,&[]);
            let req = stub(Value::Null).build_request(&ctx).unwrap().0;
            assert_eq!(req.visibility,"private");
            req.user_prompt
        })
    };
    let other = prompts(&s,"R02");
    s.scenario_state["story"]["night"]["team"]["R01"] = json!({
        "looks":[3,7],"turns":[8],"claims":[[10,"赵霞"]],"spent":true,"seen":["未公开的内部编号"]
    });
    let mine = prompts(&s,"R01");
    for p in &mine {
        for known in ["我的值班证照片已碎","第3、7轮我仰头认过人","曾回头1次","上次我报的是赵霞"] {
            assert_eq!(p.matches(known).count(),1);
        }
        assert!(!p.contains("未公开的内部编号") && !p.contains("小满"));
    }
    assert_eq!(prompts(&s,"R02"),other);
    s.scenario_state["story"]["night"]["victim"] = json!("测试用未公开身份");
    s.scenario_state["story"]["night"]["team"]["R02"] = json!({
        "looks":[5],"turns":[2,9],"claims":[[10,"小满"]],"spent":false,"seen":[]
    });
    assert_eq!(prompts(&s,"R01"),mine);
    let mut restored = EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),
        s.rules.clone(),s.world.clone()).unwrap();
    restored.keeper_catalog = s.keeper_catalog.clone();
    assert_eq!(prompts(&restored,"R01"),mine);
    assert!(prompts(&restored,"R02").iter().all(|p| p.contains("上次我报的是小满") && !p.contains("第3、7轮")));
    let slot = actor_slot(&restored,"R01").unwrap();
    let mut recruit = restored.character("R03").unwrap().clone();
    recruit.id = "R77".into();
    recruit.name = "新同事".into();
    let dead = restored.character_mut("R01").unwrap();
    dead.alive = false;
    dead.status.hp = 0;
    restored.phase = Phase::RoundEnd;
    remember_round(&mut restored,&empty.entries);
    assert!(actor_slot(&restored,"R01").is_none());
    restored.characters.push(recruit);
    restored.reset_for_next_cycle(&restored.characters.clone());
    restored.set_lineup(vec!["R02".into(),"R77".into()]).unwrap();
    crate::drama::opening(&mut restored);
    assert_eq!(actor_slot(&restored,"R77"),Some(slot));
    for p in prompts(&restored,"R77") {
        assert!(p.contains("我的值班证照片完好"));
        assert!(!p.contains("第3、7轮") && !p.contains("上次我报的是") && !p.contains("曾回头"));
    }
}

#[test]
fn mall_fallback_changes_its_choice_only_after_personally_hearing_both_parts() {
    let mut s = mall(3);
    let log = EventBuilder::default();
    let options = ["对照值班表","核对巡更记录"];
    let desk = &mut s.world.scenes[0];
    for id in options {
        desk.legal_actions.push(serde_json::from_value(json!({
            "action_id":id,"name":id,"description":id,"target_type":"none",
            "preconditions":[],"check_type":"none","difficulty":"normal","costs":{},
            "priority":maingodspace_core::model::Priority::Recon,"success_effects":[],"failure_effects":[],
            "visibility":"public","allowed_roles":["all"]
        })).unwrap());
    }
    let script = s.keeper_catalog.worlds.get_mut("偷天换日").unwrap();
    script.choices = vec![options.map(str::to_owned).to_vec()];
    let fallback = |state:&EngineState, who:&str, error:Option<&'static str>| {
        let ctx = RoleContext::from_events(state,who,CallType::Action,0,&log.entries);
        let mut route = RoutedAiSource::with_cast("偷天换日", |_| Err("unconfigured".into()));
        let result = route.local_decision(&ctx,error).unwrap();
        assert_eq!(result.reason,error.unwrap_or("provider_unconfigured"));
        match result.payload {
            ScriptPayload::Action(a) => Some(a.action_id),
            ScriptPayload::Skip => None,
            _ => panic!("本地接管不应代替角色说话"),
        }
    };
    let first = fallback(&s,"R01",None).unwrap();
    let second = options.into_iter().find(|id| *id != first).unwrap();
    let book = s.keeper_catalog.worlds.get_mut("偷天换日").unwrap();
    book.inferences.insert(second.into(),vec![crate::night_shift::Reason {
        seen:vec!["岗亭证词编号".into(),"监控证词编号".into()],weight:160
    }]);
    let timeout = Some("request_timeout");
    assert_eq!(fallback(&s,"R01",timeout).as_deref(),Some(first.as_str()));
    s.scene_by_character.insert("R02".into(),MONITORS.into());
    crate::night_shift::witness(&mut s,"岗亭证词编号",Some(POST));
    crate::night_shift::witness(&mut s,"监控证词编号",Some(MONITORS));
    s.scene_by_character.insert("R02".into(),POST.into());
    assert_eq!(fallback(&s,"R01",timeout).as_deref(),Some(first.as_str()));
    assert_eq!(fallback(&s,"R02",None),None);
    let before = view(&s,&log,"R01",CallType::Action);
    assert!(!before.contains("证词编号") && options.iter().all(|id| before.contains(id)));
    crate::night_shift::witness(&mut s,"监控证词编号",Some(POST));
    assert_eq!(fallback(&s,"R01",timeout).as_deref(),Some(second));
    assert_eq!(fallback(&s,"R01",None).as_deref(),Some(second));
    assert_eq!(fallback(&s,"R02",timeout),None);
    assert_eq!(view(&s,&log,"R01",CallType::Action),before);
}

#[test]
fn mall_a_reply_to_the_captain_closes_his_question_only_in_the_room_that_heard_it() {
    let s = mall(3);
    let mut log = EventBuilder::default();
    let say = |log:&mut EventBuilder,room:&str,from:&str,to:&str,words:&str| {
        log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":room,
            "npc_name":from,"npc_to":to,"npc_line":words,"narration":format!("{from}：“{words}”")}),
            "public","program",1,"talk",0);
    };
    say(&mut log,POST,"韩队长","小康","哪个方师傅？");
    say(&mut log,POST,"小康","方师傅","我还在找钥匙。");
    say(&mut log,MONITORS,"小康","韩队长","一楼修鞋的方师傅。");
    let waiting = view(&s,&log,"R02",CallType::Communication);
    assert!(waiting.contains("等小康开口") && !waiting.contains("一楼修鞋的方师傅"));
    say(&mut log,POST,"小康","韩队长","一楼修鞋的方师傅。");
    let answered = view(&s,&log,"R02",CallType::Communication);
    assert!(!answered.contains("等小康开口") && answered.contains("小康刚回答了韩队长"));
    assert!(matches!(speak(&s,&log,"R02","我刚从一楼过来，他的摊子已经收了。",None),
        ScriptPayload::Communication(_)));
    say(&mut log,POST,"韩队长","大孟","你从哪扇门进来的？");
    assert!(view(&s,&log,"R02",CallType::Communication).contains("韩队长在问你"));
    assert!(matches!(speak(&s,&log,"R02","韩队长，您问的是我刚才进来的那扇门吗？",None),
        ScriptPayload::Communication(_)));
    assert!(matches!(speak(&s,&log,"R03","我从大门进来的。",None),ScriptPayload::Skip));
}

#[test]
fn mall_actual_resolution_updates_the_actor_once_and_witnesses_get_only_the_scene() {
    let mut s = mall(3);
    s.round = 5;
    s.scene_by_character.insert("R03".into(),MONITORS.into());
    let mut log = EventBuilder::default();
    let remote = view(&s,&log,"R03",CallType::Communication);
    log.push("ActionSubmitted",Some("R01"),None,json!({"action_id":"认人回头","intent":"准备回头"}),
        "public","ai_intent",5,"plan",0);
    assert!(!view(&s,&log,"R01",CallType::Communication).contains("曾回头"));
    for corr in ["resolve","retry"] {
        crate::night_shift::resolve(&mut s,"R01","认人回头",&mut log,corr).unwrap();
    }
    let actual = log.entries.iter().find(|e| e.event_type=="KeeperBeatPlayed").unwrap();
    let broadcast = actual.payload["narration"].as_str().unwrap().to_owned();
    assert_eq!(view(&s,&log,"R03",CallType::Communication),remote);
    let actor = view(&s,&log,"R01",CallType::Communication);
    let observer = view(&s,&log,"R02",CallType::Communication);
    assert!(actor.contains("我的值班证照片已碎") && actor.contains("第5轮我仰头认过人") && actor.contains("曾回头1次"));
    assert!(observer.contains("我的值班证照片完好") && !observer.contains("曾回头") && !observer.contains("仰头认过人"));
    assert_eq!(observer.matches(&broadcast).count(),1);
    assert_eq!(actor.matches(&broadcast).count(),1);
    s.phase = Phase::RoundEnd;
    remember_round(&mut s,&log.entries);
    s.round += 5;
    let later = view(&s,&EventBuilder::default(),"R02",CallType::Communication);
    assert!(later.contains("·目击") && later.contains(&broadcast));
    assert!(!view(&s,&EventBuilder::default(),"R03",CallType::Communication).contains(&broadcast));
}

#[test]
fn compare_only_what_the_two_people_have_actually_heard() {
    let mut s = mall(3);
    s.scene_by_character.insert("R03".into(),MONITORS.into());
    let mut log=EventBuilder::default();
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,"floor":"partners",
        "narration":"号码只剩三位，听筒里又响了一声。"}),"public","program",1,"compare",0);
    let first=view(&s,&log,"R01",CallType::Communication);
    assert!(first.contains("跟大孟核对一件事") && !first.contains("阿岚核对"));
    assert!(!view(&s,&log,"R03",CallType::Communication).contains("核对一件事"));
    assert!(!view(&s,&log,"R01",CallType::Action).contains("跟大孟核对"));
    crate::events::public_words(&s,&mut log,"R01","大孟，那声咳嗽你也听了两遍吗？","a");
    log.entries.last_mut().unwrap().payload["dialogue_opening"]=true.into();
    let q=log.entries.last().unwrap().event_id.clone();
    let second=view(&s,&log,"R02",CallType::Communication);
    assert!(second.contains("这轮沈九公开点名问你") && second.contains("咳嗽"));
    crate::events::public_words(&s,&mut log,"R02","沈九，两遍。连中间那声响都没变。","b");
    assert_eq!(log.entries.last().unwrap().parent_event_id,Some(q));
    assert!(!view(&s,&log,"R03",CallType::Communication).contains("咳嗽"));
    s.round+=1;
    assert!(!view(&s,&log,"R02",CallType::Communication).contains("核对一件事"));
}

#[test]
fn mall_npc_floor_saves_the_call_only_for_local_initiative_this_round() {
    use std::sync::{Arc,Mutex};
    struct Count(Arc<Mutex<Vec<String>>>);
    impl Transport for Count {
        fn send(&self, req:&LiveRequest) -> Result<LiveResponse,TransportError> {
            self.0.lock().unwrap().push(req.request_id.clone());
            let text = if req.request_id.contains("-action-") {
                json!({"communication":null,"action":{"action_id":"wait","target_id":null,"params":{},"intent":"等同伴过来"}})
            } else if req.request_id.contains("-private_reply-") {
                json!({"communication":{"channel":"private","target_id":"R02","body":"大孟，我在岗亭里。"},"action":null})
            } else { json!({"communication":null,"action":null}) };
            Ok(LiveResponse {text:text.to_string(),..Default::default()})
        }
    }
    let mut s = mall(3);
    s.scene_by_character.insert("R03".into(),MONITORS.into());
    let mut log = EventBuilder::default();
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,"floor":"npc",
        "narration":"韩队长接过电话，按了免提。"}),"public","program",1,"call",0);
    log.push("CommunicationSent",Some("R02"),Some("R01"),json!({"kind":"private","body":"你在哪儿？"}),
        "private","ai_intent",1,"mail",0);
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut src = stub(Value::Null);
    src.gateway = AiGateway::new(src.gateway.config.clone(),Box::new(Count(calls.clone()))).unwrap();
    for id in ["R01","R02"] {
        assert!(npc_floor(&s,id,&log.entries));
        let ctx = RoleContext::from_events(&s,id,CallType::Communication,0,&log.entries);
        assert!(matches!(src.decide(&ctx).unwrap(),ScriptPayload::Skip));
    }
    assert!(calls.lock().unwrap().is_empty());
    assert!(!npc_floor(&s,"R03",&log.entries));
    let remote = RoleContext::from_events(&s,"R03",CallType::Communication,0,&log.entries);
    assert!(matches!(src.decide(&remote).unwrap(),ScriptPayload::Skip));
    let reply = RoleContext::from_events(&s,"R01",CallType::PrivateReply,0,&log.entries);
    assert!(matches!(src.decide(&reply).unwrap(),ScriptPayload::Reply(Some(_))));
    let action = RoleContext::from_events(&s,"R01",CallType::Action,0,&log.entries);
    assert!(src.build_request(&action).unwrap().0.user_prompt.contains("韩队长接过电话"));
    assert!(matches!(src.decide(&action).unwrap(),ScriptPayload::Action(_)));
    assert_eq!(calls.lock().unwrap().len(),3);
    s.round += 1;
    assert!(!npc_floor(&s,"R01",&log.entries));
    let next = RoleContext::from_events(&s,"R01",CallType::Communication,0,&log.entries);
    assert!(matches!(src.decide(&next).unwrap(),ScriptPayload::Skip));
    assert_eq!(calls.lock().unwrap().len(),4);
    s.round = 1;
    log.entries[0].visibility = "main_god_only".into();
    assert!(!npc_floor(&s,"R01",&log.entries));
    log.entries[0].visibility = "public".into();
    log.entries[0].payload["floor"] = json!("public");
    assert!(!npc_floor(&s,"R01",&log.entries));
    log.entries[0].payload["floor"] = json!("npc");
    log.push("CycleStarted",None,None,json!({}),"public","program",1,"reset",0);
    assert!(!npc_floor(&s,"R01",&log.entries));
}

#[test]
fn mall_silent_lead_allows_one_actual_question_without_skipping_the_normal_checks() {
    let mut s = mall(3);
    s.round = 2;
    let mut log = EventBuilder::default();
    let phone = "小康，电话是从他手机上打来的吗？";
    let stall = "小康，方师傅的摊在哪儿？";
    let recorded = "小康，你问他在哪儿，他没答。刚才连咳嗽都一模一样，咱们听的会不会是录音？";
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,"npc_name":"小康",
        "npc_line":"我问他在哪儿，他没答。","narration":"小康：“我问他在哪儿，他没答。”"}),
        "public","program",2,"phone",0);
    let (first,rest) = communication_waves(&s,&s.alive_character_ids());
    assert_eq!(first,["R02"]);
    assert_eq!(rest.len(),2);
    assert!(view(&s,&log,"R03",CallType::Communication).contains("同伴还没开口"));
    assert!(matches!(speak(&s,&log,"R01",phone,None),ScriptPayload::Communication(_)));
    assert!(matches!(speak(&s,&log,"R03",recorded,None),ScriptPayload::Communication(_)));
    assert!(matches!(speak(&s,&log,"R01","我问他在哪儿，他没答。",None),ScriptPayload::Skip));
    // 同批返回的第二句必须在排入公开日志前再看一眼前一句。
    crate::events::public_words(&s,&mut log,"R01",phone,"phone");
    let later = RoleContext::from_events(&s,"R03",CallType::Communication,0,&log.entries);
    assert!(redundant_public(&later,stall));
    assert!(redundant_public(&later,recorded));
    assert!(matches!(speak(&s,&log,"R03",stall,None),ScriptPayload::Skip));
    log.entries.pop();
    log.entries[0].payload["npc_to"] = json!("韩队长");
    log.entries[0].payload["npc_line"] = json!("钥匙能借我用一下吗？");
    log.entries[0].payload["narration"] = json!("小康：“钥匙能借我用一下吗？”");
    assert!(matches!(speak(&s,&log,"R01",phone,None),ScriptPayload::Skip));
    log.entries[0].payload["npc_to"] = Value::Null;
    crate::events::public_words(&s,&mut log,"R02","听见了，听筒里有两声咳嗽。","heard");
    assert!(matches!(speak(&s,&log,"R01",phone,None),ScriptPayload::Skip));
    assert!(matches!(speak(&s,&log,"R01",recorded,None),ScriptPayload::Skip));
    log.entries.pop();
    crate::events::public_words(&s,&mut log,"R01",phone,"phone");
    s.round += 1;
    assert!(matches!(speak(&s,&log,"R01",phone,None),ScriptPayload::Skip));
    assert!(matches!(speak(&s,&log,"R01",stall,None),ScriptPayload::Communication(_)));
}

#[test]
fn mall_an_actors_request_to_hold_off_stays_in_order_without_disabling_other_actions() {
    let mut s=mall(2);
    s.round=42;
    s.phase=Phase::Action;
    let mut log=EventBuilder::default();
    let own="韩队长，先别报。抱走前能露一下她左腕吗？我得看疤认人。";
    let unknown="这事我不清楚。";
    let added="她把袖子拉了上去，手腕上有一块月牙形的疤。";
    let ask=|log:&EventBuilder| {
        let ctx=RoleContext::from_events(&s,"R02",CallType::Action,0,&log.entries);
        let (req,spec,_)=stub(Value::Null).build_request(&ctx).unwrap();
        assert!(maingodspace_ai::estimate_tokens(&req.user_prompt)
            + maingodspace_ai::estimate_tokens(&req.system_prompt) <= s.constants.context.input_token_limit);
        (req.user_prompt,spec.legal_action_ids)
    };
    let (silent,actions)=ask(&log);
    assert!(!silent.contains("自己也别马上做那件事"));
    crate::events::public_words(&s,&mut log,"R02",own,"ask");
    let parent=log.entries[0].event_id.clone();
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,"npc_name":"韩队长",
        "npc_to":"大孟","npc_line":unknown,"narration":format!("韩队长：“{unknown}”"),"story_turn":"answer"}),
        "public","program",42,"reply",0);
    log.entries.last_mut().unwrap().parent_event_id=Some(parent);
    let (pending,ids)=ask(&log);
    assert_eq!(ids,actions);
    assert!(pending.contains("你本轮的原话（大孟）") && pending.contains("对方说不清不算证实"));
    assert!(pending.contains("继续核实、观察或等待"));
    assert!(pending.find(own).unwrap()<pending.find(unknown).unwrap());
    assert_eq!(pending.matches(own).count(),1);
    let teammate=view(&s,&log,"R01",CallType::Action);
    assert!(teammate.contains(own) && !teammate.contains("你本轮的原话（大孟）"));
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":MONITORS,"narration":added}),
        "public","program",42,"elsewhere",0);
    assert_eq!(ask(&log).0,pending);
    log.entries.last_mut().unwrap().payload["scene_id"]=json!(POST);
    let (updated,ids)=ask(&log);
    assert_eq!(ids,actions);
    assert!(updated.contains("确有新证据") && updated.find(unknown).unwrap()<updated.find(added).unwrap());
    let mut other=EventBuilder::default();
    let do_it="别急着报名字，我先把人抱出去。";
    crate::events::public_words(&s,&mut other,"R02",do_it,"help");
    let (p,ids)=ask(&other);
    assert!(p.contains(do_it) && p.contains("另做的事仍可做"));
    assert_eq!(ids,actions);
    for i in 0..16 {
        other.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,
            "narration":format!("{i} {}", "门外传来雨声。".repeat(27))}),"public","program",42,"busy",0);
    }
    let (busy,ids)=ask(&other);
    assert_eq!(busy.matches(do_it).count(),1);
    assert_eq!(ids,actions);
    let mut source=stub(json!({"communication":null,"action":{
        "action_id":"observe","target_id":null,"params":{},"intent":"再看看手腕"}}));
    let ctx=RoleContext::from_events(&s,"R02",CallType::Action,0,&other.entries);
    assert!(matches!(source.decide(&ctx).unwrap(),ScriptPayload::Action(a) if a.action_id=="observe"));
}

#[test]
fn mall_a_whispered_commitment_stays_with_its_sender_and_recipient() {
    let s=mall(3);
    let mut log=EventBuilder::default();
    let words="我答应你，等你看清那道疤我再开口。";
    log.push("CommunicationSent",Some("R02"),Some("R01"),json!({"kind":"private","body":words}),
        "private","ai_intent",1,"hold",0);
    let mine=view(&s,&log,"R02",CallType::Action);
    assert_eq!(mine.matches(words).count(),1);
    assert!(mine.contains("核对你本轮的原话"));
    let their=view(&s,&log,"R01",CallType::Action);
    assert!(their.contains(words) && !their.contains("核对你本轮的原话"));
    assert!(!view(&s,&log,"R03",CallType::Action).contains(words));
}

#[test]
fn witness_exclusive_choice_uses_the_public_offer_without_seeing_any_pending_move() {
    let mut s = mall(2);
    s.round = 42;
    let group = ["掀开袖口，检查死者左腕", "先照清门缝里伸出来的手", "两手帮韩队长托门"];
    for id in group {
        s.world.scenes[0].legal_actions.push(serde_json::from_value(json!({
            "action_id":id,"name":id,"description":id,"target_type":"none",
            "preconditions":[],"check_type":"none","difficulty":"normal","costs":{},
            "priority":maingodspace_core::model::Priority::Recon,"success_effects":[],"failure_effects":[],
            "visibility":"public","allowed_roles":["all"]
        })).unwrap());
    }
    let script = s.keeper_catalog.worlds.get_mut("偷天换日").unwrap();
    script.choices = vec![group.map(str::to_owned).to_vec()];
    script.witnesses.insert("韩队长".into(),crate::keeper::Witness {
        seat:"witness_lead".into(),background:"保安队长".into(),unknown:String::new(),
    });
    let mut log = EventBuilder::default();
    let words = "韩队长，我查推床上这位的左腕，不往外报。";
    let heard = "若大孟刚说要接手";
    let lead=view(&s,&log,"R02",CallType::Communication);
    assert!(lead.contains("得用同一件东西"));
    let before=view(&s,&log,"R01",CallType::Communication);
    assert!(!before.contains(heard));
    for (room, hidden, kind) in [(MONITORS,false,"public"),(POST,true,"public"),(POST,false,"private")] {
        let mut unseen = log.clone();
        unseen.push("CommunicationSent",Some("R02"),None,json!({
            "kind":kind,"scene_id":room,"body":words,"content_hidden":hidden
        }),"public","ai_intent",s.round,"invisible",0);
        let p=view(&s,&unseen,"R01",CallType::Communication);
        assert!(!p.contains(heard) && !p.contains(words));
    }
    crate::events::public_words(&s,&mut log,"R02",words,"offer");
    let heard_offer = view(&s,&log,"R01",CallType::Communication);
    assert!(heard_offer.contains(heard) && heard_offer.contains("商量换手") && heard_offer.contains(words));
    for id in group { assert!(!lead.contains(id) && !heard_offer.contains(id)); }
    let objection="大孟，别急着查床上那位。门里的人快撑不住了，我想先照她。";
    assert!(matches!(speak(&s,&log,"R01",objection,None),ScriptPayload::Communication(c) if c.body==objection));
    crate::events::public_words(&s,&mut log,"R01",objection,"object");
    let action = view(&s,&log,"R01",CallType::Action);
    assert!(action.contains("全队共用一次机会") && action.contains("本轮建议你选 observe"));
    assert!(action.contains("R02 可负责") && action.contains("没谈妥换手"));
    assert!(group.iter().all(|id| action.contains(id)));
    s.pending_action_intents.push(crate::command::ActionIntent{
        character_id:"R02".into(),action_id:group[2].into(),target:None,intent_text:"尚未说出的决定".into(),
    });
    assert_eq!(action,view(&s,&log,"R01",CallType::Action));
    for a in &mut s.world.scenes[0].legal_actions {
        if group[1..].contains(&a.action_id.as_str()) { a.preconditions=vec!["keeper_beat:未来".into()]; }
    }
    assert!(!view(&s,&log,"R01",CallType::Communication).contains(heard));
    assert!(!view(&s,&log,"R01",CallType::Action).contains("全队共用一次机会"));
}

#[test]
fn witness_orders_do_not_swallow_local_rescue_or_direction_questions() {
    for (line, expected) in [
        ("杜衡，主神说，拆台前，把唐梨活着带出剧场。柜门能打开吗？","杜衡，柜门能打开吗？"),
        ("何师傅，散场时，柜子里不许再留下任何人。刚才是谁在敲？","何师傅，刚才是谁在敲？"),
        ("许川，主神交代了，我们得把受伤的陈松送到下游老渡口。老渡口在哪？","许川，老渡口在哪？"),
        ("邵姨，受伤的陈松要送到下游的老渡口。您有船吗？","邵姨，您有船吗？"),
        ("邵姨，主神说，把受伤的陈松，送到下游老渡口。您有船吗？","邵姨，您有船吗？"),
        ("杜衡，拆台之前得把唐梨救出去。你有钥匙吗？","杜衡，你有钥匙吗？"),
        ("许川，主神说，咱们得送陈松到下游老渡口。快把陈松搬上船！","许川，快把陈松搬上船！"),
        ("杜衡，主神让我们把唐梨带出剧场。你最后在哪见过她？","杜衡，你最后在哪见过她？"),
        ("主神只交代了一件事。拆台前，把唐梨活着带出剧场。散场时，柜子里不许再留下任何人。",""),
        ("主神让你们把受伤的陈松送到下游老渡口。两岸各有人声称见过他。先弄清你们各自看见的事发生在什么时候。",""),
    ] {
        let out=public_local_line(line);
        assert_eq!(out,expected,"{line}");
        assert_eq!(public_local_line(&out),expected);
    }
    for local in [
        "我去救唐梨。","快把陈松搬上船！","老渡口在哪？","邵姨，去下游老渡口怎么走？",
        "必须把这个箱子带出去。","杜衡，我先把唐梨带出去，你扶好柜门。",
        "咱们快把陈松抬上船，老渡口在哪？","我去救唐梨，你在门口等着。","唐梨，你能自己走出剧场吗？",
        "师傅，拆台前能让我看看柜子吗？","杜衡，散场时柜子里还有人吗？","你帮我把伤员送到救护车上。",
    ] { assert_eq!(public_local_line(local),local); }
}

#[test]
fn witness_filter_keeps_the_actual_question_without_briefing_the_witness() {
    for (source, expected) in [
        ("韩队长，主神让我们天亮前查清所有死者的身份。你送人到车站是几点？","韩队长，你送人到车站是几点？"),
        ("韩队长，我们是轮回者，从主神空间来的。你看着他上车了吗？","韩队长，你看着他上车了吗？"),
        ("小康，天亮以前，找出楼里所有的死者，确认各人身份。刚才是谁给你打的电话？","小康，刚才是谁给你打的电话？"),
        ("小康，你听见咳嗽声了吗？主神说要在天亮前查清死者。","小康，你听见咳嗽声了吗？"),
        ("我们的任务是天亮前查明死者身份。韩队长，你上回见他是什么时候？","韩队长，你上回见他是什么时候？"),
        ("小康，主 神让我们问你，报警电话打通了吗？","小康，报警电话打通了吗？"),
        ("韩队长，天亮前，查清死者身份。车站离这里远吗？","韩队长，车站离这里远吗？"),
        ("韩队长，我是轮回者。天亮前还有车吗？","韩队长，天亮前还有车吗？"),
        ("小康，主神告诉我得赶在天亮前查清谁死了。你能把听筒递给我吗？","小康，你能把听筒递给我吗？"),
    ] {
        let clean = public_local_line(source);
        assert_eq!(clean,expected,"{source}");
        assert_eq!(public_local_line(&clean),clean);
    }
    for source in [
        "我们是主神空间来的轮回者。","韩队长，主神让我们来。","小康！你也是轮回者吗？",
        "天亮前找齐死者，查明每个人的身份。","天亮以前，找到楼里所有的死者，弄清他们分别是谁。",
        "主神只对轮回者下达了任务，天亮以前，找出楼里所有的死者，确认各人身份。本地人不知道这件事。",
        "赶在天亮之前，得把楼里死了的人都认出来。","天亮前我们得查清死的都是谁。",
        "找到遗体后，对着对讲机报出死者的名字。报对了，名字就会写进簿子。",
        "照片能替本人挡一次袭击。触犯禁忌，无法救援。",
        "没认出是谁的遗体，它们只能挪一次，得留在能看见的地方。",
    ] { assert!(public_local_line(source).is_empty(),"{source} => {}",public_local_line(source)); }
    for ordinary in [
        "韩队长，天亮前还有车去车站吗？","小康，你值夜班的任务是谁安排的？",
        "你看见死者手上的疤了吗？","我没认出死者。你认识她吗？",
        "韩队长，交班簿上已经有他的名字了。刚才是谁报的？","小康，帮我试试对讲机。",
        "他们管这东西叫“主机”。你知道开关在哪儿吗？","赵姐，你女儿天亮前能回来吗？",
        "天亮前要把所有的门锁好。","麻烦您帮着确认一下死者的身份。",
    ] { assert_eq!(public_local_line(ordinary),ordinary); }
}

#[test]
fn witness_secrecy_cue_is_limited_to_public_speaking_and_keeps_whispers_intact() {
    let mut s=mall(3);
    let mut log=EventBuilder::default();
    let hint="本地人不知道你的来历";
    let words="主神给轮回者的任务是天亮前查清所有死者。";
    assert!(!view(&s,&log,"R01",CallType::Communication).contains(hint));
    s.keeper_catalog.worlds.get_mut("偷天换日").unwrap().witnesses.insert("韩队长".into(),
        crate::keeper::Witness{seat:"witness_post".into(),background:"你是领班。".into(),unknown:String::new()});
    assert!(view(&s,&log,"R01",CallType::Communication).contains(hint));
    assert!(matches!(speak(&s,&log,"R01",words,Some("R02")),ScriptPayload::Communication(c) if c.body==words));
    log.push("CommunicationSent",Some("R01"),Some("R02"),json!({"kind":"private","body":words}),
        "private","ai_intent",1,"secret",0);
    for stage in [CallType::PrivateReply,CallType::Action] {
        let p=view(&s,&log,"R02",stage);
        assert!(p.contains(words) && !p.contains(hint));
        assert!(!view(&s,&log,"R03",stage).contains(words));
    }
    s.world.world_data_version="2.0.0".into();
    assert!(!view(&s,&EventBuilder::default(),"R01",CallType::Communication).contains(hint));
}

#[test]
fn witness_hidden_content_never_reaches_prompts_or_the_journal() {
    let mut s=mall(3);
    let mut log=EventBuilder::default();
    let prompts=|s:&EngineState,l:&EventBuilder| [CallType::Communication,CallType::PrivateReply,CallType::Action]
        .map(|stage|view(s,l,"R01",stage));
    let clean=prompts(&s,&log);
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":POST,"npc_name":"韩队长",
        "npc_to":"沈九","floor":"npc","npc_line":"那把黄铜钥匙呢？","narration":"韩队长：“那把黄铜钥匙呢？”",
        "field_note":"黄铜钥匙还在锁眼里。","memory_key":"柜门","content_hidden":true,"story_turn":"answer"}),
        "public","program",1,"hidden",0);
    assert!(speaking::addressable(&log.entries[0]).is_none());
    assert!(!npc_floor(&s,"R01",&log.entries));
    log.push("WorldFactChanged",Some("R01"),None,json!({"scene_id":POST,"story_clue":true,
        "clue_id":"藏的票","field_note":"铁盒有一张蓝票。","content_hidden":true}),
        "public","program",1,"hidden_clue",0);
    log.push("CommunicationSent",Some("R02"),None,json!({"kind":"public","content_hidden":true,
        "body":"沈九，你看见黄铜钥匙了吗？"}),"public","program",1,"hidden_question",0);
    assert_eq!(prompts(&s,&log),clean);
    log.push("CommunicationSent",Some("R02"),Some("R03"),json!({"kind":"private","content_hidden":true}),
        "public","program",1,"redacted",0);
    assert!(view(&s,&log,"R01",CallType::Action).contains("R02 与 R03 私聊"));
    s.phase=Phase::RoundEnd;
    remember_round(&mut s,&log.entries);
    s.round=9;
    for p in prompts(&s,&EventBuilder::default()) {
        assert!(!p.contains("黄铜钥匙") && !p.contains("蓝票"));
    }
}

#[test]
fn witness_partner_cue_uses_open_routes_and_meeting_only_after_an_actual_split() {
    use maingodspace_core::model::{Exit,Priority};
    let mut s=mall(3);
    s.keeper_catalog.worlds.get_mut("偷天换日").unwrap().witnesses.insert("韩队长".into(),
        crate::keeper::Witness{seat:"witness_post".into(),background:"你是领班。".into(),unknown:String::new()});
    let mut branch=s.world.scenes[1].clone();
    branch.scene_id="副楼".into();
    s.world.scenes.push(branch);
    let post=&mut s.world.scenes[0];
    post.exits.clear();
    for (dest,key) in [(MONITORS,"出口甲"),("副楼","出口乙"),(MONITORS,"出口丙")] {
        let mut a=post.legal_actions[0].clone();
        a.action_id=key.into();
        a.name=key.into();
        a.description="未交代的通道细节".into();
        a.priority=Priority::Move;
        a.allowed_roles=vec!["all".into()];
        a.preconditions=vec![];
        a.success_effects=vec![format!("scene:{dest}")];
        post.legal_actions.push(a);
        post.exits.push(Exit{to_scene_id:dest.into(),via_action_id:key.into(),locked:key=="出口乙"});
    }
    let floor=|s:&EngineState,l:&mut EventBuilder,room:&str|{
        l.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":room,
            "narration":"门开了。","floor":"partners"}),"public","program",s.round,"talk",0);
        for id in &s.lineup {
            l.push("WorldAdvanced",Some(id),None,json!({"scene_id":s.scene(id).scene_id,
                "broadcast":["当前房间"]}),"public","program",s.round,"room",0);
        }
    };
    let walk=|s:&mut EngineState,l:&mut EventBuilder,id:&str,dest:&str|{
        let from=s.scene(id).scene_id.clone();
        l.push("WorldAdvanced",Some(id),None,json!({"scene_from":from,"scene_to":dest}),
            "public","program",s.round,"walk",0);
        s.scene_by_character.insert(id.into(),dest.into());
    };
    let talk=|s:&EngineState,l:&EventBuilder,who:&str| view(s,l,who,CallType::Communication);
    let mut log=EventBuilder::default();
    floor(&s,&mut log,POST);
    assert!(!talk(&s,&log,"R01").contains("分头走"));
    s.world.scenes[0].exits[1].locked=false;
    let first=talk(&s,&log,"R01");
    assert!(first.contains("分头走") && first.contains("一起走"));
    for secret in ["出口甲","出口乙","出口丙","未交代的通道细节","priority="] {
        assert!(!first.contains(secret));
    }
    assert!(!talk(&s,&log,"R02").contains("分头走"));
    crate::events::public_words(&s,&mut log,"R02","沈九，你刚才听清他的话了吗？","priority");
    let reply=talk(&s,&log,"R01");
    assert!(reply.contains("大孟公开点名问你") && !reply.contains("分头走"));
    walk(&mut s,&mut log,"R01",MONITORS);
    walk(&mut s,&mut log,"R02","副楼");
    walk(&mut s,&mut log,"R03",MONITORS);
    s.round=2;
    floor(&s,&mut log,MONITORS);
    assert!(!talk(&s,&log,"R03").contains("刚碰头"));
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"副楼",
        "narration":"洞口有两只珐琅饭盒。"}),"public","program",2,"other",0);
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":MONITORS,
        "narration":"桌上有一枚绿图钉。"}),"public","program",2,"here",0);
    walk(&mut s,&mut log,"R02",MONITORS);
    s.round=3;
    floor(&s,&mut log,MONITORS);
    let lead=talk(&s,&log,"R03");
    assert!(lead.contains("你和大孟刚碰头") && !lead.contains("珐琅饭盒"));
    assert!(lead.contains("绿图钉"));
    assert!(!talk(&s,&log,"R02").contains("绿图钉"));
    assert!(talk(&s,&log,"R02").contains("珐琅饭盒"));
    assert!(!view(&s,&log,"R03",CallType::Action).contains("刚碰头"));
    let mut restored=EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),s.rules.clone(),s.world.clone()).unwrap();
    restored.keeper_catalog=s.keeper_catalog.clone();
    assert_eq!(talk(&restored,&log,"R03"),lead);
    s.round=4;
    floor(&s,&mut log,MONITORS);
    assert!(!talk(&s,&log,"R01").contains("刚碰头"));
}
