use super::*;
use crate::command::{CallType,RoleContext};
use std::path::PathBuf;

fn load(seed:u64)->(EngineState,EventBuilder) {
    let data=maingodspace_core::schema::load_data_dir(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
    let world=serde_json::from_str(include_str!("../../../../data/season07/偷天换日.json")).unwrap();
    let book=serde_json::from_str(include_str!("../../../../data/season07/keeper/偷天换日.json")).unwrap();
    let mut s=EngineState::new(data.constants,data.rules,world,data.characters);
    s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
    s.keeper_catalog.worlds.insert(MALL.into(),book);
    s.seed=seed;
    crate::drama::opening(&mut s);
    assert!(active(&s));
    (s,EventBuilder::default())
}

fn restore(s:EngineState)->EngineState {
    let mut restored=EngineState::from_snapshot(&s.to_snapshot(),s.constants,s.rules,s.world).unwrap();
    restored.keeper_catalog=s.keeper_catalog;
    crate::drama::opening(&mut restored);
    restored
}

#[test]
fn witnesses_do_not_share_a_counter_or_learn_from_another_room(){
    let (mut s,mut events)=load(3);
    s.scene_by_character.insert("R02".into(),"中庭".into());
    witness(&mut s,"QA2",Some("保安岗"));
    let before=personal(&s,"R02").unwrap();
    resolve(&mut s,"R01","认人回头",&mut events,"trial").unwrap();
    let mut s=restore(s);
    resolve(&mut s,"R01","认人回头",&mut events,"after-load").unwrap();
    let me=personal(&s,"R01").unwrap();
    assert!(me.contains("已碎") && me.contains("第1轮") && me.contains("回头1次"));
    assert_eq!(personal(&s,"R02").unwrap(),before);
    assert_eq!(personal(&s,"R03"),None);
    let night=Night::load(&s).unwrap();
    assert_eq!(night.team["R01"].looks,[1]);
    assert!(night.team["R01"].seen.contains("QA2"));
    assert!(!visit(&s,"R02").unwrap().seen.contains("QA2"));
    assert_eq!(night.victim,DAUGHTER);
    assert_eq!(night.first_bay,FAR);
    assert_eq!(events.entries.iter().filter(|e|e.event_type=="KeeperBeatPlayed").count(),1);
}

#[test]
fn fourth_actual_look_cannot_spend_a_rescue_or_photo(){
    let (mut s,mut events)=load(0);
    for turn in 1..=3{
        s.round=turn;
        crate::events::public_words(&s,&mut events,"R01","咱们已经看了四次了。","rumor");
        resolve(&mut s,"R01","认人",&mut events,"look").unwrap();
        resolve(&mut s,"R01","认人",&mut events,"retry").unwrap();
        assert!(s.character("R01").unwrap().alive);
    }
    let mut s=restore(s);
    s.round=4;
    resolve(&mut s,"R01","认人回头",&mut events,"last").unwrap();
    let v=visit(&s,"R01").unwrap();
    assert_eq!(v.looks,[1,2,3,4]);
    assert!(!v.spent && v.turns.is_empty());
    assert!(test(&s,"碰过禁忌"));
    assert!(!s.character("R01").unwrap().alive);
    assert_eq!(s.character("R01").unwrap().status.hp,0);
    assert!(s.character("R02").unwrap().alive);
    assert_eq!(s.deaths_this_world,1);
    assert_eq!(s.death_override_used,0);
    assert!(s.handled_decision_ids.contains(&crate::intervention::decision_id_for(4,"R01")));
    assert_eq!(events.entries.iter().filter(|e|e.event_type=="CharacterDied"&&e.payload["irreversible"]==true).count(),1);
}

#[test]
fn an_unrecognized_body_can_move_once_and_cannot_be_hidden(){
    let mut entry=Victim::at("洗手池",false);
    assert!(!entry.carry("暗柜",true));
    assert_eq!(entry.moves,0);
    assert!(entry.carry("门口",false));
    assert!(!entry.carry("墙边",false));
    assert_eq!(entry.place,"门口");
    entry.known=true;
    assert!(entry.carry("墙边",false));
    assert!(entry.carry("暗柜",true));
    assert_eq!(entry.moves,3);
}

#[test]
fn incorrect_report_only_breaks_speakers_photo_and_never_counts_twice(){
    let (mut s,mut e)=load(0);
    assert!(resolve(&mut s,"R01","报:推床:赵霞",&mut e,"outside").is_err());
    for id in ["R01","R02"]{s.scene_by_character.insert(id.into(),"员工通道".into());}
    assert!(resolve(&mut s,"R01","报:推床:赵霞",&mut e,"before").is_err());
    resolve(&mut s,"R01","推床",&mut e,"find").unwrap();
    crate::events::public_words(&s,&mut e,"R01","推床上这位是赵霞。","guess");
    assert!(test(&s,"未认"));
    resolve(&mut s,"R01","报:推床:小满",&mut e,"wrong").unwrap();
    let mut s=restore(s);
    resolve(&mut s,"R01","报:推床:小满",&mut e,"same").unwrap();
    let me=visit(&s,"R01").unwrap();
    assert!(s.character("R01").unwrap().alive && me.spent);
    assert_eq!(me.claims,[(1,"小满".to_owned())]);
    let other=visit(&s,"R02").unwrap();
    assert!(!other.spent && other.claims.is_empty());
    assert!(test(&s,"未认"));
    s.round+=1;
    resolve(&mut s,"R02","报:推床:赵霞",&mut e,"correct").unwrap();
    assert!(test(&s,"已认") && test(&s,"有漏"));
    assert!(!visit(&s,"R02").unwrap().spent);
}

#[test]
fn handover_checks_all_four_cases_after_loading_without_rerolling(){
    for seed in 0..4{
        let (mut s,mut e)=load(seed);
        let case=Night::start(seed);
        s.scene_by_character.insert("R01".into(),"中庭".into());
        resolve(&mut s,"R01","见证",&mut e,"saw").unwrap();
        s.scene_by_character.insert("R01".into(),"监控室".into());
        resolve(&mut s,"R01","移走",&mut e,"moved").unwrap();
        s.scene_by_character.insert("R01".into(),"员工通道".into());
        resolve(&mut s,"R01","推床",&mut e,"bed").unwrap();
        resolve(&mut s,"R01",&format!("报:推床:{}",case.victim),&mut e,"first").unwrap();
        s.scene_by_character.insert("R01".into(),"卸货口".into());
        resolve(&mut s,"R01","停电",&mut e,"outage").unwrap();
        let mut s=restore(s);
        s.seed^=3;
        open(&mut s);
        resolve(&mut s,"R01","停电",&mut e,"repeat-outage").unwrap();
        let night=Night::load(&s).unwrap();
        assert_eq!(night.bodies[COBBLER].moves,1);
        assert_eq!(night.at("锁柜"),Some(case.victim.as_str()));
        let name=format!("报:{}:方师傅",case.first_bay);
        assert!(resolve(&mut s,"R01",&name,&mut e,"unseen").is_err());
        resolve(&mut s,"R01","查验",&mut e,"found").unwrap();
        assert!(test(&s,"有漏"));
        resolve(&mut s,"R01",&name,&mut e,"second").unwrap();
        assert!(test(&s,"齐了"));
        assert!(Night::load(&s).unwrap().bodies.values().all(|v|v.known && v.found));
    }
}

#[test]
fn local_only_uses_witnessed_evidence_and_the_rota_is_blind(){
    let (mut s,e)=load(0);
    // 两项互斥行动。改变他人私有经历不得将岗位或本人的选择交给另一人。
    let mut book=s.keeper_catalog.worlds[MALL].clone();
    book.inferences.insert("听岗亭的电话录音".into(),vec![Reason{seen:vec!["A01".into(),"A02".into()],weight:155}]);
    book.inferences.insert("先往方师傅家打电话".into(),vec![Reason{seen:vec!["hidden".into()],weight:155}]);
    book.recollections.insert("A02".into(),vec![Recollection{seen:vec!["A01".into()],line:"之前听见过。".into()}]);
    s.scene_by_character.insert("R02".into(),"中庭".into());
    witness(&mut s,"A01",Some("保安岗"));
    assert_eq!(recall(&s,"R01",&book,"A02"),None);
    s.scene_by_character.insert("R02".into(),"保安岗".into());
    s.keeper_fired.push("A02".into());
    crate::drama::remember(&mut s,"A02");
    witness(&mut s,"A02",Some("保安岗"));
    assert_eq!(recall(&s,"R01",&book,"A02").as_deref(),Some("之前听见过。"));
    assert_eq!(recall(&s,"R02",&book,"A02"),None);
    let choose=|s:&EngineState,who:&str|on_duty(&RoleContext::from_events(s,who,CallType::Action,0,&e.entries),&book);
    let action=choose(&s,"R01");
    assert!(matches!(&action,crate::command::ScriptPayload::Action(a) if a.action_id=="听岗亭的电话录音"),"{action:?}");
    let mut n=Night::load(&s).unwrap();
    n.team.entry("R02".into()).or_default().seen.insert("hidden".into());
    n.team.get_mut("R02").unwrap().spent=true;
    n.victim=DAUGHTER.into();
    n.first_bay=FAR.into();
    n.save(&mut s);
    assert_eq!(choose(&s,"R01"),action);
    assert_eq!(choose(&s,"R02"),crate::command::ScriptPayload::Skip);
    s.round=2;
    assert_eq!(choose(&s,"R01"),crate::command::ScriptPayload::Skip);
    assert!(matches!(choose(&s,"R02"),crate::command::ScriptPayload::Action(a) if a.action_id=="先往方师傅家打电话"));
}
