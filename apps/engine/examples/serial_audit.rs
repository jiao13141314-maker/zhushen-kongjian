//! 离线逐局演出检查。参数为构建的数据目录、书名或 *、每队局数、可选的出战编号与种子。
//! 只用本地来源和内存状态。挂起保护只用于本工具，不修改游戏的结算或计时。
use maingodspace_engine::{
    command::default_script_for_world, core::schema::load_data_dir,
    party::party_size, run_world_with_options, schedule::VirtualClock,
    PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};
use std::{collections::{BTreeMap,BTreeSet},env,path::PathBuf,sync::Arc};

struct Stop(u32);
impl PlayerCommandSink for Stop {
    fn should_suspend(&mut self)->bool { self.0==0 }
    fn before_round_end(&mut self){ self.0=self.0.saturating_sub(1) }
    fn next_command(&mut self)->Option<PlayerCommand>{None}
}

fn main() {
    let args=env::args().collect::<Vec<_>>();
    let data=PathBuf::from(&args[1]);
    let runs=args[3].parse::<u64>().unwrap();
    let parsed=load_data_dir(&data).unwrap();
    let slots=parsed.characters.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    let mut total=0;
    let mut bad=0;
    for w in parsed.worlds.iter().filter(|w| w.world_data_version.starts_with("2.")&&(args[2]=="*"||args[2]==w.world_id)){
        let id=&w.world_id;
        let limits=party_size(id);
        let mut counts=BTreeMap::new();
        let mut finales=BTreeMap::new();
        let mut seen=BTreeSet::new();
        let (mut lo,mut hi,mut deaths,mut rejected)=(u32::MAX,0,0,0);
        let mut trials=0;
        for mask in 1_usize..1<<slots.len(){
            let lineup=slots.iter().enumerate().filter(|(i,_)| mask & (1<<i)!=0)
                .map(|(_,s)| s.clone()).collect::<Vec<_>>();
            let tag=lineup.iter().filter_map(|i|i.chars().last()).collect::<String>();
            if !(limits.min..=limits.max).contains(&lineup.len())
                || args.get(4).is_some_and(|t|t!="*"&&t!=&tag) {continue}
            let from=args.get(5).and_then(|s|s.parse().ok()).unwrap_or(1u64);
            for seed in from..from+runs {
                let report=run_world_with_options(RunRequest{
                    world_id:id.clone(),seed,data_dir:data.clone(),
                    source:Box::new(default_script_for_world(id)),strict:false,clock:Arc::new(VirtualClock::new()),
                },RunOptions{
                    initial_lineup:Some(lineup.clone()),
                    player_commands:Some(Box::new(Stop(2*w.max_rounds+18))),
                    ..Default::default()
                }).unwrap_or_else(|e|panic!("{id} {tag}/{seed} {e:?}"));
                trials+=1;total+=1;
                let s=&report.final_state;
                let outcome=s.world_ended.as_ref().map_or("stuck",|r| r.reason.as_str());
                *counts.entry(outcome.to_owned()).or_insert(0)+=1;
                lo=lo.min(s.round);
                hi=hi.max(s.round);
                deaths+=s.deaths_this_world;
                rejected+=report.rejected_actions;
                let script=s.keeper_catalog.worlds.get(id);
                for beat in &s.keeper_fired{seen.insert(beat.clone());}
                let end=script.and_then(|book|book.epilogues.iter().chain(&book.endings_on_failure).find(|e|s.keeper_fired.contains(&e.beat_id)));
                if let Some(epi)=end {
                    let row=finales.entry(epi.title.clone()).or_insert((0,format!("{tag}/{seed}")));
                    row.0+=1;
                }
                let error=outcome=="stuck"||report.rejected_actions!=0||outcome=="world_cleared"&&script.is_some_and(|k|!k.epilogues.is_empty()&&end.is_none());
                if error {
                    if bad<3 { eprintln!("{id} {tag}/{seed}: {outcome} at {} fired {:?}, clues {:?}",s.round,s.keeper_fired,s.clues); }
                    bad+=1;
                }
                if args.get(6).map(String::as_str)==Some("trace") {
                    for e in &report.events.entries {
                        if e.visibility!="public"{continue}
                        let p=&e.payload;
                        let actor=e.actor_id.as_deref().and_then(|a|s.character(a)).map(|c|c.name.as_str()).unwrap_or("·");
                        let text=match e.event_type.as_str(){
                            "KeeperBeatPlayed"=>p["narration"].as_str(),
                            "CommunicationSent" if p["kind"]=="public"=>p["body"].as_str(),
                            "ActionSubmitted"=>p["action_id"].as_str(),
                            "WorldFactChanged"=>p["field_note"].as_str(),
                            "ActionRejected"=>p["reason"].as_str(),
                            _=>None
                        };
                        if let Some(line)=text{println!("{:02} {} {}",e.round_id,actor,line);}
                    }
                }
            }
        }
        println!("{id} {trials} runs {lo}–{hi} rounds, {deaths} deaths, {rejected} rejects. {counts:?} {finales:?}");
        let stories=maingodspace_engine::keeper::load_keeper_catalog(&data).unwrap();
        if let Some(book)=stories.worlds.get(id){
            let missed=book.beats.iter().map(|b|&b.beat_id).chain(book.incidents.iter().map(|b|&b.beat_id))
                .filter(|i|!seen.contains(*i)).collect::<Vec<_>>();
            println!("  unsampled {missed:?}");
        }
    }
    println!("{total} runs · {bad} errors");
    assert!(total>0&&bad==0);
}

