//! 在真实的第六版场景中验证发言、断点和干预。只使用进程独有的测试目录和本地决策源。
use maingodspace_engine::{
    command::{default_script_for_world, validate_action, ActionIntent, CallType, CommunicationIntent,
        CommunicationKind, DecisionSource, RoleContext, ScriptPayload},
    core::model::Phase, run_world_with_options, schedule::VirtualClock,
    CommandOutcome, CommandStatus, PlayerCommand, PlayerCommandSink, RunOptions, RunReport, RunRequest,
};
use serde_json::{json, Value};
use std::{fs, path::{Path,PathBuf}, sync::{Arc,atomic::{AtomicBool,Ordering}},time::SystemTime};

struct Stage(PathBuf);
impl Stage {
    fn data(&self) -> PathBuf { self.0.join("data") }
    fn save(&self) -> PathBuf { self.0.join("save") }
    fn new(world:&str)->Self{
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let now=SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        // Windows may return one clock tick to several parallel tests in this process.
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let seq=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let temp=std::env::temp_dir().join(format!("mgs-s06-{}-{now}-{seq}",std::process::id()));
        fs::create_dir(&temp).unwrap();
        let stage=Self(temp);
        fn copy_data(src:&Path, to:&Path){
            fs::create_dir(to).unwrap();
            for entry in fs::read_dir(src).unwrap().flatten(){
                if entry.file_name()=="season06" {continue}
                let target=to.join(entry.file_name());
                let ty=entry.file_type().unwrap();
                if ty.is_dir(){copy_data(&entry.path(),&target)}
                else if ty.is_file(){fs::copy(entry.path(),target).unwrap();}
            }
        }
        let d=stage.data();
        copy_data(&root,&d);
        let read=|file:PathBuf|->Value { serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap() };
        let w=format!("{world}.json");
        let book=root.join("season06");
        fs::copy(book.join(&w),d.join("worlds").join(&w)).unwrap();
        let mut keeper=read(d.join("keeper.json"));
        let mut script=read(book.join("keeper").join(&w));
        script["assignment"]=read(book.join("intros").join(&w))["question"].clone();
        keeper["worlds"][world]=script;
        fs::write(d.join("keeper.json"),serde_json::to_vec(&keeper).unwrap()).unwrap();
        let mut combat=read(d.join("combat.json"));
        let enemies=combat["enemies"].as_array_mut().unwrap();
        enemies.retain(|v|v["world_id"]!=world);
        let add=book.join("combat").join(&w);
        if add.is_file(){enemies.extend(read(add).as_array().unwrap().iter().cloned());}
        fs::write(d.join("combat.json"),serde_json::to_vec(&combat).unwrap()).unwrap();
        stage
    }
}
impl Drop for Stage { fn drop(&mut self){let _=fs::remove_dir_all(&self.0);} }

const INN:&str="零点退房";
const QUESTION:&str="石满，旧票先不动。你刚才隔着纱门比三和七，是什么意思？";
const SEALED:&str="你先看看箱底，别让司机发现。";

struct Actors {
    secret:bool,
    stop:Arc<AtomicBool>,
    clock:Arc<VirtualClock>,
    after_load:bool,
}
impl DecisionSource for Actors {
    fn decide(&mut self, ctx:&RoleContext<'_>)->Result<ScriptPayload,String>{
        let me=ctx.character_id;
        assert!(ctx.state.scenario_state["story"].get("pending_wave").is_none());
        if ctx.call_type==CallType::Communication {
            assert!(ctx.state.pending_private_inbox.is_empty());
            assert!(ctx.received_private.is_empty());
            if me=="R01" {
                assert!(!self.after_load,"不能重新要求先开口者发言");
                self.clock.advance_ms(12_500);
                self.stop.store(true,Ordering::SeqCst);
                return Ok(ScriptPayload::Communication(CommunicationIntent{
                    character_id:me.into(), target_id:self.secret.then(||"R02".into()),
                    kind:if self.secret{CommunicationKind::Private}else{CommunicationKind::Public},
                    body:if self.secret{SEALED}else{QUESTION}.into()
                }))
            }
            assert_eq!(me,"R02");
            assert_eq!(ctx.public_events.iter().any(|e|e.payload["body"]==QUESTION),!self.secret);
            assert!(ctx.public_events.iter().all(|e|e.payload["body"]!=SEALED));
            return Ok(ScriptPayload::Skip)
        }
        if ctx.call_type==CallType::PrivateReply{
            assert!(self.secret);
            assert_eq!(me,"R02");
            assert_eq!(ctx.received_private.len(),1);
            assert_eq!(ctx.received_private[0].payload["body"],SEALED);
            return Ok(ScriptPayload::Reply(None));
        }
        default_script_for_world(INN).decide(ctx)
    }
}

struct Pause {
    stop:Arc<AtomicBool>,
    clock:Arc<VirtualClock>,
    during:bool,
    end:bool,
}
impl PlayerCommandSink for Pause {
    fn should_suspend(&mut self)->bool{
        if self.stop.swap(false,Ordering::SeqCst){
            // 阅读期间即使暂停十分钟，也不应减掉角色的发言时间。
            self.clock.advance_ms(600_000);
            return self.during;
        }
        self.end
    }
    fn before_round_end(&mut self){self.end=true}
    fn next_command(&mut self)->Option<PlayerCommand>{None}
}

fn play(stage:&Stage, secret:bool, during:bool,resume:bool)->RunReport{
    let stop=Arc::new(AtomicBool::new(false));
    let clock=Arc::new(VirtualClock::new());
    run_world_with_options(RunRequest{
        world_id:INN.into(),seed:if resume{999}else{2},data_dir:stage.data(),strict:false,
        source:Box::new(Actors{secret,after_load:resume,clock:clock.clone(),stop:stop.clone()}),
        clock:clock.clone(),
    },RunOptions{
        player_commands:Some(Box::new(Pause{clock,stop,during,end:false})),
        save_dir:Some(stage.save()),resume,
        initial_lineup:Some(vec!["R01".into(),"R02".into()]),..Default::default()
    }).unwrap()
}

#[test]
fn opening_can_be_saved_alone_without_repeating_the_call_or_delivering_early(){
    for secret in [true,false]{
        let stage=Stage::new(INN);
        let a=play(&stage,secret,true,false);
        assert_eq!(a.final_state.phase,Phase::Communication);
        assert_eq!(a.call_order,vec![(1,CallType::Communication)]);
        assert!(a.final_state.pending_private_inbox.is_empty());
        assert!(a.events.entries.iter().all(|e|e.payload["body"]!=SEALED));
        assert_eq!(a.events.entries.iter().filter(|e| e.payload["body"]==QUESTION).count(),usize::from(!secret));
        let b=play(&stage,secret,false,true);
        assert_eq!(b.final_state.phase,Phase::RoundEnd);
        assert!(b.final_state.scenario_state["story"].get("pending_wave").is_none());
        assert_eq!(b.final_state.seed,2);
        assert_eq!(b.rejected_actions,0);
        assert_eq!(b.cancelled_requests,0);
        let log=&b.events.entries;
        let calls:Vec<_>=log.iter().filter(|e|e.event_type=="AIRequestDispatched"&&e.payload["stage"]=="communication").collect();
        assert_eq!(calls.len(),2);
        assert_eq!(calls[1].actor_id.as_deref(),Some("R02"));
        assert_eq!(calls[1].payload["effective_timeout_seconds"],12);
        assert_eq!(log.iter().filter(|e|e.visibility=="private"&&e.payload["body"]==SEALED).count(),usize::from(secret));
        assert!(log.iter().all(|e|e.visibility!="public"||e.payload["body"]!=SEALED));
        let reply=log.iter().find(|e|e.payload["beat_id"]=="宿_问手势");
        assert_eq!(reply.is_some(),!secret);
        if let Some(r)=reply {
            let request=log.iter().find(|e|e.payload["body"]==QUESTION).unwrap();
            assert_eq!(r.parent_event_id.as_ref(),Some(&request.event_id));
            assert_eq!(r.payload["npc_name"],"石满");
        }
        let direct=play(&Stage::new(INN),secret,false,false);
        let record=|r:&RunReport|r.events.entries.iter().filter(|e|e.event_type!="AIRequestDispatched")
            .map(|e|(e.event_id.clone(),e.event_type.clone(),e.payload.clone())).collect::<Vec<_>>();
        assert_eq!(record(&b),record(&direct));
        assert_eq!(b.final_state.request_attempts,direct.final_state.request_attempts);
        assert!(direct.events.entries.iter().any(|e|e.event_type=="AIRequestDispatched"&&e.actor_id.as_deref()==Some("R02")
            &&e.payload["stage"]=="communication"&&e.payload["effective_timeout_seconds"]==12));
    }
}

struct Choose {
    room:&'static str,
    arrived:Arc<AtomicBool>,
    wanted:&'static [&'static str],
}
impl DecisionSource for Choose {
    fn decide(&mut self,ctx:&RoleContext<'_>)->Result<ScriptPayload,String>{
        let state=ctx.state;
        let world=&state.world.world_id;
        if ctx.call_type==CallType::Communication && ctx.character_id==if state.round%2==1{"R01"}else{"R02"} &&
            state.keeper_fired.iter().any(|b|b=="城_七直") &&
            !state.keeper_fired.iter().any(|b|b=="城_问担保") {
            return Ok(ScriptPayload::Communication(CommunicationIntent{
                character_id:ctx.character_id.into(), kind:CommunicationKind::Public, target_id:None,
                body:"贺舟，谁来替病房担保？".into()
            }));
        }
        let main_speaker=if state.round%2==1 { "R01" } else { "R02" };
        if ctx.call_type==CallType::Communication && ctx.character_id==main_speaker &&
            state.keeper_fired.iter().any(|b|b=="声06_分开") &&
            !state.keeper_fired.iter().any(|b|b=="声06_问闸是谁拉的"){
            return Ok(ScriptPayload::Communication(CommunicationIntent{
                character_id:ctx.character_id.into(),kind:CommunicationKind::Public,target_id:None,
                body:"徐阿照，电影里的电闸是谁拉的？".into()
            }));
        }
        let selected=default_script_for_world(world).decide(ctx)?;
        if let ScriptPayload::Action(ref proposed)=selected {
            let old=validate_action(state,proposed)?;
            if old.success_effects.contains(&format!("scene:{}",self.room)){
                self.arrived.store(true,Ordering::SeqCst);
            }
            if let Some(set)=state.keeper_catalog.worlds[world].choices.iter().find(|set|set.contains(&old.action_id)) {
                for alternative in state.scene(ctx.character_id).legal_actions.iter().filter(|a|
                    self.wanted.contains(&a.name.as_str()) && set.contains(&a.action_id)) {
                    let intent=ActionIntent{character_id:ctx.character_id.into(),action_id:alternative.action_id.clone(),
                        target:None,intent_text:alternative.name.clone()};
                    if validate_action(state,&intent).is_ok() &&
                        maingodspace_engine::command::check_preconditions(state,alternative,ctx.character_id).is_ok(){
                        return Ok(ScriptPayload::Action(intent));
                    }
                }
            }
        }
        Ok(selected)
    }
}
struct Connect {
    arrived:Arc<AtomicBool>,cmd:Option<PlayerCommand>, remaining:u32,ok:Arc<AtomicBool>,
}
impl PlayerCommandSink for Connect {
    fn should_suspend(&mut self)->bool {self.remaining==0}
    fn before_round_end(&mut self){self.remaining=self.remaining.saturating_sub(1)}
    fn next_command(&mut self)->Option<PlayerCommand>{
        if self.arrived.load(Ordering::SeqCst){self.cmd.take()}else{None}
    }
    fn report(&mut self,outcome:&CommandOutcome){
        assert_eq!(outcome.status,CommandStatus::Applied,"{outcome:?}");
        assert!(!self.ok.swap(true,Ordering::SeqCst));
    }
}

fn intervene(world:&str,room:&'static str,fact:&str,new:&str,choices:&'static [&'static str],seed:u64,enabled:bool)->RunReport{
    let stage=Stage::new(world);
    let arrived=Arc::new(AtomicBool::new(false));
    let ok=Arc::new(AtomicBool::new(false));
    let cmd=enabled.then(||PlayerCommand::RewriteFact{scene_id:room.to_owned(),fact_id:fact.to_owned(),new_value:json!(new)});
    let r=run_world_with_options(RunRequest{world_id:world.into(),seed,data_dir:stage.data(),strict:false,
        source:Box::new(Choose{room,arrived:arrived.clone(),wanted:choices}),clock:Arc::new(VirtualClock::new())
    },RunOptions{
        initial_lineup:Some(vec!["R01".into(),"R02".into()]),
        player_commands:Some(Box::new(Connect{arrived,cmd,remaining:105,ok:ok.clone()})),..Default::default()
    }).unwrap();
    assert_eq!(r.rejected_actions,0);
    assert_eq!(ok.load(Ordering::SeqCst),enabled);
    assert!(r.final_state.world_ended.is_some());
    r
}
#[test]
fn connecting_the_return_wire_changes_the_fathers_answer_but_not_the_safe_passage(){
    for (enabled,epilogue) in [(true,"鹭_一对"),(false,"鹭_留守")] {
        let r=intervene("无光的灯塔","旧报务室","回线开关","接通海面",&["把话筒交还连伯"],2,enabled);
        let s=r.final_state;
        assert_eq!(s.deaths_this_world,0);
        assert_eq!(s.world_ended.unwrap().reason,"world_cleared");
        assert!(s.keeper_fired.iter().any(|t|t==epilogue),"{:?}",s.keeper_fired);
    }
}

#[test]
fn open_hospital_line_is_not_the_same_as_taking_the_deal(){
    const CHOICES:&[&str]=&["让病房自己作保","拿病房的印子引它上楼","把完整的白昼送给一楼","让贺舟先去看徒弟"];
    for (enable,ask,finale) in [(true,CHOICES,true),(false,CHOICES,false),
        (true,&["开许姨的私柜","把完整的白昼送给一楼","让贺舟先去看徒弟"][..],false)]{
        let r=intervene("沉城第九站","白杨站","值班分机","并接救护所",ask,123,enable);
        let s=r.final_state;
        let hit=|id:&str|s.keeper_fired.iter().any(|v|v==id);
        assert_eq!(hit("城_七直"),enable,"{:?}",s.keeper_fired);
        assert_eq!(hit("城_问担保"),enable);
        assert_eq!(hit("城_结病"),finale,"{:?}",s.keeper_fired);
        assert!(s.round>40 && s.round<90);
        let mut meters=0;
        for e in &r.events.entries {
            if e.payload["fact_type"]=="meter" {
                let note=e.payload["field_note"].as_str().unwrap();
                assert!(!note.is_empty());
                meters+=1;
            }
        }
        assert!(meters>6);
    }
}


struct BothReachForTicket;
impl DecisionSource for BothReachForTicket {
    fn decide(&mut self,ctx:&RoleContext<'_>)->Result<ScriptPayload,String>{
        if ctx.call_type!=CallType::Action {return Ok(ScriptPayload::Skip)}
        Ok(ScriptPayload::Action(ActionIntent{
            character_id:ctx.character_id.to_owned(), action_id:"把票对在缺口上".into(),
            target:None, intent_text:"没有说出口的个人打算".into()
        }))
    }
}
#[test]
fn two_hands_one_ticket_shows_the_actual_order_not_the_hidden_reason(){
    let stage=Stage::new(INN);
    let clock=Arc::new(VirtualClock::new());
    let r=run_world_with_options(RunRequest{
        world_id:INN.into(),seed:123,data_dir:stage.data(),clock:clock.clone(),strict:false,
        source:Box::new(BothReachForTicket),
    },RunOptions{
        player_commands:Some(Box::new(Pause{clock,stop:Arc::new(AtomicBool::new(false)),during:false,end:false})),
        initial_lineup:Some(vec!["R01".into(),"R02".into()]),..Default::default()
    }).unwrap();
    let e=&r.events.entries;
    let hits=e.iter().filter(|x|x.event_type=="WorldAdvanced"&&x.payload["story_action"]==true).collect::<Vec<_>>();
    let notes=e.iter().filter(|x|x.payload["story_turn"]=="crossed").collect::<Vec<_>>();
    assert_eq!((hits.len(),notes.len()),(1,1));
    let actor=r.final_state.character(hits[0].actor_id.as_deref().unwrap()).unwrap();
    let narration=notes[0].payload["narration"].as_str().unwrap();
    assert!(narration.contains(&format!("{}已经抢先",actor.name)));
    assert_eq!(notes[0].parent_event_id.as_ref(),Some(&hits[0].event_id));
    assert_eq!(notes[0].payload["scene_id"],"夜班前台");
    assert!(!r.events.to_jsonl().contains("没有说出口的个人打算"));
}

#[test]
fn restoring_the_half_second_reopens_the_witnesses_own_voice(){
    for enable in [true,false]{
        let r=intervene("替身先杀青","剪辑台","接片尺","留半秒",&["请徐阿照自己说"],9,enable);
        assert_eq!(r.final_state.keeper_fired.iter().any(|b| b=="声06_问闸是谁拉的"),enable);
        let answer=r.events.entries.iter().find(|e|e.payload["beat_id"]=="声06_问闸是谁拉的");
        if let Some(e)=answer{
            assert_eq!(e.payload["npc_name"],"徐阿照");
            assert!(e.parent_event_id.is_some());
        }
    }
}

