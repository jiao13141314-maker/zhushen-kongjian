//! 新数据仅覆盖测试临时目录。正式世界、玩家自动档与任何模型服务均不参与。
use std::{fs, path::{Path, PathBuf}, sync::{Arc,Mutex}, time::SystemTime};
use maingodspace_ai::{estimate_tokens,AiGateway,GatewayConfig,LiveRequest,LiveResponse,ProviderKind,Transport,TransportError};
use maingodspace_core::schema::{load_data_dir,validate_world};
use maingodspace_engine::{
    ai_source::{AiDecisionSource,RoutedAiSource}, arena::{self,TEAMS,FREE},
    command::{DecisionSource,default_script_for_world},events::EventBuilder,
    run_world_with_options,schedule::VirtualClock,state::EngineState,
    PlayerCommand,PlayerCommandSink,RunOptions,RunReport,RunRequest,
};
use serde_json::Value;

fn source()->PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn world(id:&str)->maingodspace_core::model::WorldData {
    serde_json::from_slice(&fs::read(source().join("season06").join(format!("{id}.json"))).unwrap()).unwrap()
}
fn make(id:&str)->EngineState {
    let data=load_data_dir(&source()).unwrap();
    let w=world(id);
    let errors=validate_world(&w,&data.rules);
    assert!(errors.is_empty(),"{errors:?}");
    EngineState::new(data.constants,data.rules,w,data.characters)
}

struct Temp(PathBuf);
impl Temp {
    fn overlay()->Self {
        let serial=SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        let root=std::env::temp_dir().join(format!("mgs-arena-{}-{serial}",std::process::id()));
        fs::create_dir(&root).unwrap();
        let tmp=Self(root);
        let data=tmp.0.join("data");
        for part in ["","characters","worlds","talents","skills","items","prompts","schema"] {
            let folder=source().join(part);
            if !folder.is_dir(){continue;}
            fs::create_dir_all(data.join(part)).unwrap();
            for entry in fs::read_dir(folder).unwrap() {
                let p=entry.unwrap().path();
                if p.is_file(){fs::copy(&p,data.join(part).join(p.file_name().unwrap())).unwrap();}
            }
        }
        for id in [TEAMS,FREE] {
            fs::copy(source().join(format!("season06/{id}.json")),data.join(format!("worlds/{id}.json"))).unwrap();
        }
        tmp
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        if self.0.parent()==Some(std::env::temp_dir().as_path()) &&
            self.0.file_name().unwrap().to_string_lossy().starts_with("mgs-arena-") {
            let _=fs::remove_dir_all(&self.0);
        }
    }
}

#[test]
fn staged_worlds_match_their_public_openings_and_old_rules_do_not_change_mid_match() {
    for id in [TEAMS,FREE] {
        let mut s=make(id);
        assert_eq!(s.world.world_id,id);
        assert_eq!(s.world.world_data_version,"2.0.0");
        let doc:Value=serde_json::from_slice(&fs::read(source().join(format!("season06/intros/{id}.json"))).unwrap()).unwrap();
        assert_eq!(doc["category"],"对抗");
        assert!((2..=4).contains(&doc["acts"].as_array().unwrap().len()));
        assert_eq!(doc["omen"]["fact"],s.world.scenes[0].facts[0].fact_id);
        for key in ["subtitle","genre","duration","difficulty","tip","synopsis","question"] {
            assert!(!doc[key].as_str().unwrap().is_empty());
        }
        s.world.world_data_version="1.0.0".into();
        let mut e=EventBuilder::default();
        arena::step(&mut s,&mut e).unwrap();
        assert!(s.scenario_state.get("season").is_none());
        let mut other=s.clone();
        other.world.world_data_version="2.0.0".into();
        s.round=2;
        other.round=2;
        arena::step(&mut s,&mut e).unwrap();
        arena::step(&mut other,&mut EventBuilder::default()).unwrap();
        assert_eq!(s.scenario_state,other.scenario_state);
    }
}

#[test]
fn every_lineup_reaches_a_single_verdict_and_public_traces_can_lead_to_both_turning_points() {
    for (id,limit) in [(TEAMS,3),(FREE,4)] {
        let base=make(id);
        let mut turned=0;
        let mut breach=0;
        let mut total=0;
        let mut count=0;
        let mut ready=0;
        let mut beyond_estimate=0;
        for n in 2..=limit {
            let mut group=base.clone();
            if n==4 {
                group.growth.space_level=2;
                let mut fourth=group.characters[0].clone();
                fourth.id="R04".into();fourth.name="陆秋".into();
                fourth.inborn_talent=group.progression.inborn.as_ref().unwrap()
                    .draw("cautious",7,1,0,&mut Default::default());
                group.characters.push(fourth);
                group.scene_by_character.insert("R04".into(),group.world.starting_scene_id.clone());
            }
            group.set_lineup(group.characters.iter().take(n).map(|c|c.id.clone()).collect()).unwrap();
            for seed in 1..=108 {
                let mut state=group.clone();
                state.seed=seed;
                let mut events=EventBuilder::default();
                let mut omens=0;
                for round in 1..=12 {
                    state.round=round;
                    arena::step(&mut state,&mut events).unwrap();
                    let before=events.entries.len();
                    arena::step(&mut state,&mut events).unwrap();
                    assert_eq!(before,events.entries.len());
                    let view=arena::project(&state);
                    assert!(view.get("season").is_none());
                    let players=view["players"].as_array().unwrap();
                    assert_eq!(players.len(),if id==TEAMS {n*2}else{n});
                    for p in players {
                        assert!(p["hp"].as_i64().unwrap()>=0 && p["score"].as_i64().unwrap()>=0);
                        for k in ["aggression","power","order","reading","offers","pending"] {assert!(p.get(k).is_none());}
                    }
                    omens+=usize::from(view["incident"]["status"]=="omen");
                    assert!(omens<=1);
                    if view["winner"].is_string() {break;}
                }
                assert!(state.scenario_state["winner_id"].is_string());
                assert!(state.decide_world_end().is_some());
                assert_eq!(state.scene_by_character,group.scene_by_character);
                for (a,b) in state.characters.iter().zip(&group.characters) {
                    assert_eq!(a.status,b.status);
                    assert_eq!(a.alive,b.alive);
                }
                let s=&state.scenario_state["season"];
                if s["turning"]==true {
                    turned+=1;
                    let episode=if id==TEAMS {"旧涵洞"}else{"第四路广播"};
                    assert_eq!(events.entries.iter().filter(|e|e.payload["title"]==episode).count(),1);
                    assert_eq!(s[if id==TEAMS{"saved"}else{"archive"}],if id==TEAMS {3}else{7});
                }
                breach+=u32::from(s["first_breach"].is_number());
                ready+=i32::from(events.entries.iter().any(|e|e.event_type=="TalentTriggered"));
                assert_eq!(events.entries.last().unwrap().payload["title"],if id==TEAMS {"收据的背面"}else{"请摘下耳机"});
                beyond_estimate+=u32::from(state.round>state.world.max_rounds);
                total+=state.round;count+=1;
            }
        }
        println!("{id} {count}场，总回合{total}，转折{turned}，背约{breach}，天赋生效{ready}");
        assert!(turned>0 && turned<count/3 && breach>0 && breach<count && ready>0);
        assert!(total>=count*7);
        assert!(beyond_estimate>0,"不得按预计演出长度腰斩对局");
    }
}

struct Stop(u32,u32);
impl PlayerCommandSink for Stop {
    fn before_round_end(&mut self){self.0+=1;}
    fn should_suspend(&mut self)->bool{self.0>=self.1}
    fn next_command(&mut self)->Option<PlayerCommand>{None}
}
fn run(dir:&Path,id:&str,seed:u64,source:Box<dyn DecisionSource>,options:RunOptions)->RunReport {
    run_world_with_options(RunRequest{world_id:id.into(),seed,data_dir:dir.to_owned(),
        clock:Arc::new(VirtualClock::new()),source,strict:true},options).unwrap()
}
#[test]
fn disk_restart_preserves_offers_tracks_ferry_and_one_reward() {
    let temp=Temp::overlay();
    for id in [TEAMS,FREE] {
        let folder=temp.0.join(id);
        let play=|resume,save,at| run(&temp.0.join("data"),id,5,Box::new(default_script_for_world(id)),
            RunOptions{save_dir:if save {Some(folder.clone())}else{None},resume,
                player_commands:Some(Box::new(Stop(0,at))),..Default::default()});
        let all=play(false,false,14);
        let first=play(false,true,4);
        assert!(first.final_state.world_ended.is_none());
        assert!(first.final_state.scenario_state["season"].is_object());
        let restored=play(true,true,14);
        assert_eq!(restored.final_state.scenario_state,all.final_state.scenario_state);
        assert_eq!(restored.final_state.characters,all.final_state.characters);
        assert_eq!(restored.final_state.treasury,all.final_state.treasury);
        assert_eq!(restored.events.entries.iter().filter(|e|e.event_type=="WorldEnded").count(),1);
        let bonus=restored.events.entries.iter().filter(|e|e.payload["victory_bonus"]==30).collect::<Vec<_>>();
        assert_eq!(bonus.len(),usize::from(id==FREE));
        if let Some(b)=bonus.first() {
            assert_eq!(b.actor_id.as_deref(),restored.final_state.scenario_state["winner_id"].as_str());
        }
    }
}

type Log=Arc<Mutex<Vec<(String,String)>>>;
struct InMemory { owner:String, log:Log, invalid:bool }
impl Transport for InMemory {
    fn send(&self,req:&LiveRequest)->Result<LiveResponse,TransportError>{
        let tokens=estimate_tokens(&req.user_prompt)+estimate_tokens(&req.system_prompt);
        assert!(tokens<=3000);
        assert!(req.request_id.contains(&format!("-{}-arena-",self.owner)));
        self.log.lock().unwrap().push((req.request_id.clone(),req.user_prompt.clone()));
        let text=if self.invalid {r#"{"choice":1,"choice":3}"#} else if req.request_id.starts_with("r1-") {
            r#"{"choice":1}"#
        }else {r#"{"choice":2}"#};
        Ok(LiveResponse{text:text.into(),input_tokens:tokens as u64,output_tokens:5,..Default::default()})
    }
}
#[test]
fn sealed_routes_see_only_their_card_and_previous_board_and_invalid_answers_fall_back_exactly() {
    let tmp=Temp::overlay();
    let dir=tmp.0.join("data");
    let mut config=GatewayConfig::from_constants(&dir.join("constants.json")).unwrap();
    config.provider=ProviderKind::Live;
    config.recording_enabled=false;
    for id in [TEAMS,FREE] {
        let play=|invalid:bool| {
            let log=Log::default();
            let share=log.clone();
            let cfg=config.clone();
            let base=dir.clone();
            let route=RoutedAiSource::with_cast(id,move|who|{
                let stub=InMemory{owner:who.to_owned(),log:share.clone(),invalid};
                Ok(AiDecisionSource{gateway:AiGateway::new(cfg.clone(),Box::new(stub))?,data_dir:base.clone()})
            });
            (run(&dir,id,5,Box::new(route),RunOptions::default()),log)
        };
        let (r,log)=play(false);
        let log=log.lock().unwrap();
        let n=if id==TEAMS{6}else{3};
        assert_eq!(log.iter().filter(|(k,_)|k.starts_with("r1-")).count(),n);
        assert_eq!(r.final_state.logical_calls as usize,log.len());
        assert_eq!(r.final_state.request_attempts,r.final_state.logical_calls);
        for (key,q) in log.iter() {
            for forbidden in ["pending_action_intents","aggression","order:","first_breach","season:","winner_id"] {
                assert!(!q.contains(forbidden));
            }
            if !key.contains("-R01-"){assert!(!q.contains("在旧城区靠倒卖情报活下来"));}
            if key.starts_with("r1-"){
                assert!(!q.contains("取灯在手") && !q.contains("拾星录下"));
            }
        }
        assert!(log.iter().any(|(k,v)|k.starts_with("r2-") && v.contains(if id==TEAMS{"取灯在手"}else{"拾星录下"})));
        let (bad,_)=play(true);
        let local=run(&dir,id,5,Box::new(default_script_for_world(id)),RunOptions::default());
        assert_eq!(bad.final_state.logical_calls,0);
        assert!(bad.final_state.request_attempts>0);
        assert_eq!(bad.final_state.scenario_state,local.final_state.scenario_state);
        let broadcast=|r:&RunReport|r.events.public_entries().into_iter()
            .map(|e|(e.round_id,e.actor_id.clone(),e.payload.clone())).collect::<Vec<_>>();
        assert_eq!(broadcast(&bad),broadcast(&local));
    }
}
