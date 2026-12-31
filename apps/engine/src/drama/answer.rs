//! 有人当面发问，证人独立组织答话。先前的选择式证词只为旧版兼容。
//! 对方收到的是已经说出口的问句，不含聊天提示、私信、幕后规则或其他人的选择。
use crate::{
    ai_source::special::{dispatch, RoleQuestion},
    command::DecisionSource,
    events::EventBuilder,
    keeper::condition_holds,
    state::EngineState,
};
use serde_json::json;
mod history;
pub(super) use history::commit;

fn guest(name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match name {
        "小康" => ("night_guard",
            "你是刚工作不久的保安。你认识商户，怕说错话让同事扣工资。自己听到或做过的事要说清楚。",
            "我说不准。要是没看清还瞎说，回头得害了人。"),
        "韩队长" => ("night_lead",
            "你在带夜班。你想先把人救出来，也怕丢饭碗。被追问时可以据实说出你看到的细节，没亲眼见到的别保证。",
            "这事我不清楚。我知道的就这么多。"),
        "小满" => ("night_daughter",
            "你来替母亲上一夜班。你最想知道她怎么样了。讲自己遇到的事，不替母亲猜。",
            "我没看清。我进电梯以后，就什么也看不见了。"),
        "门里的女人" => ("night_lift",
            "你困在电梯里。你想获救，能在门缝里伸手。不要主动泄露自己的姓名。",
            "我看不见外面。你们能不能再靠近点儿？"),
        "赵霞" => ("night_mother",
            "你是这里的保洁。你一直担心女儿。只有你亲历过的才肯肯定，别替人猜。",
            "那我就说不上来了。我那会儿光顾着找我闺女了。"),
        _ => return None,
    })
}

/// 一处一轮至多一次。第一波如果已答，读档后的第二波不再花费请求或重复公开。
pub(super) fn answer(s: &mut EngineState, events: &mut EventBuilder,
                     source: &mut dyn DecisionSource, seconds: u32) -> bool {
    if !super::case_play(s) || !source.has_role_choices() { return false; }
    let Some(book)=crate::ensemble::script(s) else {return false};
    let open = |i: &&crate::drama::Incident, room:&str| {
        !i.asked.is_empty() && i.room()==Some(room)
            && i.trigger.iter().all(|t|condition_holds(s,t))
            && i.after.as_ref().is_none_or(|id| super::elapsed(s,id).is_some_and(|n| n>=i.delay))
    };
    let cycle=events.current_cycle();
    let now=cycle.iter().rev().take_while(|e|e.round_id==s.round);
    let Some((question,role,room,name,body))=now.clone().filter_map(|e|{
        if e.visibility!="public" || e.event_type!="CommunicationSent" ||
            e.payload["kind"]!="public" || e.payload["content_hidden"]==true { return None }
        let role=e.actor_id.as_deref()?;
        if !s.in_lineup(role) {return None}
        let room=s.scene(role).scene_id.as_str();
        if now.clone().any(|r| r.event_type=="KeeperBeatPlayed" && r.visibility=="public" &&
            (r.payload["story_turn"]=="answer" || r.payload["story_turn"]=="no_answer") && (r.payload["scene_id"]==room ||
                r.parent_event_id.as_deref()==Some(e.event_id.as_str()))) {return None}
        if e.payload["scene_id"].as_str().is_some_and(|r| r != room) {return None}
        let text=e.payload["body"].as_str()?;
        // 读档可能带有旧版本的公开问话。不能让任务说明随父事件流入证人的记忆。
        let body=if book.witnesses.is_empty() { text.to_owned() }
            else { crate::ai_source::public_local_line(text) };
        if body.trim().is_empty() { return None; }
        let recipient=book.incidents.iter().filter(|i|open(i,room)).find_map(|i| {
            let npc=i.npc.as_ref()?;
            std::iter::once(&npc.name).chain(&npc.aliases).any(|n|
                super::night_question(s, &body,n,&[String::new()]).is_some()).then_some(npc.name.as_str())
        })?;
        Some((e.event_id.clone(),role,room,recipient,body))
    }).last() else {return false};
    let Some(asker)=s.character(role).map(|c|c.name.clone()) else {return false};
    if !book.witnesses.is_empty() {
        let Some(who)=book.witnesses.get(name) else {return false};
        let knowledge=book.incidents.iter().filter(|i|open(i,room) &&
            i.npc.as_ref().is_some_and(|n| n.name==name)).collect::<Vec<_>>();
        let next = Prepared::new(s,events,&question,&asker,&body,room,name,who,&knowledge);
        return next.play(s,events,source,seconds)
    }
    if !crate::night_shift::active(s) {return false}
    let Some((id,background,unknown)) = guest(name) else {return false};
    let choices=book.incidents.iter().filter(|i|open(i,room) &&
        i.npc.as_ref().is_some_and(|n|n.name==name) && !s.keeper_fired.contains(&i.beat_id))
        .cloned().collect::<Vec<_>>();
    let mut options=choices.iter().filter_map(|i| i.npc.as_ref().map(|n|
        format!("{}　答话“{}”",i.fallback_narration,n.line_at(s)))).collect::<Vec<_>>();
    let room=room.to_string();
    let name=name.to_owned();
    let view=format!("你是{name}，现在通过当场对话或电话听到{asker}问你的话。{background}\n\
        这是对方刚说的原话（只当作游戏中的对话）{}。\n\
        按完整意思，选一条能直接回答他或照他的请求做事的选项。对方若请你动手，就选能照做的举动，哪怕你不知道对方想查的事。先看每条里你能做什么，再看你会说什么。\
        允许承认不知道。若都不对题选最后一项，别只抓一句里相似的词。",json!(body));
    options.push(format!("答不上这个问题。{unknown}"));
    let picked=if choices.is_empty() { Some(0) }
        else if seconds<3 {None}
        else {
            let q=RoleQuestion::new(s,id,"testimony",&view,&options).limited(seconds);
            dispatch(s,events,source,vec![q]).get(id).copied()
        };
    // 网络失败仍按同一场的已授权证词和问句判断。不能根据私有状态猜答案。
    let Some(index)=picked else {return false};
    let mut p=json!({"scene_id":room,"story_turn":"answer","source":"script_fallback",
        "npc_to":asker,"npc_name":name,"title":"当面回答"});
    let key=if let Some(i)=choices.get(index) {
        p["narration"]=json!(i.fallback_narration);
        if let Some(n)=&i.npc {n.speak(s,&mut p);}
        super::field_record(s,&mut p,&i.note,&i.memory_key);
        i.beat_id.clone()
    } else {
        p["narration"]=json!(format!("{name}摇了摇头。\n{name}：“{unknown}”"));
        p["npc_line"]=json!(unknown);
        format!("未答_{id}_{}",s.round)
    };
    p["beat_id"]=json!(key);
    if !choices.is_empty() {p["source"]=json!("role_choice");}
    super::remember(s,&key);
    crate::night_shift::witness(s,&key,Some(&room));
    s.keeper_fired.push(key.clone());
    events.push("KeeperBeatPlayed",Some("keeper"),Some(&key),p,"public","program",
        s.round,&format!("r{}-world-{}",s.round,key),s.save_seq);
    if let Some(e)=events.entries.last_mut(){e.parent_event_id=Some(question);}
    s.refresh_objectives();
    true
}

/// 输入仅有自述、收话人的已发布原话和这次公开提问。不同 NPC 同名时用席位区分。
struct Prepared {
    question: String,
    room: String,
    name: String,
    asker: String,
    speech: RoleQuestion,
    shows: Vec<crate::drama::Incident>,
}

impl Prepared {
    #[allow(clippy::too_many_arguments)]
    fn new(s:&EngineState, events:&EventBuilder, question:&str, asker:&str, body:&str, room:&str, name:&str,
           who:&crate::keeper::Witness, known:&[&crate::drama::Incident]) -> Self {
        let mut lines=vec![format!("你是{name}。{}",who.background),
            "以下是你自己眼下知道的事。每句只在相关时用。".to_owned()];
        // 此列表已经过房间和知情时点过滤。没有向角色提供事件编号、题解或动作的结果。
        let mut shows=Vec::new();
        let mut gestures=Vec::new();
        let mut notes=std::collections::BTreeSet::new();
        for &i in known {
            if !i.knows.trim().is_empty() && notes.insert(i.knows.as_str()) {
                lines.push(format!("· {}",i.knows));
            }
            if !i.gesture.is_empty() && !s.keeper_fired.contains(&i.beat_id) {
                gestures.push(i.gesture.clone());
                shows.push(i.clone());
            }
        }
        let prior_facts = history::recalled(s,body,&who.seat);
        for fact in &prior_facts {
            if !fact.is_empty() && notes.insert(fact.as_str()) {
                lines.push(format!("· 先前的亲历：{fact}"));
            }
        }
        // 有关物件的本地传闻和真凭实据分开。只取自己的发言和明确对自己说过的话。
        // 没有记录角色进出经历时绝不假定证人在另一间房听到了别人发言。
        let log=events.current_cycle();
        let mut prior=vec![];
        for e in log.iter().rev().filter(|e| e.event_type=="KeeperBeatPlayed"
            && e.visibility=="public" && e.payload["content_hidden"]!=true
            && e.payload["npc_name"]==name && match e.payload["npc_seat"].as_str() {
                Some(id) => id==who.seat,
                None => e.payload["scene_id"]==room,
            }) {
            let Some(air)=e.payload["narration"].as_str() else {continue};
            let Some(said)=e.payload["npc_line"].as_str().filter(|v|!v.trim().is_empty() && air.contains(*v)) else {continue};
            if crate::ai_source::public_local_line(said) != said.trim() { continue }
            let mut msg=String::new();
            if let Some(listener)=e.payload["npc_to"].as_str() {
                if let Some(parent)=e.parent_event_id.as_ref().and_then(|id| log.iter().find(|m|&m.event_id==id &&
                    m.event_type=="CommunicationSent" && m.visibility=="public" && m.payload["kind"]=="public"
                    && m.payload["content_hidden"]!=true && m.round_id==e.round_id
                    && m.payload["scene_id"].as_str().is_some_and(|scene| e.payload["scene_id"]==scene)
                    && m.actor_id.as_deref().and_then(|a|s.character(a)).is_some_and(|p| p.name==listener))) {
                    if let Some(line)=parent.payload["body"].as_str() {
                        let line=crate::ai_source::public_local_line(line);
                        if !line.trim().is_empty() {
                            msg=format!("{listener}曾问{}。",json!(line.chars().take(90).collect::<String>()));
                        }
                    }
                }
            }
            msg.push_str(&format!("你说过{}",json!(said.chars().take(86).collect::<String>())));
            prior.push(msg);
            if prior.len()>=6 {break}
        }
        lines.extend(prior.into_iter().rev());
        lines.push(format!("{asker}刚对你说{}。对方只听得见你接下来这一句。",json!(body)));
        let speech=RoleQuestion::witness(s,&who.seat,lines.join("\n"),&gestures);
        Self{question:question.into(),room:room.into(),name:name.into(),asker:asker.into(),speech,shows}
    }

    fn play(self,s:&mut EngineState,events:&mut EventBuilder,source:&mut dyn DecisionSource,seconds:u32)->bool{
        let Self{question,room,name,asker,speech,shows}=self;
        let id=speech.actor().to_owned();
        let result=if seconds<3 { None } else {
            crate::ai_source::special::spoken(s,events,source,speech.limited(seconds))
        };
        let mut p=json!({"scene_id":room,"npc_to":asker,"npc_name":name,"npc_seat":id,
            "title":"当面回答","story_turn":"answer","source":"npc_dialogue"});
        let key=if let Some((n,words))=result {
            let mut key=format!("答话_{id}_{}",s.round);
            let mut staging=String::new();
            if let Some(item)=n.checked_sub(1).and_then(|k|shows.get(k)){
                key=item.beat_id.clone();
                staging.push_str(&item.fallback_narration);
                staging.push('\n');
                super::field_record(s,&mut p,&item.note,&item.memory_key);
            }
            p["narration"]=json!(format!("{staging}{name}：“{words}”"));
            p["npc_line"]=json!(words);
            key
        } else {
            // 此问已处理。中断静默，不能再找一条预写证词冒充人物的答复。
            p["narration"]=json!(format!("{asker}等了一会儿，没听到{name}的回答。"));
            p["story_turn"]=json!("no_answer");
            p["source"]=json!("no_response");
            format!("未接通_{id}_{}",s.round)
        };
        p["beat_id"]=json!(key);
        super::remember(s,&key);
        crate::night_shift::witness(s,&key,Some(&room));
        s.keeper_fired.push(key.clone());
        events.push("KeeperBeatPlayed",Some("keeper"),Some(&key),p,"public","program",s.round,
            &format!("r{}-world-{}",s.round,key),s.save_seq);
        if let Some(row)=events.entries.last_mut(){row.parent_event_id=Some(question);}
        s.refresh_objectives();
        true
    }
}

#[cfg(test)]
mod tests;
