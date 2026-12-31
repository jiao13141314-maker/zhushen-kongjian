//! 在内存中直接给出合法的角色意图，排查夜班的互斥、救援、人物身份和换位。
//! 仅供作者验收；不请求任何模型，不写存档，也不作为玩家的决策源。
use maingodspace_engine::{
    command::{ActionIntent, CallType, CommunicationIntent, CommunicationKind, DecisionSource,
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
        let (room,fact,value) = if self.mode>=16 && self.mode%2==0 {
            if changed("A01") {("保安岗","电话录音","保留今晚全部通话")}
            else if changed("B03") {("中庭","童装广告屏","熄屏")}
            else if changed("C01a")||changed("C01b") {("监控室","监控备用电源","两台同时供电")}
            else {return}
        } else if self.mode>=16 {
            if changed("D01") {("员工通道","通道里的应急灯","照向洗手池")}
            else if changed("E01") {("卸货口","卸货台探照灯",if self.seed&4==0 {"照亮门边"}else{"照亮墙边"})}
            else {return}
        } else {return};
        let mut order=self.pending.lock().unwrap();
        assert!(order.is_none());
        *order=Some(PlayerCommand::RewriteFact{scene_id:room.into(),fact_id:fact.into(),new_value:value.into()});
    }
    fn decide(&mut self, ctx:&RoleContext<'_>) -> Result<ScriptPayload,String> {
        let s=ctx.state;
        let id=ctx.character_id;
        let room=&s.scene(id).scene_id;
        let here=s.active_characters().filter(|c|c.alive && s.scene(&c.id).scene_id==*room).collect::<Vec<_>>();
        assert!(!here.is_empty());
        let lead=&here[if self.mode==1 || self.mode==3 {0}else{s.round as usize%here.len()}].id;
        if ctx.call_type==CallType::Communication && lead==id {
            let Some(bid)=ctx.public_events.iter().rev().find(|e| e.round_id==s.round && e.event_type=="KeeperBeatPlayed")
                .and_then(|e|e.payload["beat_id"].as_str()) else {return Ok(ScriptPayload::Skip)};
            let ask=match bid {
                "A02" if self.mode%2==0=>"小康，你问他在哪儿，他没答。刚才连咳嗽都一模一样，咱们听的会不会是录音？",
                "A02"=>"小康，刚才那声咳嗽两遍都一样。你刚接起来的时候，他有接过你的话吗？",
                "B03"=>"小康，这个手套是谁的？",
                "D10m2"|"D10d2" if self.mode%2==0=>"能把左手伸到门缝这儿，让我看看手腕吗？不用抬头。",
                "D10m2"|"D10d2"=>"门里那位，把左手袖子挽起来，手腕贴门缝。别抬头，也别报名字。",
                "D11"=>"韩队长，先别报。抱走前能露一下她左腕吗？我得看疤认人。",
                "D12a"|"D12b"=>"韩队长，卸货口那条坡能绕到库房吗？电梯里还有个声音，我不打算再往窗里看。",
                _=>return Ok(ScriptPayload::Skip)
            };
            return Ok(ScriptPayload::Communication(CommunicationIntent {character_id:id.into(),kind:CommunicationKind::Public,target_id:None,body:ask.into()}))
        }
        if ctx.call_type!=CallType::Action {return Ok(ScriptPayload::Skip)}
        let actions=s.scene(id).legal_actions.iter().filter(|a| !matches!(a.action_id.as_str(),"wait"|"observe")
            && check_preconditions(s,a,id).is_ok()).collect::<Vec<_>>();
        if actions.is_empty(){return Ok(ScriptPayload::Skip)}
        let score=|name:&str| {
            let mut h=(self.mode+79).wrapping_mul(335620119).wrapping_add(self.seed*13);
            for v in name.as_bytes(){h=h.wrapping_mul(6364136223846793005).wrapping_add(u64::from(*v)).rotate_left(9);}
            h>>24
        };
        let selected=match self.mode{
            0=>actions[0],
            1=>*actions.iter().max_by_key(|a|a.action_id.contains("仰头")).unwrap(),
            2=>*actions.last().unwrap(),
            3=>*actions.iter().max_by_key(|a|a.action_id.starts_with("回头")||a.action_id.contains("补报母亲")).unwrap(),
            4|5=>{
                let who=if self.seed&1==0{"赵霞"}else{"小满"};
                let pos=if (self.seed&2==0)==(self.mode==4){"门边"}else{"墙边"};
                actions.iter().copied().find(|a|{
                    let n=&a.action_id;
                    n=="去看扶梯的入口"||n=="借橱窗看楼上的倒影"||n=="拿手机替小康拍照"||
                    n=="伸钩挑开墙边的雨衣"||n=="看货车后视镜里的窗口"||n=="让里面的人把手从门缝伸出来"||
                    n=="看不锈钢门上的倒影"||n=="一直面朝女孩，侧着身从她身边过去"||
                    n==&format!("指认推床上的人是{who}")||n==&format!("指认{pos}的是方师傅")||
                    n==&format!("补报{pos}的是方师傅")
                }).unwrap_or(actions[0])
            }
            _=>*actions.iter().max_by_key(|a|score(&a.action_id)).unwrap(),
        };
        // 08 的同一岔路同时覆盖结伴、分开及汇合。旧包没有该出口，原路线不变。
        let selected=if actions.iter().any(|a| a.action_id=="绕到鞋摊背后查分机") && self.mode>=4 {
            let target=if id=="R02" {"绕到鞋摊背后查分机"} else {"进监控室看录像"};
            actions.iter().copied().find(|a|a.action_id==target).unwrap()
        } else {selected};
        if selected.priority!=Priority::Move && lead!=id{return Ok(ScriptPayload::Skip)}
        Ok(ScriptPayload::Action(ActionIntent{character_id:id.into(), action_id:selected.action_id.clone(),
            target:None,intent_text:selected.description.clone()}))
    }
}

fn main(){
    let args=env::args().collect::<Vec<_>>();
    let data=PathBuf::from(&args[1]);
    let count=args.get(2).and_then(|s|s.parse().ok()).unwrap_or(8u64);
    let span=args.get(3).and_then(|s|s.parse().ok()).unwrap_or(16u64);
    let mut total=0;
    let mut stuck=0;
    let mut finals=BTreeMap::new();
    let mut touched=BTreeSet::new();
    let (mut lo, mut hi, mut deaths, mut irreversible)=(u32::MAX,0,0,0);
    for size in 2..=3 {
        for seed in 0..count {
            for mode in 0..span {
                let lineup=(1..=size).map(|i|format!("R0{i}")).collect::<Vec<_>>();
                let pending=Arc::new(Mutex::new(None));
                let report=run_world_with_options(RunRequest{
                    world_id:"偷天换日".into(),seed,data_dir:data.clone(),source:Box::new(Probe{seed,mode,pending:pending.clone()}),
                    strict:false,clock:Arc::new(VirtualClock::new()),
                },RunOptions{
                    initial_lineup:Some(lineup),player_commands:Some(Box::new(Stop(85,pending))),..Default::default()
                }).unwrap();
                total+=1;
                let s=&report.final_state;
                let end=s.world_ended.as_ref().map_or("stuck",|r|r.reason.as_str());
                let q=s.keeper_fired.last().unwrap();
                let tags=&s.keeper_catalog.worlds["偷天换日"];
                if s.keeper_fired.iter().any(|k|k=="监控_1") {
                    let when=|id:&str| report.events.entries.iter().filter(|e| e.event_type=="KeeperBeatPlayed" && e.payload["beat_id"]==id)
                        .map(|e| e.round_id).collect::<Vec<_>>();
                    for n in 1..=2 {
                        let at=when(&format!("分机_{n}"));
                        assert_eq!(at.len(),1);
                        assert_eq!(at,when(&format!("监控_{n}")));
                    }
                }
                let ep=tags.epilogues.iter().chain(&tags.endings_on_failure).find(|b| &b.beat_id==q);
                let mut replies=BTreeSet::new();
                let mut devices=BTreeSet::new();
                for e in &report.events.entries {
                    let p=&e.payload;
                    if e.event_type=="WorldFactChanged" && e.actor_id.as_deref()==Some("main_god") {
                        assert!(devices.insert(p["fact_id"].as_str().unwrap().to_owned()));
                    }
                    if e.event_type=="KeeperBeatPlayed" {
                        touched.insert(p["beat_id"].as_str().unwrap().to_string());
                        if p["story_turn"]=="answer" {
                            let parent=e.parent_event_id.as_ref().unwrap();
                            assert!(replies.insert(parent) && p["npc_to"].is_string());
                            let offered=report.events.entries.iter().find(|q|&q.event_id==parent).unwrap();
                            let ask=offered.payload["body"].as_str().unwrap();
                            let result=p["beat_id"].as_str().unwrap();
                            if ask.contains("袖子挽") || ask.contains("门缝这儿"){assert!(result.starts_with("Tp"),"{ask} {result}");}
                            if ask.contains("先别报"){assert!(result.starts_with("Tq"),"{ask} {result}");}
                            if ask.contains("坡能绕"){assert!(result.starts_with("Tv"),"{ask} {result}");}
                        }
                    }
                    if e.event_type=="CharacterDied" && p["irreversible"]==true {irreversible+=1;}
                    if e.event_type=="EffectRejected" || p["effect"].is_string() && p["reason"].is_string() {
                        panic!("{p:?}")
                    }
                }
                if ep.is_none()||end=="stuck"||report.rejected_actions>0 {
                    if stuck<2{eprintln!("{size}/{seed}/{mode} {end} {} {:?} {q} {:?}",s.round,s.keeper_fired,s.clues);}
                    stuck+=1;
                    continue;
                }
                if mode>=16 && end=="world_cleared" {assert_eq!(devices.len(),if mode%2==0{3}else{2});}
                if mode==4 {assert_eq!(end,"world_cleared","{seed}/{size}");}
                if mode==5 {assert_ne!(end,"world_cleared");}
                if end=="world_cleared" {assert!(s.scenario_state["story"]["night"]["bodies"].as_object().unwrap().values().all(|n|n["found"]==true&&n["known"]==true));}
                *finals.entry(q.clone()).or_insert(0)+=1;
                lo=lo.min(s.round);hi=hi.max(s.round);
                deaths+=s.deaths_this_world;
            }
        }
    }
    let k=maingodspace_engine::keeper::load_keeper_catalog(&data).unwrap();
    let missed=k.worlds["偷天换日"].beats.iter().filter(|b|!touched.contains(&b.beat_id)).map(|b|&b.beat_id).collect::<Vec<_>>();
    println!("共{total}局 {lo}–{hi}轮，{deaths}次濒死，其中禁忌{irreversible}。异常{stuck}。{finals:?} 未覆盖 {missed:?}");
    assert_eq!(stuck,0);
    if count>=8 && span>=20 {assert!(missed.is_empty());}
}
