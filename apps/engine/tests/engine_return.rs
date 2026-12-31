//! 生产目录的回归。覆盖主神空间、队员账本、补位、按本组队与竞技演出。
use maingodspace_core::{model::Phase, schema::load_data_dir};
use maingodspace_engine::{
    apply_player_command, arena, command::default_script_for_world, events::EventBuilder,
    intervention::{apply_intervention_timeout, prompt_death_if_needed}, project_ui,
    progression::{apply_progression_command as issue, apply_world_end_progression, load_progression_config, ProgressionCommand as P},
    run_world_with_options, schedule::VirtualClock, shop::resolve_shopping,
    state::{EngineState, WorldEndRecord}, CommandStatus, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};
use serde_json::json;
use std::{collections::BTreeMap,path::PathBuf,sync::Arc};

fn data()->PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn setup(world:&str)->EngineState {
    let d=load_data_dir(&data()).unwrap();
    let w=d.worlds.into_iter().find(|w|w.world_id==world).unwrap();
    let mut s=EngineState::new(d.constants,d.rules,w,d.characters);
    s.progression=load_progression_config(&data()).unwrap();
    s.seed=5;
    s.scenarios_played.push(world.to_owned());
    s
}

fn close(s:&mut EngineState,e:&mut EventBuilder,reason:&str) {
    s.phase=Phase::WorldEnd;
    s.world_ended=Some(WorldEndRecord{reason:reason.into(),dropped_reasons:vec![],round:s.round});
    apply_world_end_progression(s,e,"close");
}

#[test]
fn no_direct_purchase_and_no_repeated_spend_even_after_reload() {
    assert!(serde_json::from_value::<P>(json!({"type":"buy_shop_item","character_id":"R01","item_id":"SHOP_VEST"})).is_err());
    assert!(serde_json::from_value::<P>(json!({"type":"auto_shop","strategy":"survival","budget_percent":100})).is_err());
    let mut s=setup("无光的灯塔");
    let mut e=EventBuilder::default();
    assert!(!issue(&mut s,&mut e,&P::ResolveShopping,"attempt").accepted);
    s.character_mut("R02").unwrap().status.hp=1;
    close(&mut s,&mut e,"world_cleared");
    for c in &mut s.characters {c.personal_points=80;}
    let funds=s.treasury.clone();
    let bills=resolve_shopping(&mut s,&mut e,"space").unwrap();
    assert_eq!(bills.len(),3);
    assert_eq!(bills[0].purchases[0].item_id,"SHOP_SCOPE");
    assert_eq!(bills[1].purchases[0].item_id,"SHOP_VEST");
    assert_eq!(bills[2].purchases[0].item_id,"PT_FIELD_MEDIC");
    for receipt in &bills {
        assert_eq!(receipt.before-receipt.after,receipt.purchases.iter().map(|p|p.price).sum::<i32>());
        assert_eq!(s.character(&receipt.character_id).unwrap().personal_points,receipt.after);
        assert!(receipt.after>=0&&!receipt.reason.is_empty());
    }
    assert_eq!(s.treasury,funds);
    let mut restored=EngineState::from_snapshot(&s.to_snapshot(),s.constants.clone(),s.rules.clone(),s.world.clone()).unwrap();
    let n=e.entries.len();
    let cards=restored.characters.clone();
    for _ in 0..3 {
        assert_eq!(resolve_shopping(&mut restored,&mut e,"same").unwrap(),bills);
        assert_eq!(restored.characters,cards);
        assert_eq!(e.entries.len(),n);
    }
    assert_eq!(project_ui(&restored,&e).growth.shop_decisions,Some(bills));
    assert_eq!(e.entries.iter().filter(|e|e.event_type=="AutoShopCompleted").count(),1);
}

#[test]
fn shopping_tracks_injury_savings_and_bench_instead_of_forcing_a_purchase() {
    let mut s=setup("无光的灯塔");
    let mut e=EventBuilder::default();
    s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
    close(&mut s,&mut e,"world_cleared");
    s.character_mut("R01").unwrap().personal_points=26;
    s.character_mut("R02").unwrap().personal_points=80;
    s.character_mut("R03").unwrap().personal_points=500;
    let bills=resolve_shopping(&mut s,&mut e,"shop").unwrap();
    assert_eq!(bills.len(),2);
    assert!(bills[0].purchases.is_empty());
    assert_eq!(bills[0].before,bills[0].after);
    assert_eq!(bills[1].purchases[0].item_id,"SHOP_GAUNTLET");
    assert_eq!(s.character("R03").unwrap().personal_points,500);
}

#[test]
fn a_casualty_stays_in_the_archive_and_a_reserve_can_fill_a_pair() {
    let mut s=setup("无光的灯塔");
    let mut e=EventBuilder::default();
    s.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
    s.phase=Phase::Resolve;
    assert!(s.apply_effect("damage:99","R02",&mut e,"damage").is_empty());
    assert!(prompt_death_if_needed(&mut s,&mut e,"R02","prompt").is_some());
    apply_intervention_timeout(&mut s,&mut e,"R02","timeout");
    assert_eq!(s.deaths_this_world,1);
    assert_eq!(e.entries.iter().filter(|e|e.event_type=="CharacterDied").count(),1);
    close(&mut s,&mut e,"world_cleared");
    assert_eq!(s.memory_bodies.len(),1);
    assert_eq!(s.replacement_slots(),1);
    assert_eq!(s.party_for("闹鬼屋",None).unwrap(),vec!["R01","R03"]);
    assert!(s.party_for("闹鬼屋",Some(&["R01".into()])).is_err());
    assert!(s.party_for("闹鬼屋",Some(&["R01".into(),"R02".into()])).is_err());
    assert!(!issue(&mut s,&mut e,&P::SelectWorld{world_id:"闹鬼屋".into(),participant_ids:Some(vec!["R01".into()])},"wrong").accepted);
    assert_eq!(s.scenarios_played,vec!["无光的灯塔"]);
    assert_eq!(resolve_shopping(&mut s,&mut e,"shopping").unwrap().len(),1);
    assert!(issue(&mut s,&mut e,&P::SelectWorld{world_id:"闹鬼屋".into(),participant_ids:None},"next").accepted);
    assert_eq!(s.lineup,vec!["R01","R03"]);
    let previous=s.characters.clone();
    s.reset_for_next_cycle(&previous);
    let dead=s.character("R02").unwrap();
    assert!(!dead.alive && dead.status.hp==0);
    assert!(!s.in_lineup("R02"));
    assert!(s.shop_decisions.is_none()&&s.scenario_state.is_null());
    assert_eq!(s.memory_bodies.len(),1);
}

#[test]
fn no_money_full_wipe_at_level_one_can_reform_but_cannot_farm() {
    let mut s=setup("无光的灯塔");
    let mut e=EventBuilder::default();
    assert_eq!(s.replacement_slots(),0);
    for c in &mut s.characters {c.status.hp=0;c.alive=false;}
    close(&mut s,&mut e,"all_dead");
    s.treasury.vault_balance=0;s.treasury.run_available=0;
    assert_eq!(s.replacement_slots(),3);
    assert!(s.team_wipe_pending);
    let first=P::SelectWorld{world_id:"无光的灯塔".into(),participant_ids:None};
    assert!(!issue(&mut s,&mut e,&first,"empty").accepted);
    assert!(s.team_wipe_pending);
    let mut names=std::collections::BTreeSet::new();
    for (i,profile) in ["cautious","aggressive","empathetic"].iter().enumerate() {
        let offer=issue(&mut s,&mut e,&P::Recruit{tendency:profile.to_string()},"replace");
        assert!(offer.accepted,"{}",offer.message);
        assert_eq!(s.recruit_candidates.len(),3);
        let c=s.recruit_candidates[0].clone();
        assert!(names.insert(c.name.clone()));
        assert!(!c.name.starts_with("候选"));
        let hire=P::HireCandidate{candidate_id:c.id};
        assert!(issue(&mut s,&mut e,&hire,"hire").accepted);
        assert!(!issue(&mut s,&mut e,&hire,"again").accepted);
        assert_eq!(s.replacement_slots(),2-i);
        assert_eq!(s.treasury.vault_balance,0);
        assert_eq!(s.living_count(),i+1);
    }
    assert!(!issue(&mut s,&mut e,&P::Recruit{tendency:"cautious".into()},"extra").accepted);
    assert!(issue(&mut s,&mut e,&first,"reform").accepted);
    assert!(!s.team_wipe_pending);
    assert_eq!(s.lineup.len(),3);
    assert!(s.lineup.iter().all(|x|x.starts_with("REC-")));
    assert_eq!(s.memory_bodies.len(),3);
}

fn duel(base:&EngineState,seed:u64,size:usize,field:Option<&str>)->EngineState {
    let mut s=base.clone();
    s.seed=seed;
    let mut e=EventBuilder::default();
    if size==4 {
        s.growth.space_level=2;
        let mut extra=s.characters[0].clone();
        extra.id="arena-extra".into();extra.name="陆秋".into();
        s.characters.push(extra);
    }
    s.set_lineup(s.characters.iter().take(size).map(|c|c.id.clone()).collect()).unwrap();
    let command=|state:&EngineState,value:&str| PlayerCommand::RewriteFact{
        scene_id:state.world.starting_scene_id.clone(),fact_id:state.world.scenes[0].facts[0].fact_id.clone(),new_value:json!(value)
    };
    let block=if s.world.world_id==arena::TEAMS {"风止"} else {"停歇"};
    let early=command(&s,block);
    let funds=s.treasury.clone();
    assert_eq!(apply_player_command(&mut s,&mut e,&early,"early").status,CommandStatus::Rejected);
    assert_eq!(s.treasury,funds);
    let mut warnings=0;
    for round in 1..=12 {
        s.round=round;
        arena::step(&mut s,&mut e).unwrap();
        let n=e.entries.len();
        arena::step(&mut s,&mut e).unwrap();
        assert_eq!(n,e.entries.len());
        let view=arena::project(&s);
        let actors=view["players"].as_array().unwrap();
        assert_eq!(actors.len(),if s.world.world_id==arena::TEAMS{2*size}else{size});
        assert!(actors.iter().all(|p| p.get("order").is_none()&&p.get("aggression").is_none()&&p["hp"].as_i64().unwrap()>=0));
        let warning=view["incident"]["status"]=="omen";
        if warning {
            warnings+=1;
            assert_eq!(warnings,1);
            assert!(view.get("winner").is_none());
            if let Some(value)=field {
                let cmd=command(&s,value);
                assert_eq!(apply_player_command(&mut s,&mut e,&cmd,"weather").status,CommandStatus::Applied);
                let paid=s.treasury.clone();
                assert_eq!(apply_player_command(&mut s,&mut e,&cmd,"same").status,CommandStatus::Rejected);
                assert_eq!(paid,s.treasury);
            }
        }
        if view.get("winner").is_some(){break;}
    }
    assert!(arena::project(&s)["winner"].is_string());
    assert!(s.decide_world_end().is_some());
    assert!(s.characters.iter().all(|c|c.alive&&c.status.hp==c.status.max_hp));
    s
}

#[test]
fn incidents_are_rare_conditional_and_can_change_the_result_without_targeting_the_loser() {
    for (world,cap,block) in [(arena::TEAMS,3,"风止"),(arena::FREE,4,"停歇")] {
        let base=setup(world);
        let mut types=BTreeMap::new();
        let (mut seen,mut struck,mut changed)=(0,0,0);
        let mut example=None;
        for seed in 1..=512 {
            let size=2+(seed as usize%(cap-1));
            let s=duel(&base,seed,size,None);
            if s.scenario_state["outside"]["seen"]!=true { continue; }
            seen+=1;
            let other=duel(&base,seed,size,Some(block));
            if s.scenario_state["winner_id"]!=other.scenario_state["winner_id"] {
                changed+=1;
                if example.is_none(){example=Some((seed,size,s.scenario_state["winner"].clone(),other.scenario_state["winner"].clone()));}
            }
            if s.scenario_state["players"]!=other.scenario_state["players"] {struck+=1;}
            let event=&s.scenario_state["outside"]["notice"];
            if event["status"]=="struck" {
                *types.entry(event["title"].as_str().unwrap().to_string()).or_insert(0)+=1;
            }
        }
        println!("{world} seen {seen} effect {struck} changed {changed}, final={types:?}, example={example:?}");
        assert!(struck < seen && seen < 256 && changed>0);
    }
}

struct StopAt {rounds:u32,stop:u32}
impl PlayerCommandSink for StopAt {
    fn before_round_end(&mut self){self.rounds+=1;}
    fn should_suspend(&mut self)->bool {self.rounds>=self.stop}
    fn next_command(&mut self)->Option<PlayerCommand> {None}
}
#[test]
fn arena_checkpoint_and_resume_produce_one_winner_and_one_settlement() {
    let dir=std::env::temp_dir().join(format!("mgs-duel-{}-{}",std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    for world in [arena::TEAMS,arena::FREE] {
        let run=|save:bool,resume:bool,stop:u32|run_world_with_options(RunRequest{
            world_id:world.into(),seed:7,data_dir:data(),source:Box::new(default_script_for_world(world)),
            strict:true,clock:Arc::new(VirtualClock::new()),
        },RunOptions{save_dir:save.then(||dir.join(world)),resume,player_commands:Some(Box::new(StopAt{rounds:0,stop})),..Default::default()}).unwrap();
        let first=run(true,false,2);
        assert!(first.final_state.world_ended.is_none());
        let resumed=run(true,true,14);
        let full=run(false,false,14);
        assert_eq!(resumed.final_state.scenario_state,full.final_state.scenario_state);
        assert_eq!(resumed.final_state.treasury,full.final_state.treasury);
        assert_eq!(resumed.final_state.characters,full.final_state.characters);
        assert_eq!(resumed.events.entries.iter().filter(|e|e.event_type=="WorldEnded").count(),1);
        let view=project_ui(&resumed.final_state,&resumed.events);
        assert!(view.match_view["winner"].is_string());
        if world==arena::FREE {
            let bonuses:Vec<_>=resumed.events.entries.iter().filter(|e|e.event_type=="PersonalPointsAwarded"&&e.payload["victory_bonus"]==30).collect();
            assert_eq!(bonuses.len(),1);
            assert_eq!(bonuses[0].actor_id.as_deref(),resumed.final_state.scenario_state["winner_id"].as_str());
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
