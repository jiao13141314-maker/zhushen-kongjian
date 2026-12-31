//! 配对回归。给同一队同一夜换一种干预，沿用网页本地来源。
//! 不开模型、不写盘、不要求干预必胜。参数为 --local-cast 装配目录和每队局数。
use maingodspace_engine::{
    command::{default_script_for_world,DecisionSource,FixtureDecisionSource,RoleContext,ScriptPayload},
    schedule::VirtualClock, state::EngineState, run_world_with_options,
    CommandOutcome,CommandStatus, PlayerCommand,PlayerCommandSink,RunOptions,RunRequest
};
use std::{collections::{BTreeMap,BTreeSet},env,path::PathBuf,sync::{Arc,Mutex}};
type Queue=Arc<Mutex<Option<PlayerCommand>>>;
struct Controls(u32,Queue);
impl PlayerCommandSink for Controls {
    fn should_suspend(&mut self)->bool {self.0==0}
    fn before_round_end(&mut self){self.0=self.0.saturating_sub(1);}
    fn next_command(&mut self)->Option<PlayerCommand>{self.1.lock().unwrap().take()}
    fn report(&mut self,c:&CommandOutcome){assert_eq!(c.status,CommandStatus::Applied,"{}",c.message);}
}
struct Play { source:FixtureDecisionSource, tasks:u8, queue:Queue }
const DEVICES:[(&[&str],&str,&str,&str);6]=[
    (&["A01"],"保安岗","电话录音","保留今晚全部通话"),
    (&["B03"],"中庭","童装广告屏","熄屏"),
    (&["C01a","C01b"],"监控室","监控备用电源","两台同时供电"),
    (&["D01"],"员工通道","通道里的应急灯","照向洗手池"),
    (&["E01"],"卸货口","卸货台探照灯","照亮门边"),
    (&["E01"],"卸货口","卸货台探照灯","照亮墙边")
];
impl DecisionSource for Play {
    fn decide(&mut self,ctx:&RoleContext<'_>)->Result<ScriptPayload,String>{ self.source.decide(ctx) }
    fn finish_round(&mut self,s:&EngineState){
        self.source.finish_round(s);
        for(i,(triggers,scene,fact,value)) in DEVICES.iter().enumerate(){
            if self.tasks&(1<<i)==0 || !triggers.iter().any(|cue|
                s.scenario_state["story"]["aired"][cue].as_u64()==Some(u64::from(s.round))) {continue}
            let mut q=self.queue.lock().unwrap();
            assert!(q.is_none());
            *q=Some(PlayerCommand::RewriteFact{scene_id:(*scene).into(),fact_id:(*fact).into(),new_value:(*value).into()});
        }
    }
}
#[derive(Default)]
struct Row {
    games:u32, won:u32, safe:u32, clean:u32, better:u32, worse:u32, rejected:u32, min:u32, max:u32,
    changed:u32, answers:u32, results:BTreeMap<String,u32>
}
fn main(){
    let args=env::args().collect::<Vec<_>>();
    let data=PathBuf::from(&args[1]);
    let n=args.get(2).and_then(|s|s.parse().ok()).unwrap_or(8u64);
    let catalogue=maingodspace_engine::keeper::load_keeper_catalog(&data).unwrap();
    let book=&catalogue.worlds["偷天换日"];
    assert!(!book.inferences.is_empty() && !book.recollections.is_empty(),"需要 --local-cast");
    let mut table=BTreeMap::<u8,Row>::new();
    let mut all=0;
    let mut reached=BTreeSet::new();
    let mut heard=BTreeMap::<String,usize>::new();
    for lineup in ["12","13","23","123"]{
        for seed in 1..=n {
            let mut reference=None;
            let mut plain=Vec::new();
            for mask in [0u8,1,2,4,8,16,32,7,24,40]{
                let queue=Queue::default();
                let result=run_world_with_options(RunRequest{
                    world_id:"偷天换日".into(),seed, data_dir:data.clone(),strict:false,
                    clock:Arc::new(VirtualClock::new()),
                    source:Box::new(Play{source:default_script_for_world("偷天换日"),tasks:mask,queue:queue.clone()})
                },RunOptions{
                    initial_lineup:Some(lineup.chars().map(|i|format!("R0{i}")).collect()),
                    player_commands:Some(Box::new(Controls(85,queue))), ..Default::default()
                }).unwrap();
                let s=&result.final_state;
                let ending=s.world_ended.as_ref().expect("停滞");
                let won=ending.reason=="world_cleared";
                let ep=s.keeper_fired.last().unwrap().clone();
                assert!(book.epilogues.iter().chain(book.endings_on_failure.iter()).any(|f|f.beat_id==ep));
                let safe=s.keeper_fired.iter().any(|id|id=="B11a");
                let complete=won && safe && s.active_characters().all(|c|c.alive);
                let row=table.entry(mask).or_default();
                let mut answers=BTreeSet::new();
                let mut seen=BTreeSet::new();
                let mut k_died=false;
                let mut real=0;
                let mut changed=Vec::new();
                for e in &result.events.entries {
                    let p=&e.payload;
                    match e.event_type.as_str(){
                        "KeeperBeatPlayed"=>{
                            let id=p["beat_id"].as_str().unwrap();
                            if id=="B12b"{k_died=true}
                            if id=="B11a"{assert!(!k_died)}
                            if id=="Tu01"{assert!(safe)}
                            if p["story_turn"]=="answer"{
                                let parent=e.parent_event_id.as_ref().unwrap();
                                assert!(answers.insert(parent));
                                let ask=result.events.entries.iter().find(|a|&a.event_id==parent).unwrap();
                                assert_eq!(ask.round_id,e.round_id);
                                assert_eq!(ask.event_type,"CommunicationSent");
                                *heard.entry(id.into()).or_default()+=1;
                            }
                            seen.insert(id);
                            reached.insert(id.to_owned());
                            assert!(!k_died || p["npc_name"]!="小康","死后发言 {id}");
                        }
                        "CommunicationSent"=>{
                            let text=p["body"].as_str().unwrap();
                            if k_died{ assert!(!text.starts_with("小康，") && !text.contains("小康，你"),"{text}"); }
                            if text.contains("你跟她们熟"){assert!(safe && seen.contains("C12b"));}
                            if text.contains("进门的时候，她摘表"){assert!(seen.contains("C12c"));}
                            if text.contains("皮手套，小指那儿"){assert!(seen.contains("B04a"));}
                            if text.contains("撬柜子耽误"){assert!(seen.contains("E09x"));}
                        }
                        "WorldFactChanged" if e.actor_id.as_deref()==Some("main_god")=>{
                            let key=p["fact_id"].as_str().unwrap();
                            assert!(!changed.contains(&key));changed.push(key);
                        }
                        "WorldAdvanced" if p["story_action"]==true=>{real+=1;}
                        "EffectRejected"|"ActionRejected"=>panic!("{lineup}/{seed}/{mask}: {p:?}"),
                        _=>()
                    }
                }
                assert!(real>10 && result.rejected_actions==0);
                assert_eq!(changed.len(),mask.count_ones() as usize);
                for (i,(_,_,name,_)) in DEVICES.iter().enumerate() {
                    if mask&(1<<i)!=0 {assert!(changed.contains(name));}
                }
                if mask&1!=0{assert!(seen.contains("A03a"));}
                if mask&2!=0{assert!(safe && seen.contains("B10a"));}
                if mask&4!=0{assert!(seen.contains("C12a"));}
                if mask&8!=0{assert!(seen.contains("D10m1")||seen.contains("D10d1"));}
                if mask&48!=0{assert!(seen.iter().any(|id|id.starts_with("E07")),"{mask} {lineup} {seed}");}
                if let Some(base)=reference{
                    if complete&&!base{row.better+=1;}
                    if !complete&&base{row.worse+=1;}
                    if s.keeper_fired!=plain {row.changed+=1;}
                }else{reference=Some(complete);plain=s.keeper_fired.clone();}
                if row.games==0 {row.min=s.round;}
                *row.results.entry(ep).or_default()+=1;
                row.min=row.min.min(s.round);row.max=row.max.max(s.round);
                row.games+=1;row.won+=u32::from(won);row.safe+=u32::from(safe);row.clean+=u32::from(complete);
                row.answers+=answers.len() as u32;row.rejected+=result.rejected_actions as u32;
                all+=1;
            }
        }
    }
    for (mask,r) in table{
        println!("{mask:02} {}局 {}–{}轮 通关{} 小康生还{} 全员交班{} +{} -{} 改线{} 问答{} 拒绝{} {:?}",
            r.games,r.min,r.max,r.won,r.safe,r.clean,r.better,r.worse,r.changed,r.answers,r.rejected,r.results);
    }
    println!("累计 {all} 局。现场共{}段。证词{heard:?}",reached.len());
}
