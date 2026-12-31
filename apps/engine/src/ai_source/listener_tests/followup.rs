//! 同一句问话对收话人、旁听者和另一间屋子里的人应有不同的含义。
use super::*;

fn local_room() -> EngineState {
    let mut s = room();
    s.keeper_catalog.worlds.get_mut("测试站").unwrap().witnesses.insert(
        "周师傅".into(),
        crate::keeper::Witness {
            seat: "witness_desk".into(),
            background: "快递员".into(),
            unknown: String::new(),
        },
    );
    s
}

#[test]
fn a_third_sentence_question_keeps_both_reasons_and_only_the_addressee_answers() {
    let mut s = local_room();
    let long = "沈九，我看了录像。升吊杆的时候木槌没动，铅坠从背后敲了锣。你那边看见什么了？";
    for line in [long, "沈九，我看了录像，升吊杆的时候木槌没动，铅坠从背后敲了锣。你那边看见什么了？",
        "沈九，我在楼上听到有人喊“你在哪儿？”。那是昨晚的录像。你刚才听到了吗？"] {
        let mut log = EventBuilder::default();
        crate::events::public_words(&s, &mut log, "R02", line, "question");
        log.entries[0].payload["dialogue_opening"] = json!(true);
        let mine = view(&s, &log, "R01", CallType::Communication);
        assert!(mine.contains(&format!("大孟公开点名问你「{line}」")));
        assert!(mine.contains("同伴点了你") && !mine.contains("没人点名问你"));
        assert_eq!(mine.matches(line).count(), 1);
        assert!(view(&s, &log, "R03", CallType::Communication).contains("等沈九开口"));
        s.round += 1;
        assert!(view(&s, &log, "R01", CallType::Communication).contains("上轮大孟公开点名问你"));
        s.round -= 1;
        crate::events::public_words(&s, &mut log, "R01", "大孟，我看见柜底有一根转轴。", "reply");
        assert_eq!(log.entries[1].parent_event_id.as_ref(), Some(&log.entries[0].event_id));
        assert!(!view(&s, &log, "R01", CallType::Communication).contains("公开点名问你"));
    }
    s.scene_by_character.insert("R01".into(), OTHER.into());
    let mut log = EventBuilder::default();
    crate::events::public_words(&s, &mut log, "R02", long, "remote");
    let far = view(&s, &log, "R01", CallType::Communication);
    assert!(!far.contains("铅坠") && !far.contains("公开点名问你"));
}

#[test]
fn a_new_listener_or_a_quoted_question_does_not_summon_the_first_person() {
    let s = local_room();
    for text in [
        "沈九，我看了录像。阿岚，我听见锣响了。你看清是谁敲的了吗？",
        "沈九，我听见声音了。周师傅，您见到来取件的人了吗？",
        "沈九，我听见声音了。周师傅，我刚才一直在外头。您见到来取件的人了吗？",
        "沈九，我看见你去了楼上。后来灯就灭了。你那边的门当时还开着。",
        "沈九，你去过楼上。那时灯还没灭。我当时就站在楼梯口。",
        "沈九，绳子都断了。柜子倒在地上。难道它还能自己爬起来？",
        "沈九，灯都灭了。声音也停了。你难道还要我闭着眼认人吗？",
        "沈九，监控里那人说：“你去楼上看看。你看见什么了？”",
        "有人在问“沈九，你那边看见什么了？”我没听清是谁。",
    ] {
        let mut log = EventBuilder::default();
        crate::events::public_words(&s, &mut log, "R02", text, "heard");
        let p = view(&s, &log, "R01", CallType::Communication);
        assert!(!p.contains("公开点名") && !p.contains("大孟在问你"), "{text}");
        if text.contains("阿岚") {
            assert!(p.contains("等阿岚开口"));
            assert!(view(&s, &log, "R03", CallType::Communication).contains("大孟公开点名问你「阿岚"));
        }
        if text.contains("周师傅") { assert!(p.contains("等周师傅开口")); }
    }
}

#[test]
fn reunion_requires_a_real_split_and_expires_when_the_group_moves_together() {
    let mut s = local_room();
    let (south, north, pier, landing) = ("南岸码头", "北岸码头", "江心趸船", "下游老渡口");
    for id in [south, north, pier, landing] {
        let mut place = s.world.scenes[0].clone();
        place.scene_id = id.into();
        place.name = id.into();
        s.world.scenes.push(place);
    }
    let travel = |s: &mut EngineState, log: &mut EventBuilder, dest: &str| {
        for id in &s.lineup {
            log.push("WorldAdvanced", Some(id), None,
                json!({"scene_id":s.scene(id).scene_id, "broadcast":["靠岸了。"]}),
                "public","program",s.round,"room",0);
        }
        for id in &s.lineup {
            log.push("WorldAdvanced", Some(id), None, json!({"scene_from":s.scene(id).scene_id,"scene_to":dest}),
                "public","program",s.round,"walk",0);
            s.scene_by_character.insert(id.clone(), dest.into());
        }
        s.round += 1;
        for id in &s.lineup {
            log.push("WorldAdvanced", Some(id), None, json!({"scene_id":dest,"broadcast":["甲板。"]}),
                "public","program",s.round,"arrive",0);
        }
        log.push("KeeperBeatPlayed",Some("keeper"),None,
            json!({"scene_id":dest,"floor":"partners","narration":"船靠岸了。"}),
            "public","program",s.round,"talk",0);
    };
    for (n, split) in [(1,false),(2,false),(2,true),(3,true)] {
        s.lineup = ["R01","R02","R03"][..n].iter().map(|id|id.to_string()).collect();
        s.round = 1;
        let mut log = EventBuilder::default();
        for id in &s.lineup {
            s.scene_by_character.insert(id.clone(), if split && id=="R02" {north.into()} else {south.into()});
        }
        crate::events::public_words(&s,&mut log,"R01","南岸的船上有个红水桶。","south");
        travel(&mut s,&mut log,pier);
        let mut meetings = 0;
        for who in &s.lineup {
            let p = view(&s,&log,who,CallType::Communication);
            if p.contains("刚碰头") { meetings += 1; }
            if split && who == "R02" { assert!(!p.contains("红水桶")); }
        }
        assert_eq!(meetings, usize::from(split));
        travel(&mut s,&mut log,landing);
        for who in &s.lineup {
            let p = view(&s,&log,who,CallType::Communication);
            assert!(!p.contains("刚碰头") && !p.contains("另一组"));
        }
    }
}
