//! 对话从公开问句到独立证人席，再回到带房间、父事件和唯一动作的回放。
//! 全部用进程内传输，绝不读取登录或联系线上模型。
use super::*;
use crate::ai_source::{AiDecisionSource, RoutedAiSource};
use maingodspace_core::schema::load_data_dir;
use maingodspace_ai::{LiveRequest, LiveResponse, ProviderKind, Transport, TransportError};
use maingodspace_ai::gateway::{AiGateway,GatewayConfig};
use std::{path::PathBuf, sync::{Arc,Mutex}};

type Inbox=Arc<Mutex<Vec<(String,String)>>>;
struct Lines(Inbox, String);
impl Transport for Lines {
    fn send(&self, request:&LiveRequest)->Result<LiveResponse,TransportError>{
        self.0.lock().unwrap().push((request.request_id.clone(),
            format!("{}\n{}",request.system_prompt,request.user_prompt)));
        Ok(LiveResponse{text:self.1.clone(),..Default::default()})
    }
}
fn service(line:&str)->(RoutedAiSource,Inbox){
    let sent=Inbox::default();
    let calls=sent.clone();
    let reply=line.to_owned();
    let route=RoutedAiSource::with_cast("内场",move |_|{
        let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut cfg=GatewayConfig::from_constants(&root.join("constants.json"))?;
        cfg.recording_enabled=false;
        cfg.provider=ProviderKind::Live;
        cfg.api_key.clear();
        cfg.base_url.clear();
        Ok(AiDecisionSource{data_dir:root,
            gateway:AiGateway::new(cfg,Box::new(Lines(calls.clone(),reply.clone())))?})
    });
    (route,sent)
}
fn house()->EngineState{
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data=load_data_dir(&root).unwrap();
    let mut w=data.worlds.into_iter().next().unwrap();
    w.world_id="内场".into();
    w.world_data_version="2.1.0".into();
    w.starting_scene_id="保安岗".into();
    let mut room=w.scenes.remove(0);
    room.name="保安岗".into();
    room.scene_id=room.name.clone();
    let mut other=room.clone();
    other.name="阁楼".into();
    other.scene_id=other.name.clone();
    w.scenes=vec![room,other];
    let mut s=EngineState::new(data.constants,data.rules,w,data.characters);
    let mut script=crate::keeper::KeeperWorld{ensemble:true,assignment:"只有队内知道的交班条款".into(),..Default::default()};
    script.witnesses=serde_json::from_value(json!({
        "小康":{"seat":"witness_guard","background":"你今天和韩队长值班。"},
        "韩队长":{"seat":"witness_lead","background":"你是这里的领班。"}
    })).unwrap();
    script.incidents=serde_json::from_value(json!([
        {"beat_id":"甲","title":"来电","trigger":["at_scene:保安岗"],"asked":["分机"],
         "knows":"来电显示312。","gesture":"把来电显示给对方看","fallback_narration":"屏幕左上角有一道划痕。",
         "npc":{"name":"小康","line":"选项里的预写原话"}},
        {"beat_id":"乙","title":"时钟","trigger":["at_scene:阁楼"],"asked":["时间"],
         "knows":"停电时是夜里九点。","fallback_narration":"队长摊开双手。","npc":{"name":"韩队长","line":"另一段预写原话"}},
        {"beat_id":"未来","title":"窗台","trigger":["at_scene:保安岗","round_gte:88"],"asked":["雨衣"],
         "knows":"明天的雨衣。","fallback_narration":"没人看见。","npc":{"name":"小康","line":"没发生的事"}}
    ])).unwrap();
    s.keeper_catalog.worlds.clear();
    s.keeper_catalog.worlds.insert(s.world.world_id.clone(),script);
    s.lineup=vec!["R01".into(),"R02".into()];
    s.scene_by_character.insert("R01".into(),"保安岗".into());
    s.scene_by_character.insert("R02".into(),"阁楼".into());
    s.round=4;
    s
}
const ASK:&str="小康，主神让我们天亮前查清所有死者的身份。你接的电话是从哪部座机打来的？";

#[test]
fn old_mission_is_removed_before_either_prompt_and_only_the_shown_gesture_is_recorded(){
    let (mut src,mail)=service(r#"{"line":"312，修鞋摊旁边那部。","gesture":1}"#);
    let mut s=house();
    let mut e=EventBuilder::default();
    for (room,seat,line) in [("阁楼",None,"隔壁同名"),("保安岗",Some("other_guard"),"另一名保安")]{
        e.push("KeeperBeatPlayed",None,None,json!({"scene_id":room,"npc_name":"小康","npc_seat":seat,
            "narration":line,"npc_line":line}),"public","program",3,"old",0);
    }
    crate::events::public_words(&s,&mut e,"R01",ASK,"q");
    let id=e.entries.last().unwrap().event_id.clone();
    crate::drama::answer_now(&mut s,&mut e,&mut src,20);
    let result=e.entries.last().unwrap();
    assert_eq!(result.parent_event_id.as_ref(), Some(&id));
    assert_eq!(result.payload["npc_line"],"312，修鞋摊旁边那部。");
    assert_eq!(result.payload["beat_id"],"甲");
    assert!(result.payload["narration"].as_str().unwrap().contains("划痕"));
    crate::drama::answer_now(&mut s,&mut e,&mut src,20);
    assert_eq!(mail.lock().unwrap().len(),1);
    s.round+=1;
    crate::events::public_words(&s,&mut e,"R01","小康，你记得是几点吗？","q2");
    let (mut follow,old)=service(r#"{"line":"22:30，我看了一眼。","gesture":0}"#);
    crate::drama::answer_now(&mut s,&mut e,&mut follow,20);
    assert_eq!(e.entries.last().unwrap().payload["npc_line"],"22:30，我看了一眼。");
    let q=mail.lock().unwrap()[0].1.clone();
    let r=old.lock().unwrap()[0].1.clone();
    assert!(q.contains("来电显示312") && q.contains("把来电显示给对方看"));
    assert!(!r.contains("把来电显示给对方看") && r.contains("修鞋摊旁边那部"));
    for msg in [q,r]{
        assert!(msg.contains("你接的电话是从哪部座机打来的"));
        for bad in ["主神","死者的身份","交班条款","隔壁同名","另一名保安","停电时","划痕","明天的雨衣","预写原话"]{
            assert!(!msg.contains(bad),"{bad}");
        }
    }
}

#[test]
fn simultaneous_rooms_do_not_steal_the_other_witness_or_repeat_on_restore(){
    let (mut src,mail)=service(r#"{"line":"我刚刚才看过。","gesture":0}"#);
    let mut s=house();
    let mut e=EventBuilder::default();
    crate::events::public_words(&s,&mut e,"R01",ASK,"phone");
    crate::events::public_words(&s,&mut e,"R02","韩队长，停电是什么时候？","clock");
    crate::drama::answer_now(&mut s,&mut e,&mut src,20);
    let mut restored=s.clone();
    crate::drama::answer_now(&mut restored,&mut e,&mut src,20);
    let seen=mail.lock().unwrap();
    assert_eq!(seen.len(),2);
    for (id,msg) in seen.iter(){
        let guard=id.contains("witness_guard");
        assert_eq!(msg.contains("停电"), !guard);
        assert_eq!(msg.contains("座机"),guard);
        assert_eq!(msg.contains("来电显示312"),guard);
    }
    assert!(!s.keeper_fired.iter().any(|id|id=="甲"));
    for a in e.entries.iter().filter(|a|a.event_type=="KeeperBeatPlayed"){
        let q=e.entries.iter().find(|p| Some(&p.event_id)==a.parent_event_id.as_ref()).unwrap();
        assert_eq!(a.payload["scene_id"],q.payload["scene_id"]);
    }
}

#[test]
fn invalid_npc_response_does_not_show_a_gesture_or_read_an_authored_answer(){
    for reply in [r#"{"line":"主神要你们确认身份。","gesture":1}"#,
        r#"{"line":"我看过了。","gesture":17}"#, r#"{"choice":1}"#,r#"{"line":"韩队长：我不信。"}"#] {
        let (mut src,mail)=service(reply);
        let mut s=house();
        let mut e=EventBuilder::default();
        crate::events::public_words(&s,&mut e,"R01",ASK,"q");
        crate::drama::answer_now(&mut s,&mut e,&mut src,15);
        let p=&e.entries.last().unwrap().payload;
        assert_eq!(mail.lock().unwrap().len(),1);
        assert_eq!(p["story_turn"],"no_answer");
        assert_eq!(p["source"],"no_response");
        assert!(p["npc_line"].is_null());
        assert!(!s.keeper_fired.iter().any(|id|id=="甲"));
    }
}
