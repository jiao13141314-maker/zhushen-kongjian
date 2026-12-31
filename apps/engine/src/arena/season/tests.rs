//! 指定相同的上拍局面，分别兑现和毁约。走与密封选择开封后相同的裁定路径。
use super::*;
use super::super::{TEAMS,FREE};
use maingodspace_core::{innate::InnateRank,schema::load_data_dir};
use std::path::PathBuf;
use Move::*;

fn start(id:&str)->(EngineState,Match,Story){
    let data=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let d=load_data_dir(&data).unwrap();
    let world=serde_json::from_slice(&std::fs::read(data.join(format!("season06/{id}.json"))).unwrap()).unwrap();
    let mut s=EngineState::new(d.constants,d.rules,world,d.characters);
    s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
    let mut g=Match::open(&s).unwrap();
    let story=g.season.take().unwrap();
    story.stats(&mut g,&mut s);
    (s,g,story)
}

fn exchange(state:&mut EngineState,g:&mut Match,story:&mut Story,round:u32,moves:&[Move])->Turn {
    assert_eq!(moves.len(),g.players.len());
    state.round=round;
    let mut turn=Turn{round,moves:moves.to_vec(),results:moves.iter().map(|_|Outcome::default()).collect(),beats:vec![]};
    let mut events=EventBuilder::default();
    story.resolve(g,state,&mut events,"风止",&mut turn);
    turn
}

#[test]
fn gate_uses_the_initial_queue_and_ferry_reserves_a_real_second_route() {
    let (mut s,mut g,mut a)=start(TEAMS);
    a.seats[0].cargo=3;
    a.seats[1].cargo=2;
    a.seats[2].cargo=2;
    a.seats[3].cargo=3;
    exchange(&mut s,&mut g,&mut a,3,&[Guard,Guard,Guard,Guard]);
    assert_eq!((g.points(0),g.points(2)),(3,3));
    assert_eq!((a.seats[1].cargo,a.seats[2].cargo),(2,2));
    exchange(&mut s,&mut g,&mut a,4,&[Take,Pledge,Pledge,Take]);
    assert_eq!(a.saved,1);
    assert!(a.seats[1].pledge && a.seats[2].pledge);
    let west=a.seats[0].cargo;
    exchange(&mut s,&mut g,&mut a,5,&[Guard,Guard,Guard,Guard]);
    assert_eq!(a.saved,3);
    assert_eq!(g.points(0),3+west+3);
    assert_eq!(a.seats[1].kept,1);
}

#[test]
fn a_broken_ferry_promise_buys_one_extra_lamp_but_loses_the_third_worker_and_leaves_a_trace() {
    let play=|choice|{
        let(mut s,mut g,mut a)=start(TEAMS);
        a.saved=2;
        a.seats[2].kept=1;
        a.seats[0].cargo=2;
        a.seats[0].pledge=true;
        exchange(&mut s,&mut g,&mut a,6,&[choice,Guard,Guard,Guard]);
        (s,g,a)
    };
    let (_,kept,a)=play(Guard);
    let (mut s,mut g,mut b)=play(Take);
    assert_eq!(g.points(0),kept.points(0)+1);
    assert_eq!((a.saved,b.saved),(3,2));
    assert!(b.seats[0].broken && b.traced(&g,2,0));
    exchange(&mut s,&mut g,&mut b,7,&[Take,Guard,Guard,Guard]);
    assert!(!b.traced(&g,2,0));
    assert!(b.seats[0].broken);
}

#[test]
fn two_signatures_require_both_a_prior_verification_and_a_complete_recording() {
    let play=|tracked,archive|{
        let(mut s,mut g,mut a)=start(FREE);
        a.archive=archive;
        a.seats[0].bands=1;
        a.seats[0].offers=Some(1);
        a.seats[1].bands=6;
        a.seats[1].trail=tracked;
        exchange(&mut s,&mut g,&mut a,6,&[Guard,Accept(0)]);
        assert_eq!(a.seats[0].bands,7);
        assert_eq!(a.seats[1].bands,7);
        assert_eq!(a.seats[0].partners,2);
        (a.turning,a.net,g.players[1].score)
    };
    assert_eq!(play(None,7),(false,Some(1),2));
    assert_eq!(play(Some(0),3),(false,Some(1),2));
    assert_eq!(play(Some(0),7),(true,None,3));
}

#[test]
fn attacking_an_open_recorder_steals_only_existing_fragments_and_never_shares_audio() {
    let (mut s,mut g,mut a)=start(FREE);
    a.seats[0].bands=2;
    a.seats[1].bands=4;
    a.seats[1].offers=Some(0);
    g.players[0].score=2;
    // 直接选用真实检定能命中的一个种子，不修改骰值或成功率。
    let mut landed=false;
    for seed in 1..=40 {
        let mut live:Match=serde_json::from_value(serde_json::to_value(&g).unwrap()).unwrap();
        let mut story:Story=serde_json::from_value(serde_json::to_value(&a).unwrap()).unwrap();
        let mut state=s.clone();
        state.seed=seed;
        let t=exchange(&mut state,&mut live,&mut story,5,&[Accept(1),Hit(0)]);
        if !t.results[1].hit {continue;}
        assert_eq!((live.players[0].score,live.players[1].score),(0,2));
        assert!(story.seats[1].broken && story.seats[1].exposed);
        assert_eq!((story.seats[0].bands,story.seats[1].bands),(2,4));
        landed=true;
        break;
    }
    assert!(landed);
    exchange(&mut s,&mut g,&mut a,5,&[Accept(1),Guard]);
    assert_eq!((g.players[0].score,g.players[1].score),(4,2));
    assert_eq!((a.seats[0].bands,a.seats[1].bands),(6,6));
}

#[test]
fn intact_gear_gap_and_living_ally_bonuses_only() {
    for world in [TEAMS,FREE] {
        let(mut s,mut g,a)=start(world);
        let original=g.players[0].power;
        let card=s.character_mut("R02").unwrap();
        card.personal_talents.push("PT_HUNTER_EYE".into());
        card.personal_talent_ranks.insert("PT_HUNTER_EYE".into(),InnateRank::S);
        card.equipment[0].damage_bonus+=24;
        card.status.max_hp=35;
        let before=g.players[1].power;
        let fresh=Match::open(&s).unwrap();
        assert_eq!(fresh.players[1].hp,39);
        a.stats(&mut g,&mut s);
        assert!(g.players[1].power>=before+24);
        assert_eq!(g.players[0].power,original+if world==TEAMS{2}else{0});
        g.players[1].hp=0;
        a.stats(&mut g,&mut s);
        assert_eq!(g.players[0].power,original);
        assert!(s.character("R02").unwrap().alive);
    }
}

#[test]
fn salvage_tracks_the_noise_source_independent_of_lead_or_health() {
    for (score,hp) in [(0,3),(8,14)] {
        let(mut s,mut g,mut a)=start(FREE);
        g.players[0].score=score;
        g.players[0].hp=hp;
        exchange(&mut s,&mut g,&mut a,3,&[Hit(1),Take]);
        assert_eq!(a.net,Some(0));
        let points=g.players[0].score;
        exchange(&mut s,&mut g,&mut a,4,&[Guard,Guard]);
        assert_eq!(g.players[0].score,points+1);
        assert_eq!(a.net,None);
    }
}
