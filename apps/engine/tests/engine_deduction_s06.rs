//! 只在临时目录装配新版世界。仓库 data/worlds、用户存档和模型服务均不参与写入。
use std::{collections::{BTreeSet,BTreeMap}, path::{Path,PathBuf},sync::{Arc,OnceLock}};
use maingodspace_core::{progression::generate_recruit_candidates,schema::{load_data_dir,validate_event,validate_world}};
use maingodspace_engine::{
    apply_player_command,command::DecisionSource,
    deduction::{step,project},events::EventBuilder, progression::load_progression_config,
    state::EngineState, PlayerCommand,PlayerCommandSink,run_world_with_options, RunRequest, RunOptions,
    RunReport,schedule::VirtualClock,command::default_script_for_world,
};
use serde_json::{json,Value};
use maingodspace_engine::ai_source::{AiDecisionSource,RoutedAiSource};
use maingodspace_ai::{AiGateway,GatewayConfig,LiveRequest,LiveResponse,Transport,TransportError,ProviderKind};
use std::sync::Mutex;

const ID:&str="雾钟公馆";
fn root()->PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn party(n:usize,seed:u64) -> EngineState {
    static GAMES:OnceLock<Vec<EngineState>>=OnceLock::new();
    let mut s=GAMES.get_or_init(||{
        let data=load_data_dir(&root()).unwrap();
        let w:maingodspace_core::model::WorldData=serde_json::from_str(include_str!("../../../data/season06/雾钟公馆.json")).unwrap();
        assert!(validate_world(&w,&data.rules).is_empty());
        let cfg=load_progression_config(&root()).unwrap();
        let mut crew=data.characters;
        (3..=5).map(|k| {
            if k>3 {
                let ids=crew.iter().map(|p|p.id.clone()).collect();
                let kind=if k==4 {"empathetic"} else {"aggressive"};
                crew.push(generate_recruit_candidates(&cfg,kind,281,1,k as u64,&ids).unwrap().remove(0));
            }
            let mut s=EngineState::new(data.constants.clone(),data.rules.clone(),w.clone(),crew.clone());
            s.progression=cfg.clone();
            s.growth.space_level=3;
            s
        }).collect()
    })[n-3].clone();
    s.seed=seed;
    s
}

fn rewrite(s:&mut EngineState,e:&mut EventBuilder,key:&str,mode:&str)->bool {
    apply_player_command(s,e,&PlayerCommand::RewriteFact{scene_id:"听证厅".into(),fact_id:key.into(),new_value:json!(mode)},"s06").status==maingodspace_engine::CommandStatus::Applied
}

fn tick(s:&mut EngineState,e:&mut EventBuilder) {
    let phase=s.phase;
    step(s,e).unwrap_or_else(|err|panic!("{err} seed {} r{} {:?}",s.seed,s.round,s.scenario_state));
    assert_eq!(phase,s.phase);
    assert!(s.world_ended.is_none());
    assert!(s.round<65);
}

fn finish(mut s:EngineState,device:Option<(&str,&str)>)->(EngineState,EventBuilder) {
    let mut e=EventBuilder::default();
    if let Some((key,mode))=device {
        assert!(rewrite(&mut s,&mut e,key,mode));
        assert!(!rewrite(&mut s,&mut e,key,mode));
    }
    loop {
        tick(&mut s,&mut e);
        let view=project(&s);
        let ps=view["players"].as_array().unwrap_or_else(||panic!("projection failed after {} r{} {:?}",s.seed,s.round,s.scenario_state));
        let won=view["winner"].is_string();
        let trial=&s.scenario_state["public"]["trial"];
        if let Some(counter)=trial["counter"].as_array() {
            assert_ne!(counter[0],trial["target"],"反问重复验过的袖口");
        }
        assert!(ps.iter().all(|p|p["role"].is_string()==won));
        assert!(!view.to_string().contains("partner") && !view.to_string().contains("jobs"));
        if let Some((reason,_))=s.decide_world_end() {
            assert!(won);
            assert_eq!(reason,if view["winner"]=="救井人" {"world_cleared"} else {"world_failed"});
            assert_eq!(s.interventions_used,u32::from(device.is_some()));
            return (s,e)
        }
        s.round+=1;
    }
}

#[test]
fn multiple_routes_and_payback_are_reachable_with_each_lineup() {
    let seeds=std::env::var("MGS_LIFT_SEEDS").ok().and_then(|v|v.parse::<u64>().ok()).unwrap_or(40);
    let mut outcomes=BTreeSet::new();
    let mut tie=0;
    let mut contradicted=0;
    let mut answers=0;
    for n in 3..=5 {
        let mut endings=BTreeMap::new();
        let mut length=(u32::MAX,0);
        let mut deals=0;
        let mut repaid=0;
        let mut borrowed_time=0;
        for seed in 0..seeds {
            let start=party(n,seed);
            let crew=start.characters.clone();
            let (s,e)=finish(start,None);
            assert_eq!(s.characters,crew);
            let b=&s.scenario_state["public"];
            let winner=b["winner"].as_str().unwrap();
            outcomes.insert(winner.to_owned());
            *endings.entry(winner.to_owned()).or_insert(0)+=1;
            length=(length.0.min(s.round),length.1.max(s.round));
            if b["pin"]["borrower"].is_number() { deals+=1; }
            if b["pin"]["repaid"]==true {repaid+=1;}
            if b["pin"]["bent"]==true {borrowed_time+=1;}
            let ps=b["seats"].as_array().unwrap();
            assert_eq!(ps.len(),if n==3{7}else{8});
            for poll in b["polls"].as_array().unwrap() {
                if poll["runoff"]==true {tie+=1;}
                for (i,j) in poll["votes"].as_array().unwrap().iter().enumerate() {
                    if let Some(x)=j.as_u64(){assert_ne!(i,x as usize);}
                }
            }
            for ev in &e.entries {
                assert!(validate_event(ev).is_empty());
                if ev.payload["dialogue_kind"]=="answer" {
                    let ask=e.entries.iter().find(|x|Some(&x.event_id)==ev.parent_event_id.as_ref()).unwrap();
                    assert_eq!(ask.payload["dialogue_kind"],"question");
                    assert_eq!(ask.payload["addressed_to"],json!(ev.actor_id));
                    assert_eq!(ev.payload["addressed_to"],json!(ask.actor_id));
                    answers+=1;
                }
                if ev.payload["narration"].as_str().is_some_and(|s|s.contains("对不上")){contradicted+=1;}
                if std::env::var("MGS_LIFT_SAMPLE").is_ok_and(|x|x==seed.to_string()) && n==3 {
                    if let Some(txt)=ev.payload["body"].as_str().or(ev.payload["narration"].as_str()){
                        eprintln!("r{} {} {txt}",ev.round_id,ev.actor_id.as_deref().unwrap_or("-"));
                    }
                }
            }
        }
        eprintln!("{n}人 {seeds}局 {endings:?} 回合{length:?} 换牌{deals} 归还{repaid} 销子挡下{borrowed_time}");
        assert!(endings.len()>=2 && deals>0 && repaid>0 && repaid<deals && borrowed_time>0);
    }
    eprintln!("复投 {tie}，证伪 {contradicted}，完整问答 {answers}");
    assert_eq!(outcomes.len(),4);
    assert!(tie>0 && contradicted>0 && answers>0);
}

struct Temp(PathBuf);
impl Temp {
    fn new()->Self{
        let token=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let tmp=std::env::temp_dir().join(format!("lift06-{}-{token}",std::process::id()));
        std::fs::create_dir(&tmp).unwrap();
        fn copy(from:&Path,to:&Path) {
            std::fs::create_dir_all(to).unwrap();
            for ent in std::fs::read_dir(from).unwrap() {
                let p=ent.unwrap().path();
                if p.file_name().unwrap()=="season06" {continue}
                let dest=to.join(p.file_name().unwrap());
                if p.is_dir() {copy(&p,&dest)}
                else if p.is_file() {std::fs::copy(p,dest).unwrap();}
            }
        }
        copy(&root(),&tmp.join("data"));
        std::fs::copy(root().join("season06/雾钟公馆.json"),tmp.join("data/worlds/雾钟公馆.json")).unwrap();
        Self(tmp)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        if self.0.parent()==Some(std::env::temp_dir().as_path()) && self.0.file_name().unwrap().to_string_lossy().starts_with("lift06-") {
            let _=std::fs::remove_dir_all(&self.0);
        }
    }
}

struct Stop(u32,Option<u32>);
impl PlayerCommandSink for Stop {
    fn before_round_end(&mut self){self.0+=1;assert!(self.0<65);}
    fn next_command(&mut self)->Option<PlayerCommand>{None}
    fn should_suspend(&mut self)->bool {Some(self.0)==self.1}
}

fn run(dir:&Temp,seed:u64,slot:Option<&str>,resume:bool,stop:Option<u32>,source:Box<dyn DecisionSource>)->RunReport{
    run_world_with_options(RunRequest{world_id:ID.into(),seed,data_dir:dir.0.join("data"),clock:Arc::new(VirtualClock::new()),
        source,strict:false},RunOptions{save_dir:slot.map(|k|dir.0.join(k)),resume,
        player_commands:Some(Box::new(Stop(0,stop))),..Default::default()}).unwrap()
}

#[test]
fn fresh_install_resumes_the_exact_sealed_order_and_unfinished_question(){
    let dir=Temp::new();
    let local=||Box::new(default_script_for_world(ID));
    let whole=run(&dir,3,None,false,None,local());
    assert_eq!(whole.final_state.world.world_data_version,"2.0.0");
    let transcript=|r:&RunReport|r.events.entries.iter().filter(|e|matches!(e.event_type.as_str(),"KeeperBeatPlayed"|"CommunicationSent"))
        .map(|e|json!([e.round_id,e.actor_id,e.payload,e.parent_event_id])).collect::<Vec<_>>();
    for (stage,at) in [("Dawn",4),("Answer",7)] {
        let partial=run(&dir,3,Some(stage),false,Some(at),local());
        assert_eq!(partial.final_state.scenario_state["next"],stage);
        let continued=run(&dir,989,Some(stage),true,None,local());
        assert_eq!(continued.final_state.scenario_state,whole.final_state.scenario_state);
        assert_eq!(continued.final_state.world_ended,whole.final_state.world_ended);
        assert_eq!(transcript(&whole),transcript(&continued));
    }
}

type Requests=Arc<Mutex<BTreeMap<String,String>>>;
struct LocalOnly(String,Requests,bool);
impl Transport for LocalOnly {
    fn send(&self,r:&LiveRequest)->Result<LiveResponse,TransportError>{
        assert!(r.request_id.contains(&format!("-{}-fog_",self.0)));
        let mut m=self.1.lock().unwrap();
        assert!(m.insert(r.request_id.clone(),r.user_prompt.clone()).is_none());
        let text=if self.2 {r#"{"choice":0,"extra":"不该泄露的输出"}"#}else{r#"{"choice":1}"#};
        Ok(LiveResponse{text:text.into(),input_tokens:80,output_tokens:4,..Default::default()})
    }
}

fn routed(log:Requests,bad:bool)->Box<dyn DecisionSource>{
    let mut cfg=GatewayConfig::from_constants(&root().join("constants.json")).unwrap();
    cfg.provider=ProviderKind::Live;
    cfg.api_key.clear();
    cfg.base_url.clear();
    Box::new(RoutedAiSource::with_cast(ID,move |id|Ok(AiDecisionSource{
        data_dir:root(),gateway:AiGateway::new(cfg.clone(),Box::new(LocalOnly(id.into(),log.clone(),bad)))?
    })))
}

#[test]
fn isolated_seats_make_legal_choices_and_bad_replies_reproduce_the_local_match(){
    let dir=Temp::new();
    let log=Requests::default();
    let r=run(&dir,17,None,false,None,routed(log.clone(),false));
    let req=log.lock().unwrap();
    assert_eq!(r.final_state.request_attempts as usize,req.len());
    assert_eq!(r.final_state.logical_calls as usize,req.len());
    assert!(!r.events.entries.iter().any(|e|e.event_type=="AIRequestCancelled"));
    for stage in ["deal","night","statement","hearing","answer","vote"] {
        assert!(req.keys().any(|k|k.contains(&format!("fog_{stage}-"))),"{stage}");
    }
    let lights=req.iter().filter(|(k,_)|k.starts_with("r4-") && k.ends_with("-fog_night-0")).collect::<Vec<_>>();
    assert_eq!(lights.len(),7);
    assert_eq!(lights.iter().filter(|(_,p)|p.contains("同伙是")).count(),2);
    assert!(lights.iter().all(|(_,p)|!p.contains("本班底稿")&&!p.contains("你在第1班")&&!p.contains("pockets")));
    assert!(!r.events.to_jsonl().contains("同伙是"));
    assert!(r.final_state.world_ended.is_some());
    let local=run(&dir,17,None,false,None,Box::new(default_script_for_world(ID)));
    let bad=run(&dir,17,None,false,None,routed(Requests::default(),true));
    assert!(bad.final_state.request_attempts>0 && bad.final_state.logical_calls==0);
    assert!(!bad.events.review_jsonl().contains("不该泄露的输出"));
    assert_eq!(bad.final_state.scenario_state,local.final_state.scenario_state);
}

#[test]
fn paid_interventions_have_physical_effects_without_revealing_secret_cards(){
    for (key,mode,title) in [("显影盘","晒倒车牌","闸口底片"),("显影盘","晒点工条","点工条的复写纸"),
        ("安全索","拦下次点工","安全索"),("安全索","拦下次除名","除名")] {
        let mut different=false;
        for seed in 0..50 {
            let (original,_)=finish(party(3,seed),None);
            let (s,e)=finish(party(3,seed),Some((key,mode)));
            let hits=e.entries.iter().filter(|e| e.payload["title"].as_str().is_some_and(|t| t.ends_with(title))
                && (mode!="拦下次除名" || e.payload["narration"].as_str().unwrap().contains("这一票作废"))).count();
            assert!(hits<=1);
            if hits==1 && s.scenario_state["public"]["polls"]!=original.scenario_state["public"]["polls"] {
                different=true; break;
            }
        }
        assert!(different,"{key} {mode}");
    }
}

#[test]
fn invalid_badges_and_unreadable_jobs_cannot_restart_a_shift(){
    let mut s=party(3,12);
    let mut e=EventBuilder::default();
    for _ in 0..4 {tick(&mut s,&mut e);s.round+=1;}
    let mut dup=s.clone();
    dup.scenario_state["public"]["seats"][0]["badge"]=s.scenario_state["public"]["seats"][1]["badge"].clone();
    let mut forged=s.clone();
    forged.scenario_state["next"]=json!("Receipt");
    forged.scenario_state["public"]["day"]=json!(0);
    forged.scenario_state["public"]["ticket"]=json!(4);
    s.scenario_state["jobs"][0]=json!({"Watch":999});
    for mut state in [s,dup,forged] {
        let before=state.scenario_state.clone();
        let n=e.entries.len();
        assert!(step(&mut state,&mut e).is_err());
        assert_eq!(project(&state),Value::Null);
        assert_eq!(state.scenario_state,before);
        assert_eq!(e.entries.len(),n);
    }
    let intro:Value=serde_json::from_str(include_str!("../../../data/season06/intros/雾钟公馆.json")).unwrap();
    assert!((2..=4).contains(&intro["acts"].as_array().unwrap().len()));
    assert!(intro["cast"].as_array().unwrap().iter().all(|p|!p["role"].as_str().unwrap().contains("代班鬼")));
}
