//! 只组装请求，在内存里换房间、改记录、读档和换人，不接模型。
use super::*;
use crate::events::EventBuilder;
use maingodspace_core::{model::Phase, schema::load_data_dir};
use serde_json::json;
use std::collections::BTreeMap;

fn inn() -> (EngineState, AiDecisionSource) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&dir).unwrap();
    let world = serde_json::from_str(include_str!("../../../../data/season06/零点退房.json")).unwrap();
    let script = serde_json::from_str(include_str!("../../../../data/season06/keeper/零点退房.json")).unwrap();
    let mut s = EngineState::new(data.constants, data.rules, world, data.characters);
    s.keeper_catalog.worlds.insert("零点退房".into(), script);
    let config = GatewayConfig::from_constants(&dir.join("constants.json")).unwrap();
    (s, AiDecisionSource::new(dir, config).unwrap())
}

fn prompt(s: &EngineState, src: &AiDecisionSource, log: &EventBuilder, who: &str) -> String {
    phase_prompt(s, src, log, who, CallType::Communication)
}

fn phase_prompt(s: &EngineState, src: &AiDecisionSource, log: &EventBuilder, who: &str, stage: CallType) -> String {
    let ctx = RoleContext::from_events(s, who, stage, 0, &log.entries);
    let (req, _, _) = src.build_request(&ctx).unwrap();
    assert!(maingodspace_ai::estimate_tokens(&req.system_prompt)
        + maingodspace_ai::estimate_tokens(&req.user_prompt) <= s.constants.context.input_token_limit);
    req.user_prompt
}

fn save(s: &EngineState) -> EngineState {
    let mut restored = EngineState::from_snapshot(&s.to_snapshot(), s.constants.clone(),
        s.rules.clone(), s.world.clone()).unwrap();
    restored.keeper_catalog = s.keeper_catalog.clone();
    restored
}

fn opening(s: &mut EngineState) -> EventBuilder {
    let mut log = EventBuilder::default();
    let beat = &s.keeper_catalog.worlds["零点退房"].beats[0];
    let mut p = json!({"narration":beat.fallback_narration, "scene_id":"夜班前台",
        "beat_id":beat.beat_id, "answers":"没开口的答复", "dialogue":"预排发言"});
    beat.npc.as_ref().unwrap().speak(s, &mut p);
    log.push("KeeperBeatPlayed", Some("keeper"), None, p, "public", "program", 1, "open", 0);
    s.keeper_fired.push(beat.beat_id.clone());
    log
}

#[test]
fn inn_opening_uses_live_narration_and_parallel_assignments_only() {
    let (mut s, src) = inn();
    let log = opening(&mut s);
    s.clues.get_mut("R01").unwrap().push("程序内的标记".into());
    let a = prompt(&s, &src, &log, "R01");
    for who in ["R01", "R02", "R03"] {
        let p = prompt(&s, &src, &log, who);
        assert!(p.contains("你们哪来的箱子") && p.contains("纱门比了个三"));
        assert!(!p.contains("可负责") && !p.contains("把票对在缺口上") && !p.contains("垫起箱底"));
        let plan = phase_prompt(&s, &src, &log, who, CallType::Action);
        assert!(plan.contains("R01 可负责「把票对在缺口上」") && plan.contains("R02 可负责「垫起箱底」"));
        for leak in ["程序内的标记", "没开口的答复", "预排发言", "让司机拿去问", "下行也是三一七",
            "未签的纸联", "没签的纸联", "大堂钟", "镜面里", "验了票口", "宿_开门", "跟上于灯"] {
            assert!(!p.contains(leak), "{who} {leak}");
        }
    }
    let other = s.character_mut("R02").unwrap();
    other.current_goal = "保密的念头".into();
    other.trust_tendency = "完全相信陌生人".into();
    other.risk_preference = "疯狂冒险".into();
    other.cognition.push(json!("柜后想法"));
    other.memories.push(json!("自己的私事"));
    other.boundaries.clear();
    s.clues.get_mut("R02").unwrap().push("旁人的悄悄话".into());
    s.objectives_completed.push("O01".into());
    s.keeper_catalog.worlds.get_mut("零点退房").unwrap().beats[1].fallback_narration = "偷偷改写".into();
    assert_eq!(prompt(&s, &src, &log, "R01"), a);
    s.keeper_catalog.worlds.get_mut("零点退房").unwrap().parallel_rooms.clear();
    assert_eq!(phase_prompt(&s, &src, &log, "R01", CallType::Action).matches("可负责").count(), 1);
}

#[test]
fn choice_has_a_single_handler_and_no_locked_alternatives_or_pending_actions() {
    let (mut s, src) = inn();
    let mut log = opening(&mut s);
    s.round = 2;
    s.keeper_fired.push("宿_对根".into());
    s.clues.get_mut("R02").unwrap().extend(["验了票口".to_string(), "茶盘积水".into()]);
    let group = &mut s.keeper_catalog.worlds.get_mut("零点退房").unwrap().choices[0];
    group.push("幕后选项".into());
    for who in ["R01", "R02", "R03"] {
        for stage in [CallType::Communication, CallType::PrivateReply] {
            let words = phase_prompt(&s, &src, &log, who, stage);
            assert!(!words.contains("让司机拿去问") && !words.contains("把底单揣进内袋"));
        }
        let p = phase_prompt(&s, &src, &log, who, CallType::Action);
        assert_eq!(p.matches("可负责").count(), 1);
        assert!(p.contains("R02 可负责「让司机拿去问」或「把底单揣进内袋」只选其一"));
        assert!(!p.contains("幕后选项") && !p.contains("茶盘积水"));
        let ctx = RoleContext::from_events(&s, who, CallType::Action, 0, &log.entries);
        let (_, spec, _) = src.build_request(&ctx).unwrap();
        for id in ["让司机拿去问", "把底单揣进内袋"] {
            assert!(spec.legal_action_ids.iter().any(|a| a == id));
        }
    }
    log.push("ActionSubmitted", Some("R02"), None, json!({"action_id":"让司机拿去问","intent":"先骗过沈九"}),
        "public", "ai_intent", 2, "try", 0);
    log.push("WorldAdvanced", Some("R02"), None, json!({"scene_id":"夜班前台", "story_action":true,
        "action_id":"把底单揣进内袋", "action_name":"把底单揣进内袋"}), "public", "program", 2, "real", 0);
    s.phase = Phase::Action;
    assert!(!prompt(&s, &src, &log, "R01").contains("·取舍"));
    s.phase = Phase::RoundEnd;
    remember_round(&mut s, &log.entries);
    s = save(&s);
    s.round = 16;
    let p = prompt(&s, &src, &EventBuilder::default(), "R01");
    assert!(p.contains("第2轮·取舍  大孟动手尝试「把底单揣进内袋」"));
    assert!(!p.contains("尝试「让司机拿去问」") && !p.contains("先骗过沈九"));
}

#[test]
fn private_evidence_and_spoken_answers_remain_separate_after_reunion() {
    let (mut s, src) = inn();
    s.round = 5;
    let mut e = EventBuilder::default();
    e.push("WorldAdvanced", Some("R03"), None, json!({"scene_from":"夜班前台","scene_to":"行李房"}),
        "public","program",2,"walk",0);
    e.push("KeeperBeatPlayed", Some("keeper"), None, json!({"scene_id":"夜班前台","story_turn":"answer",
        "narration":"屏风上有个缺口。\n于灯：“我只送过一趟。”","npc_name":"于灯","npc_line":"我只送过一趟。",
        "field_note":"屏风缺了半寸。","answers":"另一条未说的话"}), "public","program",3,"ask",0);
    e.push("KeeperBeatPlayed", Some("keeper"), None, json!({"scene_id":"行李房",
        "narration":"红布掉了。","field_note":"远处的红布","npc_name":"于灯","npc_line":"他没说的话"}),
        "public","program",3,"else",0);
    for (actor, note) in [("R01","箱沿有三道指印。"), ("R02","箱扣里有油泥。")] {
        e.push("WorldFactChanged", Some(actor), None, json!({"scene_id":"夜班前台",
            "story_clue":true,"clue_id":"内部线索号","field_note":note}),"public","program",3,"saw",0);
    }
    e.push("WorldFactChanged", Some("R01"), None, json!({"scene_id":"夜班前台",
        "clue_id":"未披露的代码","story_clue":true}),"public","program",3,"internal",0);
    e.push("KeeperBeatPlayed", Some("keeper"), None, json!({"scene_id":"夜班前台","narration":"幕后消息"}),
        "main_god_only","program",3,"god",0);
    e.push("WorldAdvanced", Some("R03"), None, json!({"scene_from":"行李房","scene_to":"夜班前台"}),
        "public","program",4,"back",0);
    e.push("CommunicationSent", Some("R02"), Some("R03"), json!({"kind":"private","body":"私下提示"}),
        "private","ai_intent",5,"dm",0);
    for who in ["R01","R02","R03"] {
        let p = prompt(&s, &src, &e, who);
        assert_eq!(p.contains("箱沿有三道指印"), who == "R01");
        assert_eq!(p.contains("箱扣里有油泥"), who == "R02");
        assert_eq!(p.contains("私下提示"), who != "R01");
        assert_eq!(p.contains("远处的红布"), who == "R03");
        assert_eq!(p.contains("于灯：“我只送过一趟。”"), who != "R03");
        assert_eq!(p.contains("屏风缺了半寸"), who != "R03");
        for leak in ["内部线索号","未披露的代码","他没说的话","另一条未说的话","幕后消息"] {
            assert!(!p.contains(leak), "{who} {leak}");
        }
    }
}

#[test]
fn journal_is_bounded_across_sixty_rounds_and_never_replays_an_earlier_run() {
    let (mut s, src) = inn();
    let mut log = opening(&mut s);
    s.phase = Phase::RoundEnd;
    for r in 1..=66 {
        s.round = r;
        if r == 1 {
            log.push("WorldFactChanged",Some("R01"),None,json!({"clue_id":"隐藏剧情键","story_clue":true,
                "scene_id":"夜班前台","field_note":"开头亲手验过的票根。"}),"public","program",r,"early",0);
            log.push("WorldAdvanced",Some("R01"),None,json!({"action_id":"让司机拿去问","story_action":true,
                "action_name":"让司机拿去问", "scene_id":"夜班前台"}),"public","program",r,"choice",0);
        }
        log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台",
            "narration":format!("这一趟第{r}声。"),"field_note":format!("第{r}个水印。")}),"public","program",r,"new",0);
        remember_round(&mut s, &log.entries);
        if r == 32 { s = save(&s) }
    }
    s = save(&s);
    s.round = 70;
    assert!(s.to_snapshot().progress["role_actors"][0]["evidence"].as_object().unwrap().len() <= 22);
    let stored = prompt(&s, &src, &EventBuilder::default(), "R01");
    assert!(stored.contains("开头亲手验过的票根") && stored.contains("第66个水印")
        && stored.contains("·取舍  你动手尝试「让司机拿去问」"));
    assert_eq!(stored, prompt(&s, &src, &log, "R01"));
    assert!(!stored.contains("隐藏剧情键") && !stored.contains("第3个水印"));
    let entries = stored.lines().filter(|s| s.starts_with('第') && s.contains("轮·")).collect::<Vec<_>>();
    assert!(entries.len() <= 8 && entries.iter().map(|s|s.chars().count()).sum::<usize>() <= 500);
    let templates = s.characters.clone();
    s.reset_for_next_cycle(&templates);
    log.push("CycleStarted",None,None,json!({}),"public","program",1,"restart",0);
    let now = prompt(&s, &src, &log, "R01");
    assert!(!now.contains("开头亲手验过的票根") && !now.contains("第66个水印") && !now.contains("让司机拿去问"));
}

#[test]
fn final_death_releases_the_journal_and_the_replacement_starts_empty() {
    let (mut s, src) = inn();
    let mut log = opening(&mut s);
    s.phase = Phase::RoundEnd;
    log.push("WorldFactChanged",Some("R02"),None,json!({"clue_id":"前任","story_clue":true,
        "scene_id":"夜班前台","field_note":"前任亲自见过的号码。"}),"public","program",1,"secret",0);
    remember_round(&mut s, &log.entries);
    let slot = actor_slot(&s,"R02");
    let mut replacement = s.character("R03").unwrap().clone();
    replacement.id = "R77".into();
    replacement.name = "接班人".into();
    let dead = s.character_mut("R02").unwrap();
    dead.alive = false;
    dead.status.hp = 0;
    remember_round(&mut s, &log.entries);
    assert!(actor_slot(&s,"R02").is_none());
    assert!(!s.to_snapshot().progress["role_actors"].to_string().contains("前任亲自见过的号码"));
    s.characters.push(replacement);
    let templates = s.characters.clone();
    s.reset_for_next_cycle(&templates);
    s.set_lineup(vec!["R01".to_owned(), "R77".into()]).unwrap();
    assert_eq!(actor_slot(&s,"R77"), slot);
    let p = prompt(&s, &src, &EventBuilder::default(), "R77");
    assert!(!p.contains("前任亲自见过的号码") && !p.contains("·目击"));
}

#[test]
fn a_missing_gateway_and_a_timed_out_gateway_follow_the_same_exclusive_plan() {
    let (mut s, src) = inn();
    let log = opening(&mut s);
    let mut route = RoutedAiSource::new("零点退房", Default::default(), None);
    let local = |route: &mut RoutedAiSource, state: &EngineState, id: &str, err| {
        let ctx = RoleContext::from_events(state, id, CallType::Action, 0, &log.entries);
        let action = route.local_decision(&ctx, err).unwrap();
        match action.payload {
            ScriptPayload::Action(a) => Some(a.action_id),
            ScriptPayload::Skip => None,
            _ => panic!("接管行动时不能发言"),
        }
    };
    assert_eq!(local(&mut route, &s, "R01", None).as_deref(), Some("把票对在缺口上"));
    assert_eq!(local(&mut route, &s, "R02", Some("request_timeout")).as_deref(), Some("垫起箱底"));
    assert_eq!(local(&mut route, &s, "R03", None), None);
    s.keeper_fired.push("宿_对根".into());
    s.clues.get_mut("R01").unwrap().extend(["验了票口".to_string(), "茶盘积水".into()]);
    for round in 2..=8 {
        s.round = round;
        let p = phase_prompt(&s, &src, &log, "R01", CallType::Action);
        let mut leads = Vec::new();
        for id in ["R01", "R02", "R03"] {
            if let Some(action) = local(&mut route, &s, id, Some("network_error")) {
                assert!(matches!(action.as_str(), "让司机拿去问" | "把底单揣进内袋"));
                assert!(p.contains(&format!("{id} 可负责「让司机拿去问」或「把底单揣进内袋」")));
                leads.push(id);
                let other = s.character_mut(if id == "R01" { "R02" } else { "R01" }).unwrap();
                other.trust_tendency = "信任高".into();
                other.risk_preference = "风险高".into();
                assert_eq!(local(&mut route, &s, id, None), Some(action));
            }
        }
        assert_eq!(leads.len(), 1);
    }
}

#[test]
fn separate_entrances_do_not_exchange_words_or_hidden_mail_even_after_meeting() {
    use crate::command::{validate_communication, validate_reply, ReceivedPrivate};
    let (mut s, src) = inn();
    s.world = serde_json::from_str(include_str!("../../../../data/season06/闹鬼屋.json")).unwrap();
    let script = serde_json::from_str(include_str!("../../../../data/season06/keeper/闹鬼屋.json")).unwrap();
    s.keeper_catalog.worlds.insert("闹鬼屋".into(), script);
    s.reset_for_next_cycle(&s.characters.clone());
    s.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    crate::drama::opening(&mut s);
    let test_channels = |s: &EngineState, together: bool| {
        let ask = CommunicationIntent { character_id:"R02".into(), target_id:Some("R01".into()),
            kind:CommunicationKind::Private, body:"你听见了吗？".into() };
        let reply = ReplyIntent { character_id:"R01".into(), to_character_id:"R02".into(), body:"听见了。".into() };
        assert_eq!(validate_communication(s, &ask, &Default::default()).is_ok(), together);
        assert_eq!(validate_reply(s, &reply, &["R02".into()].into(), &Default::default()).is_ok(), together);
    };
    test_channels(&s, false);
    let mut log = EventBuilder::default();
    crate::keeper::paired_scenes(&mut s, &mut log);
    assert_eq!(log.entries.iter().filter(|e| e.event_type == "KeeperBeatPlayed").count(), 2);
    for (actor, line) in [("R01","南面的剪子有几把？"),("R02","北面的螺丝别弄丢。")] {
        log.push("CommunicationSent",Some(actor),None,json!({"kind":"public","body":line}),
            "public","ai_intent",1,"heard",0);
    }
    // 模拟旧版/第三方来源残留的跨房间私信和读档收件箱。
    log.push("CommunicationSent",Some("R02"),Some("R01"),json!({"kind":"private","body":"隔壁的私语"}),
        "private","ai_intent",1,"alien",0);
    s.pending_private_inbox.insert("R01".into(), vec![ReceivedPrivate {
        from_character_id:"R02".into(), body:"旧邮箱残留".into()
    }]);
    for stage in [CallType::Communication, CallType::PrivateReply, CallType::Action] {
        for (me, mine, theirs) in [
            ("R01",["上个月叫她买的剪子", "南面的剪子"],["别忙着答话","北面的螺丝"]),
            ("R02",["别忙着答话","北面的螺丝"],["上个月叫她买的剪子", "南面的剪子"]),
        ] {
            let ctx = RoleContext::from_events(&s, me, stage, 0, &log.entries);
            assert!(ctx.received_private.is_empty());
            let (req, spec, _) = src.build_request(&ctx).unwrap();
            assert!(spec.known_roles.is_empty());
            for visible in mine { assert!(req.user_prompt.contains(visible), "{me} {visible}") }
            for leak in theirs.into_iter().chain(["隔壁的私语","旧邮箱残留","两边递过东西的手"]) {
                assert!(!req.user_prompt.contains(leak), "{me} {leak}");
            }
        }
    }
    s.pending_private_inbox.clear();
    s.phase = Phase::RoundEnd;
    remember_round(&mut s, &log.entries);
    let mut s = save(&s);
    for (i, (id, from)) in [("R02","北楼梯"),("R01","朝南客厅")].into_iter().enumerate() {
        s.round = 2+i as u32;
        log.push("WorldAdvanced",Some(id),None,json!({"scene_from":from,"scene_to":"夹层小院"}),
            "public","program",s.round,"arrive",0);
        s.scene_by_character.insert(id.into(),"夹层小院".into());
        test_channels(&s, i == 1);
        if i == 0 {
            assert!(!prompt(&s, &src, &log, "R02").contains("上个月叫她买的剪子"));
            log.push("CommunicationSent",Some("R02"),None,json!({"kind":"public","body":"院子里独自说的话"}),
                "public","ai_intent",s.round,"alone",0);
        }
    }
    s.round = 4;
    log.push("CommunicationSent",Some("R02"),None,json!({"kind":"public","body":"沈九，你也过来了？"}),
        "public","ai_intent",4,"together",0);
    for (me, peer, heard, unheard) in [
        ("R01","R02","上个月叫她买的剪子","别忙着答话"),
        ("R02","R01","别忙着答话","上个月叫她买的剪子"),
    ] {
        let ctx = RoleContext::from_events(&s, me, CallType::Action, 0, &log.entries);
        let (req, spec, _) = src.build_request(&ctx).unwrap();
        assert_eq!(spec.known_roles, [peer]);
        assert!(req.user_prompt.contains(heard) && req.user_prompt.contains("你也过来了"));
        assert!(!req.user_prompt.contains(unheard));
        assert!(!req.user_prompt.contains("院子里独自说的话"));
    }
}

#[test]
fn forced_pauses_are_not_idle_probes_but_declining_real_work_still_recovers() {
    let (mut s, src) = inn();
    let mut log = EventBuilder::default();
    let mut route = RoutedAiSource::new("零点退房", BTreeMap::from([("R01".into(),src)]), None);
    s.set_lineup(vec!["R01".into()]).unwrap();
    for round in 1..=8 {
        s.round = round;
        if round == 5 { s.keeper_fired.push("宿_开门".into()) }
        log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台","narration":"又一声钟响。"}),
            "public","program",round,"clock",0);
        let ctx = RoleContext::from_events(&s,"R01",CallType::Action,0,&log.entries);
        let local = route.local_decision(&ctx, None);
        match round {
            1..=4 => assert_eq!(local.unwrap().reason, "no_interaction"),
            5..=6 => assert!(local.is_none()),
            _ => assert_eq!(local.unwrap().reason, "no_progress"),
        }
        log.push("ActionSubmitted",Some("R01"),None,json!({"action_id":"wait"}),
            "public","ai_intent",round,"idle",0);
    }
}

#[test]
fn recurring_teammates_retain_their_shared_history_without_remembering_the_ending() {
    let (mut state, src) = inn();
    let mut log = opening(&mut state);
    let said = "沈九，我来把底单揣进内袋。";
    log.push("CommunicationSent", Some("R02"), None, json!({"body":said,"kind":"public"}),
        "public","ai_intent",1,"promise",0);
    log.push("WorldAdvanced", Some("R02"), None, json!({"story_action":true,"scene_id":"夜班前台",
        "action_id":"把底单揣进内袋","action_name":"把底单揣进内袋"}),"public","program",1,"real",0);
    state.phase = Phase::RoundEnd;
    remember_round(&mut state, &log.entries);
    let mut state = save(&state);
    state.reset_for_next_cycle(&state.characters.clone());
    let p = prompt(&state, &src, &Default::default(), "R01");
    assert!(p.contains("你记得大孟") && p.contains("当着你的面办过1件事") && p.contains("1次说了就动手"));
    assert!(!p.contains("把底单揣进内袋") && !p.contains("柜台那人的胸牌"));
}

#[test]
fn a_solo_actor_can_ask_the_person_present_without_receiving_their_answer_early() {
    let (mut s, src) = inn();
    s.set_lineup(vec!["R01".into()]).unwrap();
    let mut log = opening(&mut s);
    let answer = "我两只手都在你们跟前";
    let later_answer = "旧的那张确实是我开的";
    let before = prompt(&s, &src, &log, "R01");
    assert!(before.contains("刚听到于灯说话") && !before.contains(answer) && !before.contains(later_answer));
    let q = log.push("CommunicationSent", Some("R01"), None, json!({"kind":"public",
        "body":"于灯，你的手一直放在柜台上，谁推的箱子？"}),"public","ai_intent",1,"ask",0);
    crate::drama::interleave(&mut s, &mut log, true);
    let last = log.entries.last().unwrap();
    assert_eq!(last.payload["beat_id"], "宿_问箱");
    assert_eq!(last.parent_event_id.as_ref(), Some(&q.event_id));
    let ctx = RoleContext::from_events(&s,"R01",CallType::Action,0,&log.entries);
    let now = src.build_request(&ctx).unwrap().0.user_prompt;
    assert_eq!(now.matches(answer).count(), 1);
    assert!(now.find("谁推的箱子").unwrap() < now.find(answer).unwrap());
    s.round = 8;
    let later = prompt(&s, &src, &log, "R01");
    assert!(later.contains("第1轮·答话  于灯") && later.contains(answer));
    assert!(!later.contains("刚听到于灯说话") && !later.contains(later_answer));
}

fn record(log: &mut EventBuilder, round: u32, room: &str, key: &str, text: &str) {
    log.push("KeeperBeatPlayed", Some("keeper"), None, json!({
        "scene_id":room, "memory_key":key, "field_note":text, "narration":"桌上换了一张收据。"
    }),"public","program",round,"field",0);
}

#[test]
fn twelve_early_observations_survive_competing_evidence_and_sixty_rounds() {
    let (mut s, src) = inn();
    let mut log = opening(&mut s);
    s.phase = Phase::RoundEnd;
    let notes = ["幼苗已经交给阿柴。", "沈九借了两格油，约定日落还。", "伤员上了救生船。",
        "守桥人留下了半张票。", "渔网的结是反扣。", "裁缝说自己没有收过欠条。",
        "屋顶镜框上有一道凹痕。", "船尾刻的是昨晚的日期。", "大孟收到了母亲的家信。",
        "铜皮里包的是树种。", "桥下的人交出了旧钥匙。", "阿岚最后一次点灯时有三个人在场。"];
    for r in 1..=65 {
        s.round = r;
        if let Some(note) = notes.get(r as usize-1) {
            record(&mut log, r, "夜班前台", &format!("不能输出的主题/{r}"), note);
        }
        log.push("WorldFactChanged",Some("R01"),None,json!({"clue_id":format!("标记{r}"),
            "story_clue":true,"scene_id":"夜班前台","field_note":format!("经手票据第{r}张。")}),
            "public","program",r,"personal",0);
        log.push("WorldAdvanced",Some("R01"),None,json!({"action_id":"让司机拿去问","story_action":true,
            "action_name":"让司机拿去问","scene_id":"夜班前台"}),"public","program",r,"choice",0);
        log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台",
            "narration":format!("第{r}处，门又开了。\n老魏：“船来过了。”"),"npc_name":"老魏",
            "npc_line":"船来过了。","field_note":format!("第{r}处有动静。")}),"public","program",r,"new",0);
        remember_round(&mut s, &log.entries);
        if r == 29 { s = save(&s); }
    }
    let mut s = save(&s);
    s.round = 68;
    for actor in ["R01","R02"] {
        let p = prompt(&s,&src,&log,actor);
        let from_snapshot = prompt(&s,&src,&EventBuilder::default(),actor);
        assert_eq!(p,from_snapshot);
        assert_eq!(p.matches("轮·记事").count(),12);
        for line in notes { assert_eq!(p.matches(line).count(),1,"{actor} {line}"); }
        assert!(!p.contains("不能输出的主题") && !p.contains("标记65"));
        assert_eq!(p.contains("经手票据第65张"),actor=="R01");
        assert!(!p.contains("经手票据第1张"));
        assert!(p.lines().filter(|line|line.contains("轮·")).count()<=20);
    }
    s.reset_for_next_cycle(&s.characters.clone());
    assert!(!prompt(&s,&src,&EventBuilder::default(),"R01").contains(notes[0]));
}

#[test]
fn an_updated_subject_replaces_only_the_version_each_witness_heard() {
    let (mut s, src) = inn();
    let mut log = EventBuilder::default();
    let key = "内部主题/船票";
    s.phase = Phase::RoundEnd;
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台","memory_key":key,
        "narration":"账上留了一条空行。\n老魏：“钱我早还了。”","npc_name":"老魏",
        "npc_line":"钱我早还了。","field_note":"老魏自称已还钱。"}),"public","program",1,"hearsay",0);
    remember_round(&mut s,&log.entries);
    s.round = 2;
    log.push("WorldAdvanced", Some("R02"),None,json!({"scene_from":"夜班前台","scene_to":"行李房"}),
        "public","program",2,"walk",0);
    s.scene_by_character.insert("R02".into(),"行李房".into());
    s.round = 3;
    record(&mut log,3,"夜班前台",key,"经手人只拿到半张收据。");
    record(&mut log,3,"夜班前台",key,"沈九摊开整张收据，实收两元。");
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台","memory_key":key,
        "narration":"一个人走了。"}),"public","program",3,"empty",0);
    log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台","memory_key":key,
        "narration":"不可见的记录。","field_note":"未公开的结局。"}),"main_god_only","program",3,"hidden",0);
    remember_round(&mut s,&log.entries);
    let mut s = save(&s);
    s.round = 4;
    log.push("WorldAdvanced",Some("R02"),None,json!({"scene_from":"行李房","scene_to":"夜班前台"}),
        "public","program",4,"back",0);
    s.scene_by_character.insert("R02".into(),"夜班前台".into());
    s.round = 10;
    for id in ["R01","R02"] {
        let p = prompt(&s,&src,&log,id);
        assert_eq!(p,prompt(&s,&src,&EventBuilder::default(),id));
        assert_eq!(p.contains("实收两元"),id=="R01");
        assert_eq!(p.contains("老魏自称已还钱"),id=="R02");
        assert_eq!(p.contains("听说  老魏：“钱我早还了。”"),id=="R02");
        for leak in ["半张收据",key,"未公开的结局","亲验  老魏"] { assert!(!p.contains(leak),"{leak}"); }
    }
}

#[test]
fn the_actual_inn_promise_and_handoff_belong_to_different_people() {
    let (mut s,src) = inn();
    let mut log = EventBuilder::default();
    for room in s.scene_by_character.values_mut() { *room = "行李房".into(); }
    s.phase = Phase::RoundEnd;
    s.clues.get_mut("R01").unwrap().push("许过整衣".into());
    let air = |s:&EngineState, log:&mut EventBuilder, id:&str| {
        let incident = s.keeper_catalog.worlds["零点退房"].incidents.iter().find(|i|i.beat_id==id).unwrap();
        let mut payload = json!({"scene_id":incident.room(), "narration":incident.fallback_narration});
        crate::drama::field_record(s,&mut payload,&incident.note,&incident.memory_key);
        log.push("KeeperBeatPlayed",Some("keeper"),None,payload,"public","program",s.round,id,0);
    };
    air(&s,&mut log,"宿_衣约");
    remember_round(&mut s,&log.entries);
    assert!(prompt(&s,&src,&log,"R03").contains("沈九答应骆琴"));
    s.round = 9;
    for id in ["R01","R02"] {
        log.push("WorldAdvanced",Some(id),None,json!({"scene_from":"行李房","scene_to":"十七号柜"}),
            "public","program",9,"walk",0);
        s.scene_by_character.insert(id.into(),"十七号柜".into());
    }
    s.round = 10;
    s.clues.get_mut("R02").unwrap().push("交还旧衣".into());
    air(&s,&mut log,"宿_反悔");
    remember_round(&mut s,&log.entries);
    let mut s=save(&s);
    s.round=58;
    let here=prompt(&s,&src,&log,"R01");
    let away=prompt(&s,&src,&log,"R03");
    assert!(here.contains("沈九曾有条件许衣给骆琴") && here.contains("大孟把衣服递进右柜"));
    assert!(!here.contains("沈九答应骆琴") && !here.contains("大孟答应骆琴"));
    assert!(away.contains("沈九答应骆琴") && !away.contains("大孟把衣服递进右柜"));
    for key in ["许过整衣","交还旧衣","〔经手·","memory_key"] {
        assert!(!here.contains(key) && !away.contains(key));
    }
}

#[test]
fn linked_gauges_show_live_values_without_attributing_remote_actions() {
    let (mut s,src)=inn();
    s.world=serde_json::from_str(include_str!("../../../../data/season06/锈海擂台.json")).unwrap();
    let script=serde_json::from_str(include_str!("../../../../data/season06/keeper/锈海擂台.json")).unwrap();
    s.keeper_catalog.worlds.insert("锈海擂台".into(),script);
    s.reset_for_next_cycle(&s.characters.clone());
    s.phase=Phase::RoundEnd;
    s.scene_by_character.insert("R03".into(),"双角拳台".into());
    let mut log=EventBuilder::default();
    assert!(s.apply_effect("progress:蓝钟存气=2","R02",&mut log,"here").is_empty());
    remember_round(&mut s,&log.entries);
    s.round=2;
    assert!(s.apply_effect("progress:蓝钟存气=-1","R03",&mut log,"away").is_empty());
    remember_round(&mut s,&log.entries);
    let mut s=save(&s);
    s.round=20;
    for who in ["R01","R02","R03"] {
        let p=prompt(&s,&src,&log,who);
        assert!(p.contains("当前仪表（以此为准） 蓝钟存气 = 1"));
        assert_eq!(p.contains("蓝钟存气从0格变为2格"),who!="R03");
        assert_eq!(p.contains("蓝钟存气从2格变为1格"),who=="R03");
        assert_eq!(p.contains("大孟操作时"),who=="R01");
        assert!(!p.contains("阿岚操作时"));
        assert_eq!(p,prompt(&s,&src,&EventBuilder::default(),who));
    }
}

#[test]
fn the_last_public_check_is_retained_without_turning_intentions_into_promises() {
    let (mut s,src)=inn();
    for place in s.scene_by_character.values_mut(){ *place="布草间".into(); }
    s.phase=Phase::RoundEnd;
    let mut log=EventBuilder::default();
    let task="撑住窗前那块布";
    log.push("ActionSubmitted",Some("R03"),None,json!({"action_id":task,"intent":"我答应了要替他做"}),
        "public","ai_intent",1,"other",0);
    for (actor, final_success) in [("R01",false),("R02",true)] {
        log.push("WorldAdvanced",Some(actor),None,json!({"scene_id":"布草间","story_action":true,
            "action_id":task,"action_name":task}),"public","program",1,"check",0);
        for (seq,ok) in [!final_success,final_success].into_iter().enumerate() {
            log.push("CheckResolved",Some(actor),None,json!({"action_id":task,"success":ok,
                "re_roll_index":seq,"rolls":[92831]}),"public","program",1,
                if seq==0 {"check"} else {"check-reroll"},0);
        }
    }
    remember_round(&mut s,&log.entries);
    let mut s=save(&s);
    s.round=15;
    let p=prompt(&s,&src,&EventBuilder::default(),"R03");
    assert!(p.contains("沈九动手尝试「撑住窗前那块布」，这次检定没过"));
    assert!(p.contains("大孟动手尝试「撑住窗前那块布」，这次检定通过"));
    assert!(!p.contains("92831") && !p.contains("我答应了") && !p.contains("你动手尝试"));
}

#[test]
fn crowded_action_prompt_shortens_old_entries_before_dropping_current_questions_and_answers() {
    let (mut state,src)=inn();
    let mut log=EventBuilder::default();
    for r in 1..=12 {
        record(&mut log,r,"夜班前台",&format!("程序主题{r}"),
            &format!("第{r}号收据在柜台。{}", "经手人把收据放在铜盘下。".repeat(3)));
    }
    state.round=42;
    let mut speaker_log=EventBuilder::default();
    let q=speaker_log.push("CommunicationSent",Some("R01"),None,
        json!({"kind":"public","body":"于灯，上面这张票是什么时候开的？"}),
        "public","ai_intent",42,"ask",0);
    speaker_log.push("KeeperBeatPlayed",Some("keeper"),None,json!({"scene_id":"夜班前台",
        "story_turn":"answer","narration":"笔尖停下了。\n于灯：“去年立冬。”",
        "npc_name":"于灯","npc_line":"去年立冬。"}),"public","program",42,"answer",0);
    speaker_log.entries.last_mut().unwrap().parent_event_id=Some(q.event_id);
    speaker_log.push("CommunicationSent",Some("R02"),Some("R01"),
        json!({"kind":"private","body":"请把票拿稳，别给他。"}),"private","ai_intent",42,"whisper",0);
    let ask = |s:&EngineState,e:&EventBuilder| {
        let ctx=RoleContext::from_events(s,"R01",CallType::Action,0,&e.entries);
        let req=src.build_request(&ctx).unwrap().0;
        let cost=maingodspace_ai::estimate_tokens(&req.system_prompt)+maingodspace_ai::estimate_tokens(&req.user_prompt);
        assert!(cost<=s.constants.context.input_token_limit);
        (req.user_prompt,cost)
    };
    let (_,floor)=ask(&state,&speaker_log);
    state.constants.context.input_token_limit=floor+295;
    for _ in 0..12 { state.character_mut("R01").unwrap().memories.push(json!("陈年旧事".repeat(30))) }
    log.entries.extend(speaker_log.entries);
    let (p,_)=ask(&state,&log);
    assert!((1..12).contains(&p.matches("轮·记事").count()));
    assert!(p.contains("第12号收据在柜台"));
    assert_eq!(p.matches("去年立冬").count(),1);
    assert!(p.find("上面这张票是什么时候开的").unwrap()<p.find("去年立冬").unwrap());
    assert!(p.contains("请把票拿稳，别给他。") && !p.contains("程序主题"));
}

#[test]
fn a_question_a_denial_or_a_conditional_is_not_a_promise_even_if_the_action_follows() {
    let (s,src)=inn();
    for line in ["要我来把底单揣进内袋？", "我没说我来把底单揣进内袋。", "若你不去，我来把底单揣进内袋。"] {
        let mut s=s.clone();
        let mut log=opening(&mut s);
        log.push("CommunicationSent",Some("R02"),None,json!({"body":line,"kind":"public"}),
            "public","ai_intent",1,"said",0);
        log.push("WorldAdvanced",Some("R02"),None,json!({"story_action":true,"scene_id":"夜班前台",
            "action_id":"把底单揣进内袋","action_name":"把底单揣进内袋"}),"public","program",1,"done",0);
        s.phase=Phase::RoundEnd;
        remember_round(&mut s,&log.entries);
        s.round=7;
        let p=prompt(&s,&src,&log,"R01");
        assert!(p.contains("大孟动手尝试") && !p.contains("说了就动手") && !p.contains("大孟答应"));
    }
}

#[test]
fn assignment_replaces_the_objective_list_and_speech_never_sees_the_action_menu() {
    let (mut s, src) = inn();
    let log = opening(&mut s);
    let intro: Value = serde_json::from_str(include_str!("../../../../data/season06/intros/零点退房.json")).unwrap();
    let task = intro["question"].as_str().unwrap();
    let goal = s.world.objectives.iter_mut().find(|obj| !obj.hidden).unwrap();
    goal.description = "未来的车号与失踪者身份".into();
    let script = s.keeper_catalog.worlds.get_mut("零点退房").unwrap();
    script.assignment.clear();
    assert!(prompt(&s, &src, &log, "R01").contains("未来的车号"));
    s.keeper_catalog.worlds.get_mut("零点退房").unwrap().assignment = task.into();
    for stage in [CallType::Communication, CallType::PrivateReply, CallType::Action] {
        let p = phase_prompt(&s,&src,&log,"R01",stage);
        assert_eq!(p.matches(task).count(),1);
        assert!(!p.contains("未来的车号") && !p.contains("弄清隔帘领物") && !p.contains("同轮主动发言同时发生"));
        assert_eq!(p.contains("分工建议"), stage == CallType::Action);
        assert_eq!(p.contains("把票对在缺口上"), stage == CallType::Action);
    }
}

#[test]
fn two_to_six_speakers_rotate_independently_by_room_after_load_and_loss() {
    let (mut s, src) = inn();
    let log = opening(&mut s);
    for i in 4..=6 {
        let mut c = s.characters[0].clone();
        c.id = format!("REC-0{i}");
        c.name = format!("乘客{i}");
        s.scene_by_character.insert(c.id.clone(), "夜班前台".into());
        s.characters.push(c);
    }
    let ids = s.characters.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    for size in 2..=6 {
        s.lineup = ids[..size].to_vec();
        for r in 1..=size {
            s.round = r as u32;
            let (first, rest) = communication_waves(&s, &s.alive_character_ids());
            assert_eq!(first, [ids[r-1].clone()]);
            assert_eq!(rest.len(), size - 1);
            for who in &s.lineup {
                let p = prompt(&s,&src,&log,who);
                assert_eq!(p.contains("这轮你先开口"), first.contains(who));
                assert!(p.contains("没新话就沉默"));
                if rest.contains(who) {
                    assert!(p.contains(&format!("你是{}。没人点名问你", s.character(who).unwrap().name)));
                    assert!(!p.contains("轮到你接话") && !p.contains("手边有别人没提过的细节吗"));
                }
            }
        }
    }
    s.round = 1;
    for id in &ids[3..] { s.scene_by_character.insert(id.clone(), "行李房".into()); }
    let mut s = save(&s);
    let roles = s.alive_character_ids();
    assert_eq!(communication_waves(&s, &roles).0, [ids[0].clone(),ids[3].clone()]);
    s.character_mut(&ids[0]).unwrap().alive = false;
    s.character_mut(&ids[3]).unwrap().status.hp = 0;
    assert_eq!(communication_waves(&s, &s.alive_character_ids()).0, [ids[1].clone(),ids[4].clone()]);
    assert!(!prompt(&s,&src,&log,&ids[4]).contains("于灯说话"));
}

#[test]
fn a_named_listener_answers_before_asking_and_does_not_answer_twice() {
    let (mut s, src) = inn();
    let mut log = opening(&mut s);
    let query = "大孟，你看清是谁推的箱子了吗？";
    let say = |s:&EngineState,log:&mut EventBuilder,who:&str,line:&str|
        crate::events::public_words(s,log,who,line,"speech");
    assert!(!prompt(&s,&src,&log,"R02").contains(query));
    say(&s,&mut log,"R01",query);
    let second = prompt(&s,&src,&log,"R02");
    assert!(second.contains("这轮沈九公开点名问你") && second.contains("先回答点你名的人"));
    assert_eq!(second.matches(query).count(),1);
    assert!(!second.contains("刚听到于灯说话"));
    assert!(!prompt(&s,&src,&log,"R03").contains("点名问你"));
    s.round = 2;
    let deferred = prompt(&s,&src,&log,"R02");
    assert!(deferred.contains("上轮沈九公开点名问你") && !deferred.contains("你先开口"));
    s.round = 1;
    say(&s,&mut log,"R02","沈九，我只看见一只手，没看清是谁。");
    s.round = 2;
    let answered = prompt(&s,&src,&log,"R02");
    assert!(!answered.contains("上轮沈九公开点名问你") && answered.contains("这轮你先开口"));
    say(&s,&mut log,"R02","沈九，箱底沾的是什么？");
    let p = prompt(&s,&src,&log,"R01");
    assert!(p.contains("这轮大孟公开点名问你") && p.contains("箱底沾的是什么"));
}

#[test]
fn repeated_hotel_lines_and_questions_are_quiet_but_disagreement_survives() {
    let (mut s, _) = inn();
    let mut log = opening(&mut s);
    let repeats = |s:&EngineState, log:&EventBuilder, id:&str, line:&str| {
        let ctx = RoleContext::from_events(s,id,CallType::Communication,0,&log.entries);
        redundant_public(&ctx,line)
    };
    let claim = "于灯，箱子是从柜底推出来的，不是我们的。";
    let ask = "于灯，隔帘领东西到底认票还是认房牌？";
    assert!(!repeats(&s,&log,"R01",claim));
    assert!(repeats(&s,&log,"R01","慢着。我帮你们把包搬上车的。你们哪来的箱子？"));
    assert!(repeats(&s,&log,"R02","于灯，箱子是谁推的？"));
    assert!(!repeats(&s,&log,"R02","沈九，你怎么知道是从柜底推出来的？"));
    crate::events::public_words(&s,&mut log,"R01",claim,"claim");
    assert!(repeats(&s,&log,"R02",claim));
    assert!(repeats(&s,&log,"R03","于灯，箱子从柜底推出来，不是我们的！"));
    assert!(!repeats(&s,&log,"R03","于灯，箱子是从柜底推出来的，是我们的。"));
    assert!(!repeats(&s,&log,"R03","我不信，票上明明写了咱们的房号。"));
    s.round = 2;
    assert!(!repeats(&s,&log,"R02",ask));
    crate::events::public_words(&s,&mut log,"R02",ask,"ask");
    assert!(repeats(&s,&log,"R03",ask));
    s.round = 3;
    assert!(repeats(&s,&log,"R02",ask));
    assert!(repeats(&s,&log,"R03","于灯，隔帘领东西究竟认票还是认房牌？"));
    assert!(!repeats(&s,&log,"R03","石满，隔帘领东西究竟认票还是认房牌？"));
    assert!(!repeats(&s,&log,"R03","于灯，隔帘领东西认房牌的话，票交给谁？"));
    s.scene_by_character.insert("R03".into(), "行李房".into());
    assert!(!repeats(&s,&log,"R03",ask));
    log.push("CycleStarted",None,None,json!({}),"public","program",1,"next",0);
    assert!(!repeats(&s,&log,"R02",ask));
}

#[test]
fn a_silent_or_unreachable_cast_member_never_lends_their_voice_to_the_script() {
    let (mut s, _) = inn();
    let mut log = opening(&mut s);
    log.push("CommunicationSent",Some("R02"),Some("R01"),
        json!({"kind":"private","body":"沈九，你那儿能看见吗？"}),"private","ai_intent",1,"letter",0);
    let mut cast = RoutedAiSource::with_cast("零点退房", |_| Err("unconfigured".into()));
    for stage in [CallType::Communication, CallType::PrivateReply, CallType::Action] {
        let ctx = RoleContext::from_events(&s,"R01",stage,0,&log.entries);
        assert_eq!(speaking::silent(&ctx,r#"{"communication":null,"action":null}"#),
            stage == CallType::Communication);
        for raw in ["{}", r#"{"action":null}"#, r#"{"communication":null}"#,
            r#"{"communication":null,"action":null,"refusal":true}"#, "没话说"] {
            assert!(!speaking::silent(&ctx,raw));
        }
        for reason in [None, Some("request_timeout"), Some("network_error")] {
            let local = cast.local_decision(&ctx, reason).unwrap();
            assert_eq!(local.reason,reason.unwrap_or("provider_unconfigured"));
            if stage == CallType::Action {
                assert!(matches!(local.payload, ScriptPayload::Action(a) if a.action_id == "把票对在缺口上"));
            } else {
                assert!(matches!(local.payload, ScriptPayload::Skip));
            }
        }
    }
}

#[test]
fn fallback_actions_leave_evidence_but_cannot_earn_a_reputation_for_keeping_promises() {
    let (s, src) = inn();
    for (event,stage,retried,credited) in [
        ("AIRequestCancelled","action",false,false),
        ("AIRequestTimedOut","action",false,false),
        ("ActionRejected","action",false,false),
        ("ActionRejected","communication",false,true),
        ("ActionRejected","action",true,true),
    ] {
        let mut s = s.clone();
        let mut log = EventBuilder::default();
        log.push("CommunicationSent", Some("R02"), None,
            json!({"kind":"public","body":"我来把底单揣进内袋。"}), "public","ai_intent",1,"promise",0);
        log.push(event, Some("R02"), None, json!({"stage":stage,"fallback":"script","error":"network_error"}),
            "public","system",1,"source",0);
        if retried {
            log.push("AIRequestDispatched",Some("R02"),None,json!({"stage":"action"}),
                "public","program",1,"retry",0);
        }
        log.push("WorldAdvanced",Some("R02"),None,json!({"scene_id":"夜班前台","story_action":true,
            "action_id":"把底单揣进内袋","action_name":"把底单揣进内袋"}),"public","program",1,"done",0);
        log.push("WorldFactChanged",Some("R02"),None,json!({"scene_id":"夜班前台","story_clue":true,
            "clue_id":"票角","field_note":"内袋里有张票。"}),"public","program",1,"done",0);
        s.phase = Phase::RoundEnd;
        remember_round(&mut s,&log.entries);
        let mut restored = save(&s);
        restored.round = 9;
        let blank = EventBuilder::default();
        let p = prompt(&restored,&src,&blank,"R01");
        assert!(p.contains("大孟动手尝试「把底单揣进内袋」"));
        assert!(!p.contains("network_error") && !p.contains("内袋里有张票"));
        assert!(prompt(&restored,&src,&blank,"R02").contains("内袋里有张票"));
        restored.reset_for_next_cycle(&restored.characters.clone());
        let next = prompt(&restored,&src,&blank,"R01");
        assert_eq!(next.contains("当着你的面办过1件事"),credited,"{event}/{stage}");
        assert_eq!(next.contains("1次说了就动手"),credited,"{event}/{stage}");
        assert!(!next.contains("把底单揣进内袋") && !next.contains("network_error"));
    }
}

#[test]
fn the_ninth_station_fits_six_speakers_all_five_choices_and_twelve_witnessed_notes() {
    let (mut s,src) = inn();
    s.world = serde_json::from_str(include_str!("../../../../data/season06/沉城第九站.json")).unwrap();
    let mut script: crate::keeper::KeeperWorld =
        serde_json::from_str(include_str!("../../../../data/season06/keeper/沉城第九站.json")).unwrap();
    let intro: Value = serde_json::from_str(include_str!("../../../../data/season06/intros/沉城第九站.json")).unwrap();
    script.assignment = intro["question"].as_str().unwrap().into();
    let beat = script.beats.iter().find(|b| b.beat_id == "城_九选").unwrap().clone();
    s.keeper_catalog.worlds.insert("沉城第九站".into(), script);
    for (i, name) in ["江平川","温青禾","林小满"].into_iter().enumerate() {
        let mut c = s.characters[1].clone();
        c.id = format!("REC-0000007{i}-01");
        c.name = name.into();
        s.characters.push(c);
    }
    s.reset_for_next_cycle(&s.characters.clone());
    s.lineup = s.characters.iter().map(|c| c.id.clone()).collect();
    for id in &s.lineup { s.scene_by_character.insert(id.clone(), "第九站".into()); }
    s.round = 48;
    s.phase = Phase::Action;
    s.keeper_fired.push(beat.beat_id.clone());
    s.clues.get_mut("R01").unwrap().extend(["取分镜".into(),"同伴肯守".into()]);
    for room in ["屋顶邮局","第九站"] { s.facts.insert(format!("{room}:接通镜面"),json!(7)); }
    let mut log = EventBuilder::default();
    for r in 1..=11 {
        record(&mut log,r,"第九站",&format!("收据{r}"),
            &format!("第{r}张收据记着借走灯油的日期，程杏说会在天亮之前归还一盏灯。"));
    }
    log.push("WorldFactChanged",Some("R01"),None,json!({"scene_id":"第九站","story_clue":true,
        "clue_id":"私有记号","field_note":"在练习本的折页里看见一只纸鸭，针眼还印在封面上。"}),
        "public","program",24,"found",0);
    let mut p = json!({"scene_id":"第九站","narration":beat.fallback_narration,
        "memory_key":beat.memory_key,"field_note":beat.note});
    beat.npc.as_ref().unwrap().speak(&s,&mut p);
    log.push("KeeperBeatPlayed",Some("keeper"),None,p,"public","program",48,"now",0);
    let replies = [
        "我总觉得有一段路算了两遍，咱们一路点了几次灯，谁还记得上一次是什么时候？",
        "我愿意搭把手，省下来的油谁也别抢先拿，留给最后一个过来的人。",
        "别急着动手。我想先看看那些留在屋里的人，他们自己到底愿不愿意走。",
        "我不信只有一条路，刚才谁在后面喊我？要真有人跟着，得把话问明白。",
        "从这儿看不清，我再往前走一点。你们先等等，谁都别替我做决定。",
        "我把能借出去的东西全摆这儿了。拿走多少，回头你得照样还给我。",
    ];
    for (id, line) in s.lineup.iter().zip(replies) {
        crate::events::public_words(&s,&mut log,id,line,"live");
    }
    let prompt = phase_prompt(&s,&src,&log,"R01",CallType::Action);
    assert_eq!(prompt.matches("轮·记事").count(),12);
    assert!(prompt.contains("第1张收据") && prompt.contains("针眼还印在封面上"));
    assert!(prompt.contains("当前仪表（以此为准） 接通镜面 = 7"));
    assert!(prompt.contains("装分镜，让两边各亮四分钟") && prompt.contains("暂且封炉，重搭一条小灯路"));
    assert_eq!(prompt.matches("」或「").count(),4);
    for line in replies { assert_eq!(prompt.matches(line).count(),1); }
}

#[test]
fn the_axle_has_one_suggested_handler_but_remains_legal_for_both_teammates() {
    let (mut s,src) = inn();
    s.world = serde_json::from_str(include_str!("../../../../data/season06/沉城第九站.json")).unwrap();
    let script = serde_json::from_str(include_str!("../../../../data/season06/keeper/沉城第九站.json")).unwrap();
    s.keeper_catalog.worlds.insert("沉城第九站".into(),script);
    s.reset_for_next_cycle(&s.characters.clone());
    s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
    s.round = 47;
    s.phase = Phase::Action;
    s.keeper_fired.push("城_九班".into());
    s.clues.get_mut("R01").unwrap().push("程拿单".into());
    for id in &s.lineup { s.scene_by_character.insert(id.clone(),"第九站".into()); }
    let mut log = EventBuilder::default();
    crate::events::public_words(&s,&mut log,"R01","宋禾，这张还灯单上，要还的是哪盏灯？","q");
    crate::events::public_words(&s,&mut log,"R02","我在屋顶借过灯油，程杏那时候答应天亮前还一盏灯。是不是这张单，不知道。","a");
    let axle = "把邮车的轮轴换到炉边";
    let pair = |s:&EngineState,log:&EventBuilder,who:&str| {
        let ctx = RoleContext::from_events(s,who,CallType::Action,0,&log.entries);
        let (req,spec,_) = src.build_request(&ctx).unwrap();
        assert!(spec.legal_action_ids.iter().any(|id| id == axle));
        assert!(req.user_prompt.contains("R01 可负责「照着拓片念出值夜的代价」或「把邮车的轮轴换到炉边」只选其一"));
        assert!(!req.user_prompt.contains("R02 可负责") && !req.user_prompt.contains("可提醒风险"));
        let advise = req.user_prompt.contains("本轮建议你选 observe");
        assert_eq!(advise, who == "R02" && spec.legal_action_ids.iter().any(|id| id == "observe"));
        if advise { assert_eq!(spec.legal_action_ids[0],"observe"); }
        req.user_prompt
    };
    pair(&s,&log,"R01");
    let other = pair(&s,&log,"R02");
    log.push("ActionSubmitted",Some("R01"),None,json!({"action_id":axle,"intent":"没说出的决定"}),
        "public","ai_intent",47,"sealed",0);
    assert_eq!(other,pair(&s,&log,"R02"));
    s.world.scenes.iter_mut().find(|r| r.scene_id=="第九站").unwrap()
        .legal_actions.retain(|a| a.action_id!="observe");
    pair(&s,&log,"R02");
}
