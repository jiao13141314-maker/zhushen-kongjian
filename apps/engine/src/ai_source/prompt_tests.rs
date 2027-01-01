use super::*;
use crate::events::EventBuilder;
use maingodspace_ai::estimate_tokens;
use maingodspace_core::schema::load_data_dir;
use serde_json::json;

fn scene(world_id: &str, room: &str) -> (EngineState, AiDecisionSource) {
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&data_dir).unwrap();
    let world = data.worlds.into_iter().find(|w| w.world_id == world_id).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    for location in state.scene_by_character.values_mut() { *location = room.into() }
    let config = GatewayConfig::from_constants(&data_dir.join("constants.json")).unwrap();
    (state, AiDecisionSource::new(data_dir, config).unwrap())
}

#[test]
fn prompt_and_validation_share_current_actions_and_exclude_unavailable_roles() {
    let (mut state, source) = scene("无光的灯塔", "灯室");
    state.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    state.character_mut("R02").unwrap().alive = false;
    let boundary = &mut state.character_mut("R01").unwrap().boundaries[0];
    boundary.trigger = "forbidden_action".into();
    boundary.forbidden_action = "返回守望屋".into();
    let room = state.world.scenes.iter_mut().find(|s| s.scene_id == "灯室").unwrap();
    room.legal_actions.iter_mut().find(|a| a.action_id == "下到潮下岩窟")
        .unwrap().allowed_roles = vec!["R02".into()];
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, &[]);
    let (request, spec, _) = source.build_request(&ctx).unwrap();
    assert!(spec.known_roles.is_empty());
    for id in ["点亮灯塔", "下到潮下岩窟", "返回守望屋"] {
        assert!(!spec.legal_action_ids.iter().any(|a| a == id));
        assert!(!request.user_prompt.contains(&format!("- {id}：")));
        let bad = json!({"communication":null,"action":{"action_id":id,"intent":"尝试"}});
        assert_eq!(validate_output(&bad.to_string(), &spec, false).unwrap_err().code, "invalid_action_id");
    }
    assert!(request.user_prompt.contains("已知事实 灯座 = false"));
    assert!(!request.user_prompt.contains("带回潮下岩窟的潮纹铜片"));
    assert!(spec.legal_action_ids.iter().any(|a| a == "擦净透镜"));
    for target in [json!("R02"), json!(false), json!(["任意物体"])] {
        let invalid = json!({"action":{"action_id":"擦净透镜","target_id":target,"intent":"动手"}});
        assert_eq!(validate_output(&invalid.to_string(), &spec, false).unwrap_err().code,
            "invalid_target_or_params");
    }
    let params = json!({"action":{"action_id":"擦净透镜","params":{"hp":100},"intent":"动手"}});
    assert!(validate_output(&params.to_string(), &spec, false).is_err());
    let forbidden = RoleContext::from_events(&state, "R03", CallType::Communication, 0, &[]);
    assert!(source.build_request(&forbidden).is_err());
    state.facts.insert("灯室:灯座".into(), json!(true));
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, &[]);
    let (req, next, _) = source.build_request(&ctx).unwrap();
    assert!(next.legal_action_ids.iter().any(|a| a == "点亮灯塔"));
    assert!(req.user_prompt.contains("已有相应成果，避免重复：擦净透镜"));
}

#[test]
fn an_actors_own_job_is_first_but_no_one_loses_the_choice_to_help() {
    let (mut s, src) = scene("无光的灯塔", "守望屋");
    s.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    for (id, task) in [("R01", "读值班日志"), ("R02", "合上电闸")] {
        let ctx = RoleContext::from_events(&s, id, CallType::Action, 0, &[]);
        let (req, spec, _) = src.build_request(&ctx).unwrap();
        assert_eq!(spec.legal_action_ids[0], task);
        assert!(req.user_prompt.contains(&format!("{id} 可负责「{task}」")));
        for job in ["读值班日志", "合上电闸"] {
            let intent = json!({"action":{"action_id":job,"intent":"准备动手"}});
            assert!(validate_output(&intent.to_string(), &spec, false).is_ok());
        }
    }
    s.character_mut("R01").unwrap().status.hp = 0;
    let unable = RoleContext::from_events(&s, "R01", CallType::Action, 0, &[]);
    assert!(src.build_request(&unable).is_err());
    let remaining = RoleContext::from_events(&s, "R02", CallType::Communication, 0, &[]);
    let (req, spec, _) = src.build_request(&remaining).unwrap();
    assert!(spec.known_roles.is_empty());
    assert!(!req.user_prompt.contains("R01 可负责"));
}

#[test]
fn only_own_talent_and_goal_are_visible_and_do_not_spend_marks() {
    let (mut state, source) = scene("无光的灯塔", "守望屋");
    state.character_mut("R01").unwrap().current_goal = "SELF_GOAL_1".into();
    state.character_mut("R02").unwrap().current_goal = "PRIVATE_GOAL_2".into();
    state.character_mut("R02").unwrap().memories.push(json!("PRIVATE_MEMORY_2"));
    state.facts.insert("守望屋:R01_HIDDEN_FACT".into(), json!("UNKNOWN_VALUE"));
    let room = state.world.scenes.iter_mut().find(|s| s.scene_id == "守望屋").unwrap();
    let mut hidden = room.facts[0].clone();
    hidden.fact_id = "R01_HIDDEN_FACT".into();
    hidden.visible_to = vec!["R02".into()];
    hidden.discovered_by.clear();
    room.facts.push(hidden);
    let own = state.character("R01").unwrap();
    let before = serde_json::to_value(own).unwrap();
    let hint = crate::innate::prompt_hint(&state, own).unwrap();
    let other = crate::innate::prompt_hint(&state, state.character("R02").unwrap()).unwrap();
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, &[]);
    let (req, _, _) = source.build_request(&ctx).unwrap();
    assert!(req.user_prompt.contains("SELF_GOAL_1") && req.user_prompt.contains(&hint));
    for secret in [&other[..], "PRIVATE_GOAL_2", "PRIVATE_MEMORY_2", "UNKNOWN_VALUE",
        "R01_HIDDEN_FACT", "\"marks\":", "\"can_promote\":", "\"required_clears\":"] {
        assert!(!req.user_prompt.contains(secret), "{secret}");
    }
    assert!(req.user_prompt.contains("R01 可负责「读值班日志」"));
    assert!(req.user_prompt.contains("R02 可负责「合上电闸」"));
    assert_eq!(before, serde_json::to_value(state.character("R01").unwrap()).unwrap());
}

#[test]
fn current_innate_rank_is_read_only_and_never_offers_space_actions_inside_a_story() {
    use maingodspace_core::innate::InnateRank;
    let (mut state, source) = scene("无光的灯塔", "守望屋");
    for rank in InnateRank::ALL {
        let talent = state.character_mut("R01").unwrap().innate_talent.as_mut().unwrap();
        talent.rank = rank;
        talent.marks = 41;
        let current = talent.stage().unwrap().clone();
        let before = talent.clone();
        for kind in [CallType::Communication, CallType::Action] {
            let ctx = RoleContext::from_events(&state, "R01", kind, 0, &[]);
            let (req, spec, _) = source.build_request(&ctx).unwrap();
            assert!(req.user_prompt.contains(&format!("「{}」{rank:?} 级", current.name)));
            assert!(req.user_prompt.contains(&current.description));
            assert!(!req.user_prompt.contains("\"marks\":"));
            assert!(!req.user_prompt.contains("\"path\":"));
            assert!(!spec.legal_action_ids.iter().any(|id| id == "resolve_innate_choices"));
            let invented = json!({"action":{"action_id":"resolve_innate_choices", "intent":"升阶"}});
            assert!(validate_output(&invented.to_string(), &spec, false).is_err());
        }
        assert_eq!(state.character("R01").unwrap().innate_talent.as_ref(), Some(&before));
    }
}

#[test]
fn gated_story_does_not_reveal_future_actions_and_keeps_real_check_feedback() {
    let (mut state, source) = scene("雪线来电", "接线室");
    state.round = 5;
    let mut events = EventBuilder::default();
    events.push("CommunicationSent", Some("R03"), None,
        json!({"kind":"public", "body":"OLDER_PUBLIC"}), "public", "ai_intent", 1, "prior", 0);
    events.push("CheckResolved", Some("R01"), None,
        json!({"action_id":"先前行动","success":true}), "public", "program", 4, "first", 0);
    events.push("CheckResolved", Some("R01"), None,
        json!({"action_id":"先前行动","success":false}), "public", "program", 4, "reroll", 0);
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, events.current_cycle());
    let (req, spec, _) = source.build_request(&ctx).unwrap();
    assert!(!req.user_prompt.contains("OLDER_PUBLIC"));
    assert!(req.user_prompt.contains("「先前行动」未通过检定"));
    assert!(!req.user_prompt.contains("「先前行动」已通过检定"));
    assert!(!req.user_prompt.contains("抢接回线"));
    assert!(spec.legal_action_ids.iter().all(|id| matches!(id.as_str(), "wait" | "observe")));
    state.keeper_fired.push("雪_敲窗".into());
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, events.current_cycle());
    let (_, spec, _) = source.build_request(&ctx).unwrap();
    assert!(spec.legal_action_ids.iter().any(|id| id == "替她借口红"));
}

#[test]
fn partial_review_recovers_only_own_current_inbox_and_never_duplicates_a_question() {
    use crate::command::ReceivedPrivate;
    let (mut state, source) = scene("无光的灯塔", "守望屋");
    state.pending_private_inbox.insert("R02".into(), vec![ReceivedPrivate {
        from_character_id: "R01".into(), body: "ONLY_THE_TWO_PARTIES".into(),
    }]);
    let mut events = EventBuilder::default();
    events.push("CommunicationSent", Some("R01"), Some("R02"),
        json!({"kind":"private", "body":"ONLY_THE_TWO_PARTIES"}), "private", "ai_intent",
        state.round, "private", 0);
    for cycle in [&[][..], events.current_cycle()] {
        for (id, kind) in [
            ("R01", CallType::Action), ("R02", CallType::PrivateReply), ("R03", CallType::Action),
        ] {
            let ctx = RoleContext::from_events(&state, id, kind, 0, cycle);
            let (req, spec, _) = source.build_request(&ctx).unwrap();
            assert_eq!(req.user_prompt.matches("ONLY_THE_TWO_PARTIES").count(), usize::from(id != "R03"));
            assert_eq!(req.visibility == "private", id != "R03");
            if id == "R02" { assert_eq!(spec.known_roles, ["R01"]) }
        }
    }
    state.pending_private_inbox.clear();
    state.round += 1;
    let ctx = RoleContext::from_events(&state, "R02", CallType::Action, 0, events.current_cycle());
    let (req, _, _) = source.build_request(&ctx).unwrap();
    assert_eq!(req.visibility, "public");
    assert!(!req.user_prompt.contains("ONLY_THE_TWO_PARTIES"));
}

#[test]
fn exact_context_budget_covers_full_schema_and_keeps_the_current_private_exchange() {
    let (mut state, source) = scene("无光的灯塔", "守望屋");
    state.round = 9;
    let own = state.character_mut("R01").unwrap();
    for i in 0..50 { own.memories.push(json!({"text": format!("记忆{i}{}", "字".repeat(120))})); }
    let mut events = EventBuilder::default();
    for i in 0..30 {
        events.push("CommunicationSent", Some("R03"), None,
            json!({"kind":"public", "body":format!("{i}{}", "话".repeat(220))}), "public",
            "ai_intent", 8, "old", 0);
    }
    events.push("CommunicationSent", Some("R02"), Some("R01"),
        json!({"kind":"private", "body":"PRIVATE_MUST_STAY"}), "private", "ai_intent", 9, "now", 0);
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, events.current_cycle());
    let (req, _, _) = source.build_request(&ctx).unwrap();
    let tokens = estimate_tokens(&req.system_prompt) + estimate_tokens(&req.user_prompt);
    assert!(tokens <= state.constants.context.input_token_limit, "实际提示长度 {tokens}");
    assert_eq!(req.visibility, "private");
    assert!(req.user_prompt.contains("PRIVATE_MUST_STAY"));
    assert!(req.user_prompt.contains("合上电闸"));
    assert!(req.user_prompt.contains("省略"));
    state.constants.context.input_token_limit = 10;
    let ctx = RoleContext::from_events(&state, "R01", CallType::Action, 0, events.current_cycle());
    let err = source.build_request(&ctx).unwrap_err();
    assert!(err.starts_with("budget_exhausted") && !err.contains("PRIVATE_MUST_STAY"));
}

#[test]
fn offstage_moves_private_thoughts_and_unpublished_choices_do_not_change_any_ordinary_request() {
    use crate::command::ActionIntent;
    let (mut state, source) = scene("无光的灯塔", "守望屋");
    state.round = 3;
    state.character_mut("R01").unwrap().innate_talent = None;
    let mut e = EventBuilder::default();
    e.push("CommunicationSent", Some("R02"), None, json!({"kind":"public","body":"隔壁秘密"}),
        "public", "ai_intent", 2, "remote", 0);
    e.push("WorldAdvanced", Some("R02"), None, json!({"scene_from":"滩头","scene_to":"守望屋"}),
        "public", "program", 2, "arrival", 0);
    let question = "沈九，我去合闸，你查一查值班日志行吗？";
    e.push("CommunicationSent", Some("R02"), None, json!({"kind":"public","body":question}),
        "public", "ai_intent", 2, "spoken", 0);
    e.push("CheckResolved", Some("R02"), None, json!({"action_id":"合上电闸","success":false,"hidden":"他人心声"}),
        "public", "program", 2, "observed", 0);
    e.push("CommunicationSent", Some("R03"), Some("R01"), json!({"kind":"private","body":"你在哪里？"}),
        "private", "ai_intent", 3, "mine", 0);
    let prepare = |s: &EngineState, log: &EventBuilder, kind| {
        let ctx = RoleContext::from_events(s, "R01", kind, 0, log.current_cycle());
        let (req, spec, _) = source.build_request(&ctx).unwrap();
        assert_eq!(req.user_prompt.matches(question).count(), 1);
        assert!(req.user_prompt.contains("你看见大孟尝试") && req.user_prompt.contains("没办成"));
        if kind == CallType::Communication { assert!(req.user_prompt.contains("上轮大孟公开点名问你")); }
        assert!(req.user_prompt.contains("你在哪里？"));
        for secret in ["隔壁秘密", "他人心声", "未来暗号", "后台消息", "别人的私信", "未结算意图"] {
            assert!(!req.user_prompt.contains(secret), "{secret}");
        }
        (req.system_prompt, req.user_prompt, req.seed.prompt_hash, spec.legal_action_ids)
    };
    let kinds = [CallType::Communication, CallType::PrivateReply, CallType::Action];
    let original = kinds.map(|k| prepare(&state, &e, k));
    let other = state.character_mut("R02").unwrap();
    for field in [&mut other.motivation, &mut other.personality, &mut other.current_goal, &mut other.background,
        &mut other.risk_preference, &mut other.trust_tendency, &mut other.speech_style] {
        *field = "他人心声".into();
    }
    other.cognition.push(json!("他人心声"));
    other.relationships.insert("R01".into(), json!("他人心声"));
    other.status.conditions.push("他人心声".into());
    other.memories.push(json!("他人心声"));
    other.boundaries[0].trigger = "forbidden_action".into();
    other.boundaries[0].forbidden_action = "合上电闸".into();
    other.boundaries[0].refusal_behavior = "他人心声".into();
    state.pending_action_intents.push(ActionIntent { character_id:"R02".into(), action_id:"未结算意图".into(),
        target:None, intent_text:"未结算意图".into() });
    state.scenario_state = json!({"secret_role":"未来暗号"});
    if let Some(keeper) = state.keeper_catalog.worlds.get_mut("无光的灯塔") {
        for beat in &mut keeper.beats {
            beat.dialogue.insert("R02".into(), "未来暗号".into());
            beat.crossing.insert("R01".into(), "未来暗号".into());
        }
    }
    for (kind, visibility, data) in [
        ("CommunicationSent", "private", json!({"kind":"private","body":"别人的私信"})),
        ("CommunicationSent", "public", json!({"kind":"private","body":"别人的私信"})),
        ("KeeperBeatPlayed", "main_god_only", json!({"narration":"后台消息"})),
        ("ActionSubmitted", "public", json!({"action_id":"未结算意图","intent":"未结算意图"})),
        ("MemoryCreated", "public", json!({"detail":"他人心声"})),
        ("BoundaryViolation", "public", json!({"reason":"他人心声"})),
    ] {
        e.push(kind, Some("R02"), Some("R03"), data, visibility, "program", 3, "hidden", 0);
    }
    assert_eq!(original, kinds.map(|k| prepare(&state, &e, k)));
}

#[test]
fn reply_view_selects_a_question_and_action_context_pairs_reciprocal_mail() {
    let (state, source) = scene("无光的灯塔", "守望屋");
    let mut log = EventBuilder::default();
    for (sender, to, kind, line) in [
        ("R03","R02","private","阿岚独有的信息。"),
        ("R01","R02","private","大孟，你能合上电闸吗？"),
        ("R02","R01","private","沈九，你去查哪本日志？"),
    ] {
        log.push("CommunicationSent", Some(sender), Some(to), json!({"kind":kind,"body":line}),
            "private","ai_intent",1,"test",0);
    }
    let reply = RoleContext::from_events(&state,"R02",CallType::PrivateReply,0,log.current_cycle());
    let (r, spec, _) = source.build_request(&reply).unwrap();
    assert_eq!(spec.known_roles, ["R01"]);
    assert!(r.user_prompt.contains("待你回答·沈九问你"));
    assert!(!r.user_prompt.contains("阿岚独有") && !r.user_prompt.contains("你去查哪本"));
    for (line, reason) in [("阿岚，我去合闸。", Some("wrong_addressee")), ("收到。", Some("unanswered_question")),
        ("沈九，阿岚独有的信息。", Some("private_echo")), ("沈九，能，我去合闸。", None)] {
        let output = maingodspace_ai::CommunicationOutput {
            channel:CommunicationChannel::Private, target_id:Some("R01".into()), body:line.to_string(),
        };
        assert_eq!(dialogue::violation(&reply, &output), reason);
    }
    for (sender,to,line) in [("R01","R02","我查最后一天的记录。"), ("R02","R01","电闸交给我。")] {
        log.push("CommunicationSent", Some(sender), Some(to), json!({"kind":"private_reply","body":line}),
            "private","ai_intent",1,"test",0);
    }
    let ctx = RoleContext::from_events(&state,"R02",CallType::Action,0,log.current_cycle());
    let (r, _, _) = source.build_request(&ctx).unwrap();
    let positions = ["能合上电闸吗","电闸交给我","你去查哪本","我查最后一天"]
        .map(|s| r.user_prompt.find(s).unwrap());
    assert!(positions.windows(2).all(|w| w[0] < w[1]));
    assert!(r.user_prompt.contains("你已答复沈九") && r.user_prompt.contains("沈九回复了你"));
}

#[test]
fn insight_belongs_to_the_listener_and_is_never_quoted_to_another_person() {
    let (mut state, source) = scene("无光的灯塔", "守望屋");
    state.character_mut("R02").unwrap().innate_talent = None;
    state.character_mut("R03").unwrap().innate_talent = state.progression.innate.as_ref().unwrap()
        .grant(maingodspace_core::innate::InnateId::ItComposure);
    let mut log = EventBuilder::default();
    log.push("CommunicationSent", Some("R01"), None, json!({"kind":"public","body":"我去查值班日志。"}),
        "public", "ai_intent", state.round, "speak", 0);
    crate::insight::witness(&mut state, &mut log, "R01");
    let echoes = crate::insight::heard(&state,"R03");
    assert_eq!(echoes.len(), 1);
    let echo = &echoes[0];
    let words = echo.rsplit_once('「').unwrap().1.trim_end_matches('」');
    for id in ["R01", "R02", "R03"] {
        let ctx = RoleContext::from_events(&state, id, CallType::Action, 0, log.current_cycle());
        let (r, _, _) = source.build_request(&ctx).unwrap();
        assert_eq!(r.user_prompt.contains(echo), id == "R03");
        assert_eq!(r.visibility == "private", id == "R03");
        if id != "R03" { continue }
        assert!(dialogue::echoes_private(&ctx, &format!("他在想{words}")));
        for target_id in [Some("R01".to_string()), None] {
            let output = maingodspace_ai::CommunicationOutput { channel:CommunicationChannel::Public,
                target_id, body:format!("我听到他说“{words}”。") };
            assert_eq!(dialogue::violation(&ctx, &output), Some("private_echo"));
        }
    }
    assert!(!log.review_jsonl().contains(words));
}

#[test]
fn checkout_attributes_only_the_direct_request_and_remembers_a_proven_non_check() {
    let (mut s, source) = scene("零点退房", "长明前台");
    s.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    s.round = 2;
    s.keeper_fired = vec!["旅_围巾".into(),"旅_早一分钟".into()];
    s.clues.get_mut("R01").unwrap().push("方糖搁好".into());
    let mut log = EventBuilder::default();
    for (who, line) in [
        ("R01","镜子不看，字总能看吧？我先留一粒方糖，大孟，你看看退房须知。"),
        ("R02","镜子我不看。白联先不签，我自己看退房须知。"),
        ("R01","大孟说过黄联吗？"),
    ] {
        log.push("CommunicationSent",Some(who),None,json!({"kind":"public","body":line}),
            "public","ai_intent",1,"said",0);
    }
    log.push("ActionSubmitted",Some("R01"),None,json!({"action_id":"留一粒方糖", "intent":"不可见想法"}),
        "public","ai_intent",1,"sugar",0);
    log.push("ActionSubmitted",Some("R02"),None,json!({"action_id":"observe"}),"public","ai_intent",1,"see",0);
    let ask = |log: &EventBuilder| {
        let view = RoleContext::from_events(&s,"R02",CallType::Communication,0,log.current_cycle());
        source.build_request(&view).unwrap().0.user_prompt
    };
    let line = "你看见沈九已经做了「留一粒方糖」";
    assert!(!ask(&log).contains(line));
    log.push("WorldFactChanged",Some("R01"),None,json!({"clue_id":"方糖搁好","scene_id":"长明前台"}),
        "public","program",1,"sugar",0);
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"narration":"第一声铃响。黄联出门。",
        "dialogue":"别人的预设台词","answers":{"旅_旧字":"未来的答案"}}),"public","program",2,"now",0);
    let prompt = ask(&log);
    assert!(prompt.contains(line));
    assert!(prompt.contains("上轮沈九公开点名请你帮忙「大孟，你看看退房须知。」"));
    assert_eq!(prompt.matches("你看看退房须知").count(),1);
    assert!(prompt.contains("第一声铃响。黄联出门。"));
    assert!(prompt.contains("你刚才留意过现场") && prompt.contains("若同伴已接手"));
    assert!(prompt.contains("R01 可负责「查旧胶水」"));
    for secret in ["上轮沈九公开点名问你","别人的预设台词","未来的答案","不可见想法","走到送洗口","只交黄联"] {
        assert!(!prompt.contains(secret),"{secret}");
    }
}

#[test]
fn checkout_a_failed_irreversible_check_is_not_a_request_to_try_again() {
    let (mut s, source) = scene("零点退房","长明前台");
    s.round=3;
    s.keeper_fired=vec!["旅_围巾".into(),"旅_早一分钟".into(),"旅_残字".into()];
    s.clues.insert("R01".into(),vec!["方糖搁好".into(),"揭了告示".into(),"碎胶扎手".into()]);
    let mut log=EventBuilder::default();
    log.push("CheckResolved",Some("R01"),None,json!({"action_id":"查旧胶水","success":false}),
        "public","program",2,"peel",0);
    let ctx=RoleContext::from_events(&s,"R01",CallType::Action,0,log.current_cycle());
    let (r,spec,_)=source.build_request(&ctx).unwrap();
    assert!(r.user_prompt.contains("「查旧胶水」未通过检定，现在不能重来"));
    assert!(!spec.legal_action_ids.iter().any(|id| id=="查旧胶水"));
    assert!(spec.legal_action_ids.iter().any(|id| id=="走到送洗口"));
}

#[test]
fn a_seat_survives_rescue_and_save_but_is_blank_on_hiring_even_a_namesake() {
    use maingodspace_core::{model::Phase,progression::generate_recruit_candidates};
    use crate::progression::{apply_progression_command,load_progression_config,ProgressionCommand};
    let (mut s,src)=scene("无光的灯塔","守望屋");
    s.progression=load_progression_config(&src.data_dir).unwrap();
    s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
    let saved=|s:&EngineState| {
        let mut loaded=EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),s.rules.clone(),s.world.clone()).unwrap();
        loaded.progression=s.progression.clone();
        loaded
    };
    let old=actor_slot(&s,"R02").unwrap();
    let notes=|s:&EngineState,who:&str| s.actors.recall(s,who).into_iter().map(|n|n.text).collect::<Vec<_>>().join("\n");
    let mut log=EventBuilder::default();
    log.push("CommunicationSent",Some("R02"),None,json!({"kind":"public","body":"沈九，我来合上电闸。"}),
        "public","ai_intent",1,"remark",0);
    log.push("CommunicationSent",Some("R01"),Some("R02"),json!({"kind":"private","body":"私密囗令只看一次"}),
        "private","ai_intent",1,"secret",0);
    log.push("WorldFactChanged",Some("R02"),None,json!({"clue_id":"前任独有的铜片"}),
        "public","program",1,"fact",0);
    log.push("WorldFactChanged",Some("R01"),None,json!({"clue_id":"自己的旧灯芯"}),
        "public","program",1,"fact",0);
    log.push("CheckResolved",Some("R02"),None,json!({"action_id":"合上电闸","success":true}),
        "public","program",1,"switch",0);
    s.phase=Phase::RoundEnd;
    remember_round(&mut s,log.current_cycle());
    assert!(notes(&s,"R01").contains("1次说了就动手"));
    assert!(notes(&s,"R02").contains("前任独有的铜片"));
    assert!(notes(&s,"R03").is_empty());
    assert!(!serde_json::to_string(&s.actors).unwrap().contains("私密囗令"));
    let templates=s.characters.clone();
    let mut s=saved(&s);
    s.reset_for_next_cycle(&templates);
    assert_eq!(actor_slot(&s,"R02"),Some(old));
    assert!(notes(&s,"R02").contains("前任独有的铜片"));
    s.phase=Phase::AwaitingIntervention;
    let card=s.character_mut("R02").unwrap();
    let name=card.name.clone();
    card.status.hp=0;
    card.alive=false;
    remember_round(&mut s,&[]);
    let mut s=saved(&s);
    assert_eq!(actor_slot(&s,"R02"),Some(old));
    let card=s.character_mut("R02").unwrap();
    card.alive=true;
    card.status.hp=1;
    s.phase=Phase::RoundEnd;
    remember_round(&mut s,&[]);
    assert!(notes(&s,"R02").contains("前任独有的铜片"));
    let card=s.character_mut("R02").unwrap();
    card.alive=false;
    card.status.hp=0;
    remember_round(&mut s,&[]);
    let mut s=saved(&s);
    assert_eq!(actor_slot(&s,"R02"),None);
    assert!(!s.to_snapshot().progress["role_actors"].to_string().contains("前任独有的铜片"));
    let existing=s.characters.iter().map(|c|c.id.clone()).collect();
    let mut new=generate_recruit_candidates(&s.progression,"aggressive",77,1,900,&existing).unwrap().remove(0);
    new.name=name;
    let id=new.id.clone();
    s.recruit_candidates.push(new);
    let result=apply_progression_command(&mut s,&mut log,&ProgressionCommand::HireCandidate{candidate_id:id.clone()},"hire");
    assert!(result.accepted);
    s.set_lineup(vec!["R01".into(),id.clone()]).unwrap();
    s.reset_for_next_cycle(&templates);
    let s=saved(&s);
    assert_eq!(actor_slot(&s,&id),Some(old));
    assert!(notes(&s,&id).is_empty());
    assert!(notes(&s,"R01").contains("自己的旧灯芯"));
    assert!(!notes(&s,"R01").contains("说了就动手"));
    let view=RoleContext::from_events(&s,&id,CallType::Communication,0,&[]);
    let prompt=src.build_request(&view).unwrap().0.user_prompt;
    for secret in ["前任独有的铜片","自己的旧灯芯","私密囗令","说了就动手"] {
        assert!(!prompt.contains(secret),"{secret}");
    }
}

#[test]
fn old_saves_open_clean_seats_but_never_merge_two_owners() {
    let (s,_)=scene("零点退房","长明前台");
    let mut snap=s.to_snapshot();
    let load=|snap:&maingodspace_core::model::SaveSnapshot| EngineState::from_snapshot(snap,s.constants.clone(),s.rules.clone(),s.world.clone());
    let mut owners=snap.progress.as_object_mut().unwrap().remove("role_actors").unwrap();
    let clean=load(&snap).unwrap();
    assert_eq!(actor_slot(&clean,"R01"),Some(1));
    assert_eq!(actor_slot(&clean,"R02"),Some(2));
    owners[1]=owners[0].clone();
    snap.progress["role_actors"]=owners;
    assert!(load(&snap).is_err());
}

#[test]
fn a_bystander_retains_only_the_experiment_they_saw_across_rooms_save_and_context_trimming() {
    use maingodspace_core::model::Phase;
    for (beat,opposite) in [("旅_回店","旅_上街"),("旅_上街","旅_回店")] {
        let (mut s,src)=scene("零点退房","长明前台");
        s.keeper_catalog=crate::keeper::load_keeper_catalog(&src.data_dir).unwrap();
        s.world.world_rules.push("未披露的世界说明".into());
        let actual=|id:&str| s.keeper_catalog.worlds["零点退房"].beats.iter()
            .find(|b| b.beat_id==id).unwrap().fallback_narration.clone();
        let stamp=actual("旅_分线");
        let experiment=actual(beat);
        let book=actual("旅_签名");
        let signature=book.lines().last().unwrap().to_string();
        let seen=&experiment.split_whitespace().collect::<Vec<_>>().join(" ")[..];
        let other=&actual(opposite).split_whitespace().collect::<Vec<_>>().join(" ")[..];
        let claim="送洗口和门上用的是同一枚铜章。印文谁也改不了。";
        let mut e=EventBuilder::default();
        let view=|s:&EngineState,id:&str,log:&[EventEntry],kind:CallType| {
            let ctx=RoleContext::from_events(s,id,kind,0,log);
            assert!(ctx.public_events.iter().all(|x|x.payload["clue_id"]!="只有沈九知道的内部线索" || id=="R01"));
            let r=src.build_request(&ctx).unwrap().0;
            assert!(!r.user_prompt.contains("未披露的世界说明"));
            assert!(!r.user_prompt.contains("不曾播出的后续"));
            assert!(!r.user_prompt.contains("只有沈九知道的内部线索") || id=="R01");
            assert!(estimate_tokens(&r.user_prompt)+estimate_tokens(&r.system_prompt)<=3000);
            r.user_prompt
        };
        let intro=view(&s,"R02",&[],CallType::Communication);
        assert!(!intro.contains(claim) && !intro.contains(seen));
        s.round=3;
        s.scene_by_character.insert("R03".into(),"值夜柜".into());
        e.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"长明前台","beat_id":"旅_残字",
            "narration":format!("保洁员把小鸭放在柜台上。\n孟冬：“{claim}”"),"npc_name":"孟冬","npc_line":claim,
            "answers":{"旅_上街":"不曾播出的后续"}}),"public","program",3,"stamp-rule",0);
        s.phase=Phase::RoundEnd;
        remember_round(&mut s,e.current_cycle());
        s.round=5;
        for id in ["R01","R02"] {s.scene_by_character.insert(id.into(),"送洗口".into());}
        s.clues.get_mut("R01").unwrap().push("只有沈九知道的内部线索".into());
        e.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"送洗口","beat_id":"旅_分线",
            "narration":stamp,"answers":{"旅_上街":"不曾播出的后续"}}),"public","program",5,"stamp",0);
        e.push("WorldFactChanged",Some("R01"),None,json!({"clue_id":"只有沈九知道的内部线索",
            "scope":"discovered","scene_id":"送洗口"}),"public","program",5,"receipt",0);
        let before=view(&s,"R02",e.current_cycle(),CallType::Action);
        assert!(before.contains(claim) && !before.contains(seen) && !before.contains(other));
        s.phase=Phase::RoundEnd;
        remember_round(&mut s,e.current_cycle());
        s.round+=1;
        // 旧版存档的公开事件没有 scene_id，也要按事发房间分开。
        e.push("KeeperBeatPlayed",Some("keeper"),None,json!({"beat_id":beat,"narration":experiment}),
            "public","program",6,"result",0);
        remember_round(&mut s,e.current_cycle());
        s.round+=1;
        for id in ["R01","R02","R03"] {
            let from=s.scene(id).scene_id.clone();
            e.push("WorldAdvanced",Some(id),None,json!({"scene_from":from,"scene_to":"值夜柜"}),
                "public","program",7,"move",0);
            s.scene_by_character.insert(id.into(),"值夜柜".into());
        }
        s.round+=1;
        e.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"值夜柜","beat_id":"旅_签名","narration":book}),
            "public","program",8,"evidence",0);
        remember_round(&mut s,e.current_cycle());
        for id in ["R01","R02","R03"] {
            e.push("WorldAdvanced",Some(id),None,json!({"scene_from":"值夜柜","scene_to":"旋转门"}),
                "public","program",9,"move",0);
            s.scene_by_character.insert(id.into(),"旋转门".into());
        }
        s.round=12;
        s.phase=Phase::Communication;
        for i in 0..16 {
            e.push("CommunicationSent",Some("R01"),None,json!({"kind":"public","body":format!("{i}{}","好".repeat(180))}),
                "public","ai_intent",11,"noise",0);
        }
        let mut loaded=EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),s.rules.clone(),s.world.clone()).unwrap();
        // 读档仅保留快照、完整日志恢复，以及从旧格式日志重建，三者都不能给中途入场者补发物证。
        for log in [e.current_cycle(),&[]] {
            for kind in [CallType::Communication,CallType::Action] {
                for id in ["R01","R02","R03"] {
                    let p=view(&loaded,id,log,kind);
                    assert_eq!(p.contains(seen),id!="R03");
                    assert_eq!(p.contains(claim),id!="R03");
                    assert!(!p.contains(other));
                    assert!(p.contains(&signature));
                }
            }
        }
        let templates=loaded.characters.clone();
        loaded.reset_for_next_cycle(&templates);
        for id in ["R01","R02","R03"] {
            let p=view(&loaded,id,&[],CallType::Communication);
            assert!(!p.contains(seen) && !p.contains(&signature) && !p.contains(claim));
        }
    }
}

mod sealed_choices {
    use super::*;
    use maingodspace_ai::{LiveRequest, LiveResponse, ProviderKind, Transport, TransportError};
    use std::sync::{Arc,Mutex};
    use std::collections::BTreeMap;
    type Calls=Arc<Mutex<BTreeMap<String,String>>>;

    struct OnlyOne {
        owner:String,
        calls:Calls,
        pick:String,
    }
    impl Transport for OnlyOne {
        fn send(&self,req:&LiveRequest)->Result<LiveResponse,TransportError>{
            assert!(req.request_id.contains(&format!("-{}-",self.owner)));
            assert!(estimate_tokens(&req.system_prompt)+estimate_tokens(&req.user_prompt)<=3000);
            let mut log=self.calls.lock().unwrap();
            assert!(log.insert(req.request_id.clone(),req.user_prompt.clone()).is_none(),"重复提交 {}",req.request_id);
            Ok(LiveResponse{text:self.pick.clone(),input_tokens:82,output_tokens:5,..Default::default()})
        }
    }

    fn cast(world:&str,reply:&str)->(RoutedAiSource, Calls) {
        let dir=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut config=GatewayConfig::from_constants(&dir.join("constants.json")).unwrap();
        config.provider=ProviderKind::Live;
        config.recording_enabled=false;
        let calls=Calls::default();
        let shared=calls.clone();
        let pick=reply.to_string();
        (RoutedAiSource::with_cast(world,move |id|{
            let client=OnlyOne{owner:id.into(),calls:shared.clone(),pick:pick.clone()};
            Ok(AiDecisionSource{gateway:AiGateway::new(config.clone(),Box::new(client))?,data_dir:dir.clone()})
        }),calls)
    }

    #[test]
    fn votes_are_one_per_living_actor_and_never_forward_other_peoples_votes() {
        let (mut s, _) = scene("零点退房", "大堂");
        s.character_mut("R03").unwrap().alive = false;
        s.character_mut("R02").unwrap().current_goal = "未公开目标甲".into();
        s.character_mut("R01").unwrap().current_goal = "未公开目标乙".into();
        let voters = ["R01", "R02", "R02", "R03", "missing"].map(String::from);
        let titles = ["双城夺灯", "闹鬼屋"].map(String::from);
        let (mut route, calls) = cast("零点退房", r#"{"choice":2}"#);
        assert!(vote_worlds(&s, &mut route, &voters, &[]).is_empty());
        assert!(calls.lock().unwrap().is_empty());
        let votes = vote_worlds(&s, &mut route, &voters, &titles);
        assert_eq!(votes, BTreeMap::from([("闹鬼屋".into(), 2)]));
        let prompts = calls.lock().unwrap();
        assert_eq!(prompts.len(), 2);
        for (id, text) in prompts.iter() {
            assert!(text.contains("1. 双城夺灯\n2. 闹鬼屋"));
            assert_eq!(text.contains("未公开目标甲"), id.contains("-R02-"));
            assert_eq!(text.contains("未公开目标乙"), id.contains("-R01-"));
            assert!(!text.contains("choice") && !text.contains("选了"));
        }
    }

    #[test]
    fn invalid_sealed_replies_do_not_vote_or_retry_on_each_round() {
        let (s, _) = scene("雾钟公馆", "听证厅");
        let options = ["a", "b"].map(String::from);
        let request = |s: &EngineState| RoleQuestion::new(s, "R01", "test", "只给一人看的手记", &options);
        for raw in [
            "null", "[1]", r#"{"choice":0}"#, r#"{"choice":3}"#, r#"{"choice":2.0}"#,
            r#"{"choice":"1"}"#, r#"{"choice":1,"choice":2}"#, r#"{"choice":1,"extra":"私密附件"}"#,
        ] {
            let mut state = s.clone();
            let (mut route, calls) = cast("雾钟公馆", raw);
            let mut e = EventBuilder::default();
            for _ in 0..7 {
                let q = request(&state);
                assert!(special::dispatch(&mut state, &mut e, &mut route, vec![q]).is_empty());
                state.round += 1;
            }
            assert_eq!(calls.lock().unwrap().len(), 3, "{raw}");
            assert_eq!((state.request_attempts, state.logical_calls), (3, 0));
            assert!(e.to_jsonl().is_empty());
            let log = e.review_jsonl();
            assert!(log.contains("structured_output_error") && log.contains("provider_backoff"));
            assert!(!log.contains("私密附件") && !log.contains("只给一人看的手记"));
            assert!(e.entries.iter().all(|x| x.visibility == "main_god_only"));
        }
    }

    #[test]
    fn no_sealed_request_after_either_token_cap_or_duplicate_ownership() {
        let (mut s, _) = scene("雾钟公馆", "听证厅");
        let options = ["a", "b"].map(String::from);
        let request = |s: &EngineState| RoleQuestion::new(s, "R01", "test", "密封", &options);
        let (mut route, calls) = cast("雾钟公馆", r#"{"choice":1}"#);
        let mut e = EventBuilder::default();
        let twice = vec![request(&s), request(&s)];
        assert!(special::dispatch(&mut s, &mut e, &mut route, twice).is_empty());
        for (input, output) in [(Some(0), None), (None, Some(0))] {
            s.constants.ai_budget.input_tokens_per_run = input;
            s.constants.ai_budget.output_tokens_per_run = output;
            let q = request(&s);
            assert!(special::dispatch(&mut s, &mut e, &mut route, vec![q]).is_empty());
        }
        assert_eq!(e.entries.len(), 2);
        assert!(e.entries.iter().all(|x| x.payload["reason"] == "token_cap_reached"));
        assert_eq!(s.request_attempts, 0);
        assert!(calls.lock().unwrap().is_empty());
    }

    #[test]
    fn a_secret_swap_and_someone_elses_notes_cannot_influence_the_same_witness() {
        let (mut s,_)=scene("雾钟公馆","听证厅");
        s.seed=73;
        crate::deduction::step(&mut s,&mut EventBuilder::default()).unwrap();
        s.round+=1;
        let minds=s.scenario_state["minds"].as_array().unwrap();
        let index=|role| minds.iter().position(|m|m["role"]==role).unwrap();
        let observer=index("Witness");
        let auditor=index("Auditor");
        let light=index("Lamplighter");
        let id=s.scenario_state["table"]["seats"][observer]["id"].as_str().unwrap().to_owned();
        let mut hidden=s.clone();
        hidden.scenario_state["minds"][auditor]["role"]=json!("Lamplighter");
        hidden.scenario_state["minds"][light]["role"]=json!("Auditor");
        hidden.scenario_state["minds"][auditor]["salt"]=json!(400010);
        hidden.scenario_state["minds"][light]["profile"]["nerve"]=json!(1);
        for c in hidden.characters.iter_mut().filter(|c|c.id!=id) {
            c.current_goal="幕后独白".into();
            c.motivation="换过的想法".into();
        }
        let decide=|mut s:EngineState| {
            let (mut src,calls)=cast("雾钟公馆",r#"{"choice":1}"#);
            let mut e=EventBuilder::default();
            crate::deduction::step_with_roles(&mut s,&mut e,Some(&mut src)).unwrap();
            let sealed=s.scenario_state.clone();
            let count=e.entries.len();
            crate::deduction::step_with_roles(&mut s,&mut e,Some(&mut src)).unwrap();
            assert_eq!(e.entries.len(),count);
            assert_eq!(s.scenario_state,sealed);
            let log=calls.lock().unwrap();
            assert_eq!(log.len(),7);
            assert_eq!((s.request_attempts,s.logical_calls,s.input_tokens,s.output_tokens),(7,7,574,35));
            let prompt=log[&format!("r2-{id}-fog_night-0")].clone();
            for secret in ["幕后独白","换过的想法","你的同伙","role_actors","attacker","last_ward","pending_action_intents"] {
                assert!(!prompt.contains(secret),"{secret}");
            }
            assert!(prompt.contains("你拿到的身份是见证人"));
            assert!(!e.to_jsonl().contains("身份是见证人"));
            assert!(e.entries.iter().filter(|e|e.event_type.starts_with("AIRequest")).all(|e|e.visibility=="main_god_only"));
            (prompt,sealed["night"]["watch"][observer].clone())
        };
        let before=decide(s);
        assert!(before.1.is_number());
        assert_eq!(before,decide(hidden));
    }

    #[test]
    fn sealed_fog_ballots_match_the_choices_even_if_others_hide_their_notes() {
        let (mut s,_)=scene("雾钟公馆","听证厅");
        s.seed=83;
        let mut e=EventBuilder::default();
        while s.scenario_state["next"]!="Ballot" {
            crate::deduction::step(&mut s,&mut e).unwrap();
            s.round+=1;
        }
        let original=s.scenario_state.clone();
        let mut changed=s.clone();
        let author=original["minds"].as_array().unwrap().iter().enumerate().find(|(i,m)|
            original["table"]["seats"][*i]["alive"]==true && !m["notes"].as_array().unwrap().is_empty()).unwrap().0;
        let private_id=original["table"]["seats"][author]["id"].as_str().unwrap();
        changed.scenario_state["minds"][author]["notes"]=json!([]);
        let decide=|mut s:EngineState| {
            let (mut route,calls)=cast("雾钟公馆",r#"{"choice":1}"#);
            crate::deduction::step_with_roles(&mut s,&mut EventBuilder::default(),Some(&mut route)).unwrap();
            let log=calls.lock().unwrap();
            let seats=original["table"]["seats"].as_array().unwrap();
            let ballots=&s.scenario_state["table"]["polls"][0]["votes"];
            for (i,p) in seats.iter().enumerate() {
                let req=format!("r{}-{}-fog_vote-0",s.round,p["id"].as_str().unwrap());
                if p["alive"]==false {
                    assert!(!log.contains_key(&req) && ballots[i].is_null());
                    continue
                }
                let target=seats.iter().enumerate().position(|(j,p)|j!=i && p["alive"]==true).unwrap();
                assert_eq!(ballots[i],json!(target));
                assert!(log[&req].contains(&format!("1. 投给{}席",target+1)));
                assert!(!log[&req].contains("第1日唱票"));
            }
            (log.clone(),ballots.clone())
        };
        let (before,votes)=decide(s);
        let (after,masked)=decide(changed);
        assert_eq!(votes,masked);
        for (req,prompt) in &before {
            assert_eq!(prompt!=&after[req],req.contains(&format!("-{private_id}-")));
        }
    }

    #[test]
    fn arena_is_simultaneous_never_leaks_private_weights_and_sealed_actions_cannot_replay() {
        for world in ["双城夺灯","碎星角斗场"] {
            let data_dir=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
            let loaded=load_data_dir(&data_dir).unwrap();
            let room=loaded.worlds.iter().find(|w|w.world_id==world).unwrap().starting_scene_id.clone();
            let (mut s,_)=scene(world,&room);
            s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
            let (mut route,calls)=cast(world,r#"{"choice":2}"#);
            let mut e=EventBuilder::default();
            crate::arena::step_with_roles(&mut s,&mut e,Some(&mut route)).unwrap();
            let expected=if world=="双城夺灯"{4}else{2};
            assert_eq!(s.logical_calls,expected);
            assert_eq!(calls.lock().unwrap().len(),expected as usize);
            let view=crate::arena::project(&s);
            for p in view["players"].as_array().unwrap() {
                let act=p["action"].as_str().unwrap();
                assert!(act.starts_with(if world=="双城夺灯"{"护送"}else{"固守"}));
                assert!(p.get("aggression").is_none());
            }
            crate::arena::step_with_roles(&mut s,&mut e,Some(&mut route)).unwrap();
            assert_eq!(s.request_attempts,expected);
            let snapshot=s.to_snapshot();
            let mut replay=EngineState::from_snapshot(&snapshot,s.constants.clone(),s.rules.clone(),s.world.clone()).unwrap();
            let mut other=s.clone();
            other.character_mut("R02").unwrap().current_goal="秘密目的地".into();
            other.scenario_state["players"][1]["aggression"]=json!(919191);
            other.scenario_state["players"][1]["order"]=json!(424242);
            other.scenario_state["outside"]["pending"]=json!(null);
            let decide=|mut state:EngineState| {
                let (mut route,log)=cast(world,r#"{"choice":3}"#);
                state.round+=1;
                crate::arena::step_with_roles(&mut state,&mut EventBuilder::default(),Some(&mut route)).unwrap();
                let prompt=log.lock().unwrap()["r2-R01-arena-0"].clone();
                assert!(!prompt.contains("919191") && !prompt.contains("424242") && !prompt.contains("秘密目的地"));
                if world=="双城夺灯" {
                    assert!(!prompt.contains("截击2席") && prompt.contains("截击3席"));
                }
                (prompt,crate::arena::project(&state))
            };
            let (text,projected)=decide(s);
            crate::arena::step_with_roles(&mut replay,&mut e,Some(&mut route)).unwrap();
            assert_eq!(replay.request_attempts,expected);
            assert_eq!((text.clone(),projected.clone()),decide(replay));
            let (second,after)=decide(other);
            assert_eq!(text,second);
            assert_eq!(projected["players"][0]["target"],after["players"][0]["target"]);
        }
    }
}

#[test]
fn checkout_introduction_is_the_lobby_people_can_see_and_does_not_supply_the_time_difference() {
    let (mut base,src)=scene("零点退房","长明前台");
    base.keeper_catalog=crate::keeper::load_keeper_catalog(&src.data_dir).unwrap();
    // 改变看不见的台本和世界说明，确保从真实第一拍构造的请求没有偷偷拼入这些原文。
    base.world.description="未播出的全本简述".into();
    base.world.world_rules.push("未公布的旅馆内规".into());
    let script=base.keeper_catalog.worlds.get_mut("零点退房").unwrap();
    script.beats[0].dialogue.insert("R01".into(),"事先写好的台词".into());
    if let Some(ex)=script.beats[0].exchange.as_mut() {
        ex.answers.insert("旅_早一分钟".into(),"不能提前拿到的下一拍回答".into());
    }
    for ids in [vec!["R01"],vec!["R01","R02"],vec!["R01","R03"],vec!["R01","R02","R03"]] {
        let mut s=base.clone();
        s.set_lineup(ids.iter().map(|id|id.to_string()).collect()).unwrap();
        let mut events=EventBuilder::default();
        let opening=crate::keeper::context_for(&s, events.current_cycle()).unwrap();
        assert!(crate::keeper::apply_choice(&mut s,&mut events,&opening,Ok(None),"opening"));
        let desc=&s.scene(ids[0]).description;
        let prop=&s.scene(ids[0]).visible_information;
        let first=events.entries.iter().find(|e|e.event_type=="KeeperBeatPlayed").unwrap();
        assert_eq!(first.payload["npc_name"],"于灯");
        let mut angles=std::collections::BTreeSet::new();
        for id in &ids {
            for kind in [CallType::Communication,CallType::Action] {
                let view=RoleContext::from_events(&s,id,kind,0,events.current_cycle());
                let (r,actions,_)=src.build_request(&view).unwrap();
                let text=r.user_prompt;
                assert!(text.contains(desc) && prop.iter().all(|p|text.contains(p)));
                assert!((text.contains("早点摊") || text.contains("早餐摊")) && text.contains("生火"));
                assert!(text.contains("23:59") && (text.contains("胸牌") || text.contains("姓名牌") || text.contains("名牌")));
                assert!(text.contains("于灯") && text.contains(first.payload["npc_line"].as_str().unwrap()));
                assert!(text.contains("正联") && (text.contains("没签") || text.contains("未签")));
                assert_eq!(text.contains("开场先说清眼前一处异样，再提自己的打算"),kind==CallType::Communication);
                if kind==CallType::Communication {
                    angles.insert(text.lines().find(|s|s.contains("开场先说清")).unwrap().to_string());
                }
                assert!(actions.legal_action_ids.iter().any(|a|a=="留一粒方糖"));
                assert!(actions.legal_action_ids.iter().all(|a| matches!(a.as_str(),"wait"|"observe"|"留一粒方糖")));
                for future in ["旅_早一分钟","整整一分钟","整整晚了一圈","领先一分钟","快了六十秒","秒针又转一圈",
                    "孟冬","铁皮鸭","总钥匙","黄联放行","白联代班","歇业图","未播出的全本简述","未公布的旅馆内规",
                    "事先写好的台词","不能提前拿到的下一拍回答","旅_签名","查旧胶水"] {
                    assert!(!text.contains(future),"{id} {kind:?} {future}");
                }
            }
        }
        assert_eq!(angles.len(),ids.len());
    }
}
