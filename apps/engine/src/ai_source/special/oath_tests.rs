//! 只发给内存假网关，按最终请求复查身份隔离与发言，不在测试里运行模型。
use super::*;
use crate::ai_source::{AiDecisionSource, RoutedAiSource};
use maingodspace_ai::{GatewayConfig, LiveRequest, LiveResponse, ProviderKind, Transport, TransportError};
use maingodspace_core::schema::load_data_dir;
use std::{path::PathBuf, sync::{Arc,Mutex}};

fn state() -> EngineState {
    let path=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut data=load_data_dir(&path).unwrap();
    let world=serde_json::from_str(include_str!("../../../../../data/season10/誓约之血.json")).unwrap();
    for card in [include_str!("../../../../../data/season10/characters/R04.json"),
                 include_str!("../../../../../data/season10/characters/R05.json")] {
        let c:maingodspace_core::model::CharacterCard=serde_json::from_str(card).unwrap();
        if !data.characters.iter().any(|other|other.id==c.id){data.characters.push(c)}
    }
    EngineState::new(data.constants,data.rules,world,data.characters)
}

fn ask(s:&EngineState,id:&str,view:&str,options:&[&str])->RoleQuestion{
    let choices=options.iter().map(|o|o.to_string()).collect::<Vec<_>>();
    RoleQuestion::danger(s,id,id.starts_with("npc_"),view,&choices)
}

type Log=Arc<Mutex<BTreeMap<String,(String,String)>>>;
struct MemoryGateway(String,String,Log);
impl Transport for MemoryGateway {
    fn send(&self,req:&LiveRequest)->Result<LiveResponse,TransportError>{
        assert!(req.request_id.ends_with(&format!("-{}-danger-0",self.0)));
        assert!(self.2.lock().unwrap().insert(req.request_id.clone(),(req.system_prompt.clone(),req.user_prompt.clone())).is_none());
        Ok(LiveResponse{text:self.1.clone(),..Default::default()})
    }
}
fn gateway(answers:&[(&str,usize,&str)])->(RoutedAiSource,Log){
    let replies=answers.iter().map(|(id,index,line)|
        (id.to_string(),json!({"choice":index,"line":line}).to_string())).collect::<BTreeMap<_,_>>();
    let sent=Log::default();let log=sent.clone();
    let src=RoutedAiSource::with_cast("誓约之血",move |id|{
        let path=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut config=GatewayConfig::from_constants(&path.join("constants.json"))?;
        config.provider=ProviderKind::Live;config.recording_enabled=false;
        config.api_key.clear();config.base_url.clear();
        let response=replies.get(id).ok_or_else(||format!("未预期的席位 {id}"))?;
        let transport=MemoryGateway(id.into(),response.clone(),log.clone());
        Ok(AiDecisionSource{data_dir:path,gateway:AiGateway::new(config,Box::new(transport))?})
    });
    (src,sent)
}

#[test]
fn a_customer_can_answer_the_boss_without_sharing_an_investigators_briefing(){
    let mut s=state();
    s.round=2;
    let view="你是李鸿瑞。\n你在残梦事务所。眼下同处的还有马尔斯、沈九。\n在残梦事务所，马尔斯说“李鸿瑞，这钱都是你出的？”\n就在这一刻，你记得同学凑钱时给你留了张收据。";
    let own=ask(&s,"npc_李鸿瑞",view,&["给他看收据","收起支票"]);
    let brief=format!("只有你和队友知道的私下委托，不许说出口或交代来意。{}\n你在残梦事务所。眼下同处的还有马尔斯、李鸿瑞。\n在残梦事务所，马尔斯说“李鸿瑞，这钱都是你出的？”\n就在这一刻，你只看见桌上有张支票。",s.world.world_rules[0]);
    let player=ask(&s,"R01",&brief,&["听他回答","离开桌边"]);
    let original=player.request.user_prompt.clone();
    let other=s.character_mut("R02").unwrap();
    other.motivation="我想扣住支票".into();
    other.memories.push(json!("在河畔大学我找到了那份合同"));
    s.character_mut("R01").unwrap().current_goal="未公开的旧案地址".into();
    s.pending_action_intents.push(crate::command::ActionIntent{
       character_id:"R02".into(),action_id:"扣下支票".into(),target:None,intent_text:"尚未说出口的打算".into()});
    assert_eq!(ask(&s,"R01",&brief,&["听他回答","离开桌边"]).request.user_prompt,original);
    let (mut src,log)=gateway(&[("R01",1,"阻止灾难吞没布里斯班。"),("npc_李鸿瑞",1,"同学凑的。收据在这儿。")]);
    let mut events=EventBuilder::default();
    let chosen=danger_choices(&mut s,&mut events,&mut src,vec![player,own]);
    assert_eq!(chosen["R01"],(0,None));
    assert_eq!(chosen["npc_李鸿瑞"],(0,Some("同学凑的。收据在这儿。".into())));
    let repeat=ask(&s,"npc_李鸿瑞",view,&["收起支票"]);
    assert!(danger_choices(&mut s,&mut events,&mut src,vec![repeat]).is_empty());
    assert_eq!((s.request_attempts,s.logical_calls),(2,2));
    let seen=log.lock().unwrap();
    let (sys,npc)=&seen["r2-npc_李鸿瑞-danger-0"];
    assert!(sys.contains("叫的是你")&&!sys.contains("马尔斯"));
    assert!(npc.contains(view));
    for w in ["主神","轮回","布里斯班","个人天赋","神赐","复仇誓约","你平时擅长","调查员"]{
        assert!(!npc.contains(w)&&!sys.contains(w),"{w}");
    }
    let (sys,hero)=&seen["r2-R01-danger-0"];
    assert!(sys.contains("叫的是别人"));
    assert!(hero.contains(&s.world.world_rules[0]));
    for word in ["收据","旧案地址","想扣住支票","河畔大学","尚未说出口","鞋店","洗地机"]{
        assert!(!hero.contains(word)&&!sys.contains(word));
    }
    assert!(events.public_entries().is_empty());
    assert!(!events.review_jsonl().contains("收据"));
}

#[test]
fn personal_training_is_visible_without_teaching_everyone_the_same_trade(){
    let mut s=state();
    let peers=[("R01","情报搜集","倒卖情报"),("R02","强袭","自己扛"),("R03","急救","护理"),("R04","驾驶","救护车"),("R05","谈判","调解员")];
    for (id,skill,experience) in peers{
        let q=ask(&s,id,"你在后院车库。眼下同处的还有李鸿瑞。\n就在这一刻，车钥匙还插在车里。",&["招呼他上车","拿走钥匙"]);
        let user=&q.request.user_prompt;
        assert!(user.contains(skill)&&user.contains(experience),"{id}");
        let c=s.character(id).unwrap();
        assert!(user.contains(&c.speech_style)&&user.contains(&c.personality));
        if let Some(t)=&c.inborn_talent{assert!(user.contains(&t.name))}
        if let Some(t)=&c.innate_talent{assert!(user.contains(&t.stage().unwrap().name))}
        assert_eq!(user.contains("夜班救护车"),id=="R04");
        assert_eq!(user.contains("调解员"),id=="R05");
        assert!(user.ends_with("1. 招呼他上车\n2. 拿走钥匙"));
        assert!(maingodspace_ai::estimate_tokens(user)+maingodspace_ai::estimate_tokens(&q.request.system_prompt)<=s.constants.context.input_token_limit);
    }
    s.world.world_data_version="2.2.0".into();
    assert!(ask(&s,"R01","",&["等"]).performance.is_none());
    s.world.world_data_version="2.2.1".into();
    s.world.world_id="另一个世界".into();
    assert!(ask(&s,"R01","",&["等"]).performance.is_none());
}

#[test]
fn a_previous_room_or_an_absent_speaker_cannot_address_the_driver(){
    let s=state();
    let calls=|now:&str|{
        let v=format!("你在后院车库。眼下同处的还有阿岚、大孟。\n{now}\n就在这一刻，车还没发动。");
        ask(&s,"R04",&v,&["开车","看住后门"]).request.system_prompt
    };
    let called="在后院车库，阿岚说“程诺，你来开车行吗？”";
    assert!(calls(called).contains("叫的是你"));
    assert!(calls("在后院车库，阿岚说“程诺、大孟，帮我一下。”").contains("叫的是你"));
    assert!(calls("在后院车库，大孟说“阿岚，他还醒着吗？”").contains("叫的是别人"));
    assert!(!calls("在后院车库，阿岚说“大孟的衣服呢？”").contains("叫的是别人"));
    assert!(calls("在后院车库，程诺说“等我一下。”").contains("已经是你在说"));
    for former in ["在二楼卧室，阿岚说“程诺，过来！”","在后院车库，马尔斯说“程诺，过来！”",
       &format!("{called}\n在二楼卧室，门开了。\n在后院车库，门又开了。"),
       &format!("{called}\n在后院车库，门开了。\n在后院车库，灯亮了。\n在后院车库，人散了。")]{
        assert!(!calls(former).contains("叫的是你"));
    }
}

#[test]
fn spoken_claims_cannot_swap_the_action_or_fill_in_the_silent_roles_line(){
    let mut s=state();s.round=12;
    let v="你在后院车库。眼下同处的还有阿岚、程诺。\n在后院车库，阿岚说“车门开着，快上车！”\n就在这一刻，伤员不能说话。";
    let (mut src,seen)=gateway(&[
        ("R01",2,"我来开车。"),("R02",1,"车门开着，快上车！"),("R03",2,"我来照看伤员，你开车。"),
        ("R04",1,"别推他，我来开车。"),("R05",2,"我来照看伤员。"),("npc_守卫",1,"我不替你背这个锅。"),
        ("npc_胖子",1,"你先下去。")]);
    let mut batch=vec![];
    for id in ["R01","R02","R03","R04","R05"]{
        let view=if id=="R05"{"就在这一刻，你无法说话。"}else{v};
        batch.push(ask(&s,id,view,&["开车离开","照看伤员"]));
    }
    batch.push(ask(&s,"npc_守卫","你是守卫。你今晚的任务是守住后门。",&["守在门口"]));
    batch.push(ask(&s,"npc_胖子","你是胖子。\n只有你和队友知道的私下委托。",&["把支票退回去"]));
    let mut events=EventBuilder::default();
    let picks=danger_choices(&mut s,&mut events,&mut src,batch);
    assert_eq!(picks["R01"],(1,None));
    assert_eq!(picks["R02"],(0,None));
    assert_eq!(picks["R03"],(1,Some("我来照看伤员，你开车。".into())));
    assert_eq!(picks["R04"],(0,Some("别推他，我来开车。".into())));
    assert_eq!(picks["R05"],(1,None));
    assert_eq!(picks["npc_守卫"].1.as_deref(),Some("我不替你背这个锅。"));
    assert!(!picks.contains_key("npc_胖子"));
    assert_eq!(seen.lock().unwrap().len(),6);
    assert_eq!(events.entries.iter().filter(|e|e.payload["reason"]=="private_context").count(),1);
}

#[test]
fn current_business_takes_precedence_over_an_earlier_remark(){
    let s = state();
    let office = "你在残梦事务所。眼下同处的还有马尔斯、李鸿瑞。\n在残梦事务所，李鸿瑞说“上回就在这儿见过他。”";
    let cue = |now:&str| ask(&s, "R01", &format!("{office}\n就在这一刻，{now}"), &["问他在哪儿见过院长"]).request.system_prompt;
    assert!(cue("你想当面问他什么？只问一件。").contains("只把所选的那一件事问出口"));
    assert!(cue("你要定下条件。").contains("对方在等你开价"));
    assert!(cue("他先问你是不是警察。").contains("回应他"));
    let fork = cue("能分开也能同行。");
    assert!(fork.contains("想结伴") && !fork.contains("大学") && !fork.contains("李鸿瑞"));
    assert!(!cue("支票还在桌上。").contains("对方在等你开价"));
}

#[test]
fn an_unrevealed_identity_is_not_part_of_a_cry_for_help(){
    let s = state();
    let view = "你是执行官。\n你在董事会议厅。眼下同处的还有大孟。\n就在这一刻，你是深潜者。不要自报秘密。";
    let q = ask(&s,"npc_执行官",view,&["向窗外求救","靠近电梯"]);
    let role = q.performance.as_ref().unwrap();
    assert!(role.line("让开，我是深潜者！",0,view).is_none());
    assert_eq!(role.line("楼下有人吗？快来帮我！",0,view).as_deref(),Some("楼下有人吗？快来帮我！"));
    let v = "你在董事会议厅。眼下同处的还有执行官。";
    let hero = ask(&s,"R02",v,&["守着门"]);
    assert!(!hero.request.system_prompt.contains("深潜者"));
    assert!(!hero.request.user_prompt.contains("深潜者"));
}

#[test]
fn unsigned_briefing_is_stopped_before_the_gateway() {
    let mut s = state();
    let (mut source, sent) = gateway(&[("npc_胖子", 1, "收据呢？")]);
    let view = format!("你是胖子。\n{}", s.world.world_rules[0]);
    let q = ask(&s, "npc_胖子", &view, &["查看收据"]);
    assert!(q.request.user_prompt.is_empty());
    let mut events = EventBuilder::default();
    assert!(danger_choices(&mut s, &mut events, &mut source, vec![q]).is_empty());
    assert!(sent.lock().unwrap().is_empty());
    assert_eq!(s.request_attempts, 0);
    assert_eq!(events.entries[0].payload["reason"], "private_context");
}

#[test]
fn duplicate_claim_is_quiet_but_an_objection_or_a_request_can_be_heard() {
    let s = state();
    let view = "你在后院车库。眼下同处的还有大孟。\n在后院车库，大孟说“我来开车。”\n就在这一刻，车还没发动。";
    let q = ask(&s, "R04", view, &["开车", "照看伤员"]);
    let role = q.performance.as_ref().unwrap();
    assert!(role.line("我开车。", 0, view).is_none());
    assert!(role.line("我来开车。", 1, view).is_none());
    assert_eq!(role.line("不行，你手还在抖。我开车。", 0, view).as_deref(), Some("不行，你手还在抖。我开车。"));
    assert_eq!(role.line("你开车，我来照看伤员。", 1, view).as_deref(), Some("你开车，我来照看伤员。"));
    assert_eq!(role.line("你能开车吗？", 1, view).as_deref(), Some("你能开车吗？"));
}
