//! 只用公开发言逐轮验证当面问答、收话地点、先后关系。用于检查新写的条件，
//! 不参与角色推理和游戏分工。示例：serial_answers <装配好的数据目录> 32
use maingodspace_engine::{
    command::{default_script_for_world, CallType, CommunicationIntent, CommunicationKind, DecisionSource, RoleContext, ScriptPayload},
    core::schema::load_data_dir, keeper::{condition_holds, load_keeper_catalog},
    run_world_with_options, schedule::VirtualClock, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};
use std::{collections::{BTreeMap, BTreeSet}, env, path::PathBuf, sync::Arc};

struct Limited(u32);
impl PlayerCommandSink for Limited {
    fn should_suspend(&mut self)->bool { self.0==0 }
    fn before_round_end(&mut self) { self.0=self.0.saturating_sub(1) }
    fn next_command(&mut self)->Option<PlayerCommand> { None }
}

struct Interview {
    rooms:BTreeSet<(u32,String)>,
    done:BTreeSet<String>,
    offset:usize,
}
impl DecisionSource for Interview {
    fn decide(&mut self,ctx:&RoleContext<'_>)->Result<ScriptPayload,String> {
        let s=ctx.state;
        if ctx.call_type!=CallType::Communication {
            return default_script_for_world(&s.world.world_id).decide(ctx);
        }
        let room=&s.scene(ctx.character_id).scene_id;
        if !self.rooms.insert((s.round,room.clone())){return Ok(ScriptPayload::Skip)}
        let script=&s.keeper_catalog.worlds[&s.world.world_id];
        let mut available=script.incidents.iter().filter(|v|
            !v.asked.is_empty() && v.room()==Some(room.as_str()) && !s.keeper_fired.contains(&v.beat_id) &&
            v.trigger.iter().all(|c|condition_holds(s,c)) && v.after.as_ref().is_none_or(|e|
                s.scenario_state["story"]["aired"][e].as_u64().is_some_and(|a|
                    a+u64::from(v.delay)<=u64::from(s.round)))
        ).collect::<Vec<_>>();
        if available.is_empty(){return Ok(ScriptPayload::Skip)}
        let count=available.len();
        available.rotate_left(self.offset%count);
        available.sort_by_key(|v|self.done.contains(&v.beat_id));
        let i=available[0];
        let who=&i.npc.as_ref().unwrap().name;
        let topic=&i.asked[self.offset%i.asked.len()];
        let body=if self.offset%2==0 {
            format!("{who}，刚才提到的{topic}，可以再说一遍吗？")
        }else{
            format!("{who}，先等等。你知道{topic}的事吗？")
        };
        Ok(ScriptPayload::Communication(CommunicationIntent{
            character_id:ctx.character_id.to_owned(),kind:CommunicationKind::Public,target_id:None,body
        }))
    }
}

fn main(){
    let args=env::args().collect::<Vec<_>>();
    let data=PathBuf::from(&args[1]);
    let runs=args.get(2).and_then(|s|s.parse().ok()).unwrap_or(32usize);
    let book=load_keeper_catalog(&data).unwrap();
    let worlds=load_data_dir(&data).unwrap().worlds;
    let (mut total,mut count,mut covered,mut goal)=(0,0,0,0);
    for w in &worlds {
        let id=&w.world_id;
        if !w.world_data_version.starts_with("2.") || args.get(3).is_some_and(|f|f!=id) {continue}
        let Some(chapter)=book.worlds.get(id) else {continue};
        let scripted=chapter.incidents.iter().filter(|v|!v.asked.is_empty()).map(|v|v.beat_id.clone()).collect::<BTreeSet<_>>();
        if scripted.is_empty(){continue}
        let mut seen=BTreeSet::new();
        let mut answers=0;
        for offset in 0..runs {
            let lineup=match offset%3 {
                0=>vec!["R01".into(),"R02".into()],
                1=>vec!["R01".into(),"R03".into()],
                _=>vec!["R02".into(),"R03".into()],
            };
            let r=run_world_with_options(RunRequest{
                world_id:id.to_string(),seed:1+offset as u64,data_dir:data.clone(),
                source:Box::new(Interview{rooms:BTreeSet::new(),done:seen.clone(),offset}),strict:false,
                clock:Arc::new(VirtualClock::new()),
            },RunOptions{initial_lineup:Some(lineup),player_commands:Some(Box::new(Limited(2*w.max_rounds+12))),..Default::default()}).unwrap();
            total+=1;
            let s=&r.final_state;
            assert!(s.world_ended.is_some(),"{id}/{offset} 演出未能结束");
            assert_eq!(r.rejected_actions,0,"{id}/{offset}");
            let mut at=BTreeMap::new();
            let mut heard=BTreeMap::new();
            let mut previous=BTreeSet::new();
            let mut done=BTreeSet::new();
            for e in &r.events.entries {
                let p=&e.payload;
                if e.visibility!="public"{continue}
                let actor=e.actor_id.as_deref().unwrap_or_default();
                if e.event_type=="WorldAdvanced" {
                    if let Some(room)=p["scene_to"].as_str().or_else(||p["scene_id"].as_str()) {
                        at.insert(actor,room);
                    }
                }
                if e.event_type=="CommunicationSent" && p["kind"]=="public" {
                    heard.insert(&e.event_id,(e.round_id,at[actor],p["body"].as_str().unwrap()));
                }
                if e.event_type=="KeeperBeatPlayed" && p["story_turn"]=="answer" {
                    let (round,where_,words)=heard[e.parent_event_id.as_ref().unwrap()];
                    let who=p["npc_name"].as_str().unwrap();
                    let tag=p["beat_id"].as_str().unwrap();
                    assert_eq!(e.round_id,round);
                    assert_eq!(p["scene_id"],where_);
                    assert!(words.starts_with(who));
                    assert!(previous.insert((round,where_)));
                    assert!(done.insert(tag),"{tag} 不得重复答话");
                    assert!(scripted.contains(tag));
                    assert!(!p["npc_line"].as_str().unwrap().trim().is_empty());
                    seen.insert(tag.to_owned());
                    answers+=1;
                }
            }
            if seen==scripted && offset>=5 {break}
        }
        let left=scripted.difference(&seen).collect::<Vec<_>>();
        println!("{id} {}/{} 现场问答 {answers}  未抽到 {left:?}",seen.len(),scripted.len());
        count+=answers;covered+=seen.len();goal+=scripted.len();
    }
    println!("实测 {total} 局，{count} 组问答，覆盖 {covered}/{goal}。");
    assert!(total>0 && count>0);
}

