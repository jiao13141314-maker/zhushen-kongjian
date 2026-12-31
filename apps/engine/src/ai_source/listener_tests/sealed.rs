//! 私有委托只进轮回者本人的请求。通过内存传输核对证人真正收到的内容。
use super::*;
use std::sync::{Arc, Mutex};

const TASK: &str = "天亮以前，找出楼里所有的死者，确认他们的身份。";
const TAG: &str = "仅轮回者收到的委托";
const STAGES: [CallType; 3] = [CallType::Communication, CallType::PrivateReply, CallType::Action];

fn assign(s: &mut EngineState, name: &str, task: &str) {
    let script = s.keeper_catalog.worlds.get_mut(&s.world.world_id).unwrap();
    script.sealed_assignment = task.into();
    script.witnesses.insert(name.into(), crate::keeper::Witness {
        seat: "witness_lead".into(),
        background: format!("你是{name}。"),
        unknown: String::new(),
    });
}

fn request(s: &EngineState, events: &EventBuilder, who: &str, stage: CallType) -> AiRequest {
    let ctx = RoleContext::from_events(s, who, stage, 0, &events.entries);
    let req = stub(Value::Null).build_request(&ctx).unwrap().0;
    let cost = maingodspace_ai::estimate_tokens(&req.system_prompt)
        + maingodspace_ai::estimate_tokens(&req.user_prompt);
    assert!(cost <= s.constants.context.input_token_limit.min(3000), "{} {cost}", req.request_id);
    assert!(!req.system_prompt.contains(TASK));
    req
}

#[test]
fn an_empty_or_inactive_assignment_does_not_reclassify_public_requests() {
    let legacy: crate::keeper::KeeperWorld = serde_json::from_str(r#"{"ensemble":true}"#).unwrap();
    assert!(legacy.sealed_assignment.is_empty());
    let mut s = room();
    let events = EventBuilder::default();
    for task in ["", "  \n　", TASK] {
        assign(&mut s, "周师傅", task);
        if task == TASK {
            s.keeper_catalog.worlds.get_mut("测试站").unwrap().witnesses.clear();
        }
        for stage in STAGES {
            let req = request(&s, &events, "R01", stage);
            assert_eq!(req.visibility, if stage == CallType::PrivateReply { "private" } else { "public" });
            for hidden in [TAG, TASK, BRIEF] {
                assert!(!req.user_prompt.contains(hidden), "{}", req.request_id);
            }
        }
    }
}

#[test]
fn split_arrivals_and_reloads_keep_the_order_without_sharing_the_other_room() {
    let mut s = room();
    s.round = 1;
    assign(&mut s, "周师傅", &format!("  {TASK}\n"));
    s.keeper_catalog.worlds.get_mut("测试站").unwrap().opening_rooms = vec![ROOM.into(), OTHER.into()];
    s.world.scenes[1].visible_information = vec!["架子上只有一把绿伞。".into()];
    crate::drama::opening(&mut s);
    assert_eq!(s.scene("R01").scene_id, ROOM);
    assert_eq!(s.scene("R02").scene_id, OTHER);
    let check = |s: &EngineState| {
        for who in &s.lineup {
            for stage in STAGES {
                let req = request(s, &EventBuilder::default(), who, stage);
                let p = &req.user_prompt;
                assert_eq!(req.visibility, "private");
                assert_eq!(p.matches(TASK).count(), 1);
                assert_eq!(p.matches(TAG).count(), 1);
                assert!(!p.contains(BRIEF));
                let at_desk = s.scene(who).scene_id == ROOM;
                assert_eq!(p.contains("墨水还没干"), at_desk);
                assert_eq!(p.contains("一把绿伞"), !at_desk);
            }
        }
    };
    check(&s);
    s.scene_by_character.insert("R01".into(), OTHER.into());
    s.round = 53;
    let snapshot = s.to_snapshot();
    let mut reloaded = EngineState::from_snapshot(&snapshot, s.constants.clone(), s.rules.clone(), s.world.clone()).unwrap();
    reloaded.keeper_catalog = s.keeper_catalog.clone();
    check(&reloaded);
    assign(&mut reloaded, "周师傅", "只找柜台下那张收据。");
    let p = request(&reloaded, &EventBuilder::default(), "R01", CallType::Action).user_prompt;
    assert!(p.contains("只找柜台下那张收据") && !p.contains(TASK));
}

#[derive(Clone, Default)]
struct Inbox(Arc<Mutex<Vec<String>>>);
impl Transport for Inbox {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        self.0.lock().unwrap().push(format!("{}\n{}", req.system_prompt, req.user_prompt));
        Ok(LiveResponse {
            text: json!({"line":"我送他到站牌那儿就走了。","gesture":0}).to_string(),
            ..Default::default()
        })
    }
}

fn witness_prompt(task: &str, question: &str) -> String {
    let mut s = mall(3);
    s.world.scenes[0].visible_information.truncate(1);
    s.scene_by_character.insert("R03".into(), MONITORS.into());
    assign(&mut s, "韩队长", task);
    let fact = &mut s.keeper_catalog.worlds.get_mut("偷天换日").unwrap().incidents[0];
    fact.knows = "你送方师傅到站牌，没看见他上车。".into();
    fact.retain = true;
    crate::drama::record_cast(&mut s);
    let inbox = Inbox::default();
    let capture = inbox.clone();
    let mut src = RoutedAiSource::with_cast("偷天换日", move |_| {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut cfg = GatewayConfig::from_constants(&dir.join("constants.json"))?;
        cfg.provider = ProviderKind::Live;
        cfg.recording_enabled = false;
        cfg.api_key.clear();
        cfg.base_url.clear();
        Ok(AiDecisionSource { data_dir: dir, gateway: AiGateway::new(cfg, Box::new(capture.clone()))? })
    });
    let mut events = EventBuilder::default();
    events.push("CommunicationSent", Some("R01"), Some("R02"),
        json!({"kind":"private","body":"收据藏在绿伞里。"}), "private", "ai_intent", 1, "private", 0);
    crate::events::public_words(&s, &mut events, "R03", "画面里有个蓝布包。", "remote");
    crate::events::public_words(&s, &mut events, "R01", question, "question");
    let parent = events.entries.last().unwrap().event_id.clone();
    crate::drama::answer_now(&mut s, &mut events, &mut src, 20);
    assert_eq!(events.entries.last().unwrap().parent_event_id.as_ref(), Some(&parent));
    let calls = inbox.0.lock().unwrap();
    assert_eq!(calls.len(), 1);
    calls[0].clone()
}

#[test]
fn a_witness_receives_the_local_question_even_if_the_speaker_quotes_the_order() {
    let plain = "韩队长，你看见方师傅上车了吗？";
    let baseline = witness_prompt("", plain);
    assert!(baseline.contains("你看见方师傅上车了吗") && baseline.contains("没看见他上车"));
    for hidden in [TAG, "主神", "轮回者", "楼里所有的死者", "确认他们的身份", "绿伞", "蓝布包"] {
        assert!(!baseline.contains(hidden), "{hidden}");
    }
    assert_eq!(witness_prompt("去找寄存在后门的雨衣。", plain), baseline);
    assert_eq!(witness_prompt(TASK, &format!("韩队长，主神说，{TASK}你看见方师傅上车了吗？")), baseline);
}

#[test]
fn fifth_act_keeps_the_private_order_twelve_observations_and_all_five_choices() {
    // 取商场原有的场景与记事，叠加独立证人席。只重放 seed 123 这条路线的亲历。
    let script: crate::keeper::KeeperWorld = serde_json::from_str(include_str!(
        "../../../../../data/season07/keeper/偷天换日.json"
    )).unwrap();
    let lines = [
        "韩队长，柜子里那个人手上还拴着白布。你能看看交班簿上有没有她的名字吗？",
        "沈九，我在交班簿上找过了，推床上那位已经记过了。你看见她的手了吗？",
        "我刚才从旁边经过，那只白手套压在他的身子底下，根本没戴在手上。",
        "我扶着铁栅能看见墙边那个人的脸。光线太暗了，我认不出来。",
        "谁还记得方师傅那只缝过的皮手套？他到底是哪根手指短了一截？",
        "等一等，我想再看一眼他的手。要是认错了，这回可就改不了了。",
    ];
    let choices = [
        "指认门边的是方师傅", "指认墙边的是方师傅", "先报门边的是小康",
        "不听调度室的，谁也不报", "先用车灯照清门边的右手",
    ];
    let answer = "我手里这本上头确实有她的名字。你看这儿，墨水还没干透。";
    for (size, private) in [(2,false), (2,true), (6,false), (6,true)] {
        let mut s = mall(size);
        let lineup = s.lineup.clone();
        s.world = serde_json::from_str(include_str!("../../../../../data/season07/偷天换日.json")).unwrap();
        s.keeper_catalog.worlds.insert("偷天换日".into(), script.clone());
        assign(&mut s, "韩队长", TASK);
        s.reset_for_next_cycle(&s.characters.clone());
        s.lineup = lineup;
        s.seed = 123;
        s.round = 1;
        crate::drama::opening(&mut s);
        let mut log = EventBuilder::default();
        let mut notes = std::collections::BTreeMap::new();
        for (round, id) in [
            (6,"A06"),(10,"B04a"),(18,"B12b"),(23,"C02"),(24,"C03"),(25,"C04b"),(28,"C07b"),
            (29,"C08"),(39,"D06b"),(41,"D08c"),(44,"D11"),(45,"D12b"),(46,"D13b"),
            (50,"E03"),(53,"E06"),(54,"E09x"),(55,"E10"),
        ] {
            s.round = round;
            let beat = script.beats.iter().find(|b| b.beat_id == id).unwrap();
            let room = beat.trigger.iter().find_map(|t| t.strip_prefix("at_scene:")).unwrap();
            for who in &s.lineup {
                let from = s.scene(who).scene_id.clone();
                if from != room {
                    log.push("WorldAdvanced", Some(who), None, json!({"scene_from":from,"scene_to":room}),
                        "public","program",round,"arrive",0);
                    s.scene_by_character.insert(who.clone(), room.into());
                }
            }
            // 演出记录本身不赋予指认权。按夜巡规则复现本人目击、停电移位和实际查验。
            let effects: &[&str] = match id {
                "B12b" => &["见证"],
                "C07b" => &["移走"],
                "D11" => &["推床"],
                "D13b" => &["报:推床:小满"],
                "E03" => &["停电", "查验"],
                _ => &[],
            };
            for effect in effects {
                crate::night_shift::resolve(&mut s, "R01", effect, &mut log, id).unwrap();
            }
            crate::night_shift::witness(&mut s, id, Some(room));
            let mut p = json!({"scene_id":room,"beat_id":id,"narration":beat.fallback_narration});
            if !beat.memory_key.is_empty() {
                notes.insert(&beat.memory_key, beat.note.as_str());
                p["memory_key"] = json!(beat.memory_key);
                p["field_note"] = json!(beat.note);
            }
            if let Some(npc) = &beat.npc { npc.speak(&s, &mut p); }
            s.keeper_fired.push(id.into());
            log.push("KeeperBeatPlayed",Some("keeper"),None,p,"public","program",round,id,0);
            // 每个互斥分支完成后收起上一组选项，避免人为堆叠不可能同轮出现的动作。
            let clue = match id {
                "B12b" => Some("小康停了呼吸"),
                "E03" => Some("听过调度"),
                "E06" => Some("选好角度"),
                _ => None,
            };
            if id == "E06" {
                assert_eq!(notes.len(), 11);
                let req = request(&s, &log, "R01", CallType::Action);
                assert_eq!(req.user_prompt.matches("轮·记事").count(), 11);
                assert!(!req.user_prompt.contains("柜里是已登记过的保洁员"));
            }
            if let Some(clue) = clue {
                s.clues.get_mut("R01").unwrap().push(clue.into());
            }
        }
        assert_eq!(notes.len(), 12);
        let me = &mut s.scenario_state["story"]["night"]["team"]["R01"];
        me["looks"] = json!([7,17,31]);
        me["turns"] = json!([11]);
        me["spent"] = json!(true);
        let early = log.clone();
        let whisper = "大孟，我在柜门后掉了个铜扣，你看见了吗？";
        let reply = "我找到了，那枚铜扣在我手里。等出去了我拿给你。";
        // 每人只主动开口一次。首位可以向当地人提问，也可以单独给同伴发信。
        if !private {
            crate::events::public_words(&s,&mut log,"R01",lines[0],"question");
            let parent = log.entries.last().unwrap().event_id.clone();
            log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"卸货口",
                "npc_name":"韩队长","npc_line":answer,"npc_to":"沈九","story_turn":"answer",
                "narration":format!("韩队长把簿子摊在车头上。\n韩队长：“{answer}”")}),
                "public","program",55,"answer",0);
            log.entries.last_mut().unwrap().parent_event_id = Some(parent);
        }
        let second_wave = log.clone();
        for (who,line) in s.lineup.iter().zip(lines).skip(if private {2} else {1}) {
            crate::events::public_words(&s,&mut log,who,line,"talk");
        }
        if private {
            log.push("CommunicationSent",Some("R01"),Some("R02"),json!({"kind":"private","body":whisper}),
                "private","ai_intent",s.round,"private",0);
        }
        let inbox = log.clone();
        if private {
            log.push("CommunicationSent",Some("R02"),Some("R01"),json!({"kind":"private_reply","body":reply}),
                "private","ai_intent",s.round,"reply",0);
        }
        for who in &s.lineup {
            for stage in STAGES {
                let events = match stage {
                    CallType::Communication if who == "R01" => &early,
                    CallType::Communication => &second_wave,
                    CallType::PrivateReply if private && who == "R02" => &inbox,
                    CallType::PrivateReply => continue,
                    CallType::Action => &log,
                };
                let req = request(&s, events, who, stage);
                let p = &req.user_prompt;
                if stage == CallType::Action {
                    assert_eq!(p.matches("；target_type=").count(), choices.len() + 2);
                    if private && matches!(who.as_str(), "R01" | "R02") {
                        assert!(p.contains(whisper) && p.contains(reply));
                    } else if !private {
                        assert_eq!(p.matches(lines[0]).count(), 1);
                        assert_eq!(p.matches(answer).count(), 1);
                        assert!(p.find(lines[0]).unwrap() < p.find(answer).unwrap());
                        assert!(p.contains(lines[1]));
                    }
                }
                assert_eq!(req.visibility, "private");
                assert_eq!(p.matches(TASK).count(), 1, "{}", req.request_id);
                assert_eq!(p.matches("轮·记事").count(), 12, "size={size} private={private} {}", req.request_id);
                for note in notes.values() {
                    assert!(p.contains(note), "{} lost {note}", req.request_id);
                }
                assert_eq!(p.contains("第7、17、31轮我仰头认过人"), who == "R01");
                if who == "R02" && stage == CallType::PrivateReply { assert!(p.contains(whisper)); }
                if !matches!(who.as_str(), "R01" | "R02") { assert!(!p.contains("铜扣")); }
                for choice in choices {
                    assert_eq!(p.contains(&format!("- {choice}：")), stage == CallType::Action,
                        "{} {choice}", req.request_id);
                }
            }
        }
    }
}
