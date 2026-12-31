//! 新本的分支可达性验收。只在内存里提交当场合法动作，不访问模型、端口或存档。
use maingodspace_engine::{
    command::{ActionIntent, CallType, DecisionSource,
        RoleContext, ScriptPayload, check_preconditions},
    core::model::Priority, schedule::VirtualClock,
    run_world_with_options, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
    CommandOutcome, CommandStatus, state::EngineState,
};
use std::{collections::{BTreeMap,BTreeSet},env,path::PathBuf,sync::{Arc,Mutex}};
type Orders = Arc<Mutex<Option<PlayerCommand>>>;
struct Stop(u32, Orders);
impl PlayerCommandSink for Stop {
    fn should_suspend(&mut self)->bool {self.0==0}
    fn before_round_end(&mut self){self.0=self.0.saturating_sub(1)}
    fn next_command(&mut self)->Option<PlayerCommand>{self.1.lock().unwrap().take()}
    fn report(&mut self, out:&CommandOutcome) {
        assert_eq!(out.status, CommandStatus::Applied,"{}",out.message);
    }
}
struct Probe { seed:u64, mode:u64, pending:Orders }
impl DecisionSource for Probe {
    fn finish_round(&mut self,s:&EngineState){
        let changed=|cue:&str| s.scenario_state["story"]["aired"][cue].as_u64()==Some(u64::from(s.round));
        if self.mode<8 {return}
        let (room,fact,value)=match s.world.world_id.as_str(){
            "请再上来一位" if changed("A1")=>("台口","台口脚灯","照向柜底"),
            "请再上来一位" if changed("C3")=>("舞台","散场灯","接在备用电上"),
            _=>return
        };
        *self.pending.lock().unwrap()=Some(PlayerCommand::RewriteFact{scene_id:room.into(),fact_id:fact.into(),new_value:value.into()});
    }
    fn decide(&mut self,ctx:&RoleContext<'_>)->Result<ScriptPayload,String>{
        if ctx.call_type!=CallType::Action{return Ok(ScriptPayload::Skip)}
        let s=ctx.state;
        let id=ctx.character_id;
        let room=&s.scene(id).scene_id;
        let here=s.active_characters().filter(|c|c.alive && s.scene(&c.id).scene_id==*room).collect::<Vec<_>>();
        assert!(!here.is_empty());
        let lead=&here[s.round as usize%here.len()].id;
        let actions=s.scene(id).legal_actions.iter().filter(|a| !matches!(a.action_id.as_str(),"wait"|"observe")
            && check_preconditions(s,a,id).is_ok()).collect::<Vec<_>>();
        if actions.is_empty(){return Ok(ScriptPayload::Skip)}
        let score=|name:&str| {
            let mut h=(self.mode+79).wrapping_mul(335620119).wrapping_add(self.seed*13);
            for v in name.as_bytes(){h=h.wrapping_mul(6364136223846793005).wrapping_add(u64::from(*v)).rotate_left(9);}
            h>>24
        };
        let pick=match self.mode{
            0=>actions[0],
            1=>*actions.last().unwrap(),
            _=>*actions.iter().max_by_key(|a|score(&a.action_id)).unwrap()
        };
        let selected=if self.mode>=2 && actions.iter().any(|a| a.action_id=="去放映间找彩排录像") {
            let target=if (self.seed+u64::from(id.as_bytes().last().copied().unwrap()))%2==0 {"去放映间找彩排录像"} else {"去道具间找铁架"};
            actions.iter().copied().find(|a|a.action_id==target).unwrap()
        }else{pick};
        if selected.priority!=Priority::Move && lead!=id{return Ok(ScriptPayload::Skip)}
        Ok(ScriptPayload::Action(ActionIntent{character_id:id.into(), action_id:selected.action_id.clone(),
            target:None,intent_text:selected.description.clone()}))
    }
}


fn main(){
    let args=env::args().collect::<Vec<_>>();
    let data=PathBuf::from(&args[1]);
    let id=&args[2];
    let times=args.get(3).and_then(|n|n.parse().ok()).unwrap_or(6u64);
    let variants=args.get(4).and_then(|n|n.parse().ok()).unwrap_or(12u64);
    let min=if id=="末班渡船"{2}else{1};
    let mut count=0;let mut splits=0;
    let (mut lo,mut hi)=(u32::MAX,0);
    let mut failures=0; let mut endings=BTreeMap::new();
    let mut touched=BTreeSet::new();
    let mut actions=BTreeSet::new();
    let mut all=BTreeSet::new();
    for size in min..=3 {
        for seed in 0..times {
            for mode in 0..variants {
                let lineup=(1..=size).map(|i|format!("R0{i}")).collect::<Vec<_>>();
                let pending=Arc::new(Mutex::new(None));
                let report=run_world_with_options(RunRequest{
                    world_id:id.clone(),seed,data_dir:data.clone(),source:Box::new(Probe{seed,mode,pending:pending.clone()}),
                    strict:false,clock:Arc::new(VirtualClock::new()),
                },RunOptions{
                    initial_lineup:Some(lineup),player_commands:Some(Box::new(Stop(68,pending))),..Default::default()
                }).unwrap();
                count+=1;
                let s=&report.final_state;
                let end=s.world_ended.as_ref().map_or("stuck",|r|r.reason.as_str());
                let book=&s.keeper_catalog.worlds[id];
                if count==1{
                    for a in s.world.scenes.iter().flat_map(|r|&r.legal_actions) {
                        if !matches!(a.action_id.as_str(),"wait"|"observe"){all.insert(a.action_id.clone());}
                    }
                }
                let e=report.events.entries.iter().find(|e|e.event_type=="KeeperBeatPlayed" && e.payload["epilogue"]==true);
                let final_id=e.and_then(|e|e.payload["beat_id"].as_str()).unwrap_or("");
                let valid=if end=="world_cleared"{&book.epilogues}else{&book.endings_on_failure};
                let mut rooms=BTreeMap::<u32,BTreeSet<String>>::new();
                for e in &report.events.entries{
                    if e.event_type=="KeeperBeatPlayed" {
                        let p=&e.payload;
                        let beat=p["beat_id"].as_str().unwrap();
                        touched.insert(beat.to_owned());
                        assert!(!p["narration"].as_str().unwrap().contains("〔经手"),"{p}");
                        if p["epilogue"]!=true&&!p["incident"].as_bool().unwrap_or(false)&&p["story_turn"].is_null(){
                            if let Some(r)=p["scene_id"].as_str(){rooms.entry(e.round_id).or_default().insert(r.to_string());}
                        }
                    }
                    if e.event_type=="WorldAdvanced" && e.payload["story_action"]==true{
                        actions.insert(e.payload["action_id"].as_str().unwrap().to_owned());
                    }
                }
                if rooms.values().any(|set|set.len()>1){splits+=1;}
                if id=="末班渡船"{
                    assert_eq!(rooms.get(&1).map(|a|a.len()),Some(2),"两岸必须同时入场");
                }
                if end=="stuck" || !valid.iter().any(|b|b.beat_id==final_id) || report.rejected_actions>0 ||
                  report.events.entries.iter().any(|e|e.event_type=="EffectRejected"){
                    failures+=1;
                    if failures<3{eprintln!("error: {id}/{size}/{seed}/{mode} {end} round={} {:?} {:?}",s.round,s.keeper_fired,s.clues);}
                    continue;
                }
                *endings.entry(final_id.to_owned()).or_insert(0)+=1;
                lo=lo.min(s.round);hi=hi.max(s.round);
            }
        }
    }
    let k=maingodspace_engine::keeper::load_keeper_catalog(&data).unwrap();
    let book=&k.worlds[id];
    let missing=book.beats.iter().chain(&book.epilogues).chain(&book.endings_on_failure)
        .filter(|b|!touched.contains(&b.beat_id)).map(|b|&b.beat_id).collect::<Vec<_>>();
    let never=all.difference(&actions).collect::<Vec<_>>();
    println!("{id} {count}局 {lo}–{hi}轮，分屏{splits}。异常{failures}。{endings:?} 未见 {missing:?} 未试 {never:?}");
    assert_eq!(failures,0);
    if times>=10 && variants>=16{assert!(missing.is_empty() && never.is_empty());}
}

