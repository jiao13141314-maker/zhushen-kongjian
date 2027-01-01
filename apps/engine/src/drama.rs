//! 连载本以现场为单位排程。剧本只能响应已经发生的事，公开呈现只含本次发生的结果。
//! 时点、在场者和抉择随本局快照持久化。旧故事与竞技场不占用这一块数据。

mod answer;
use std::collections::{BTreeMap, BTreeSet};
use maingodspace_core::model::{ActionDef, CharacterCard, Priority};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    command::{can_offer_action, ActionIntent, RoleContext, ScriptPayload},
    ensemble::{npc::Speaker, script},
    events::EventBuilder,
    keeper::{condition_holds, KeeperWorld},
    state::EngineState,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub beat_id: String,
    pub title: String,
    pub trigger: Vec<String>,
    pub fallback_narration: String,
    #[serde(default)]
    pub npc: Option<Speaker>,
    /// 从已发生的那一幕起算。重进场、读档均不重置。
    #[serde(default)]
    pub after: Option<String>,
    #[serde(default)]
    pub delay: u32,
    /// 被点名问及相关事时才开口。只能查现场刚刚说出的公开问句。
    #[serde(default)]
    pub asked: Vec<String>,
    /// 证人自己的事实，不能由队员任务、全知旁白、线索摘要自动提取。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub knows: String,
    /// 仅随本人带走的已发生事实。一次性现场演示不会因此解锁。
    #[serde(default)]
    pub retain: bool,
    /// 真实可演的举动。选了才会公开其结果，人物口头声称做过无效。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub gesture: String,
    /// 仅供观众归档的现场摘要，绝不能在事件发生前送给角色或观众。
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub memory_key: String,
}

impl Incident {
    pub fn room(&self) -> Option<&str> {
        self.trigger.iter().find_map(|c| c.strip_prefix("at_scene:"))
    }
    pub fn validate(&self) -> bool {
        !self.beat_id.is_empty() && !self.title.trim().is_empty()
            && !self.trigger.is_empty() && !self.fallback_narration.trim().is_empty()
            && self.npc.as_ref().is_none_or(Speaker::valid)
            && (self.delay == 0 || self.after.is_some())
            && (self.asked.is_empty() || (self.room().is_some() && self.npc.is_some()
                && self.asked.iter().all(|s| !s.trim().is_empty())))
    }
    fn just_asked(&self, state: &EngineState, events: &EventBuilder) -> Option<(String,TopicFit)> {
        let speaker = self.npc.as_ref()?;
        let room = self.room()?;
        events.current_cycle().iter().rev().take_while(|e| e.round_id == state.round)
            .filter(|e| e.event_type == "CommunicationSent" && e.visibility == "public"
                && e.payload["kind"] == "public" && e.payload["content_hidden"] != true)
            .find_map(|e| {
                let who = e.actor_id.as_deref()?;
                let heard = e.payload["body"].as_str()?;
                if !state.in_lineup(who) || state.scene(who).scene_id != room { return None }
                // 指名且为问题。谈论他、否定问他或在别处谈论都不能让 NPC 听见或认作承诺。
                let fit = std::iter::once(&speaker.name).chain(&speaker.aliases)
                    .filter_map(|name| if case_play(state) {
                        night_question(state,heard,name,&self.asked)
                    } else {directed_question(heard, name, &self.asked)}).max()?;
                Some((e.event_id.clone(),fit))
            })
    }
}

// 先认具体的词，再比这一问覆盖了多少相关词。两者相同才沿用剧本顺序。
// 「谁来替病房担保」应优先答担保，不能因为一个「谁」转去讲电话是谁接的。
type TopicFit = (usize,usize);

/// 接受「石满，别动票。你刚才比三和七是什么意思？」。称呼只延续到紧邻
/// 的第二人称追问，关键字只在问句内匹配。转问别人、引用、制止均不算。
fn directed_question(heard: &str, name: &str, topics: &[String]) -> Option<TopicFit> {
    let mut best = None;
    let mut addressed = false;
    for sentence in heard.split_inclusive(['。','？','?','!','！','\n']) {
        let line = sentence.trim();
        let direct = line.strip_prefix(name)
            .filter(|s| s.starts_with(['，',',','、','！','!',':','：',' ','？','?']));
        let follow = addressed && ["你","您","刚才你","刚才您","那你","那您","所以你","所以您"]
            .iter().any(|word|line.starts_with(word));
        let words = direct.unwrap_or(line).trim_start_matches(['，',',','、',':','：',' ']);
        let denied = ["别问","不必问","不要问","不用问","没问","我问的不是","不许问",
            "别回答","不用回答","我不是问","不要回答","你别问","您别问","别跟我说"]
            .iter().any(|s|words.starts_with(s));
        let quoted = words.contains(['“','『','「','‘','"']);
        let question = words.ends_with(['？','?']) && !quoted;
        if (direct.is_some() || follow) && !denied && question {
            let hits=topics.iter().filter(|t|words.contains(t.as_str()));
            if let Some(longest)=hits.clone().map(|t| t.chars().count()).max(){
                best=best.max(Some((longest,hits.count())));
            }
        }
        addressed = direct.is_some() && !question && !denied && !quoted;
    }
    best
}


/// 夜巡里常先叫一声，再交代缘由，最后问一句。只能延续一句，不能把转头问
/// 同伴的话塞给之前的收话人。引用中的问题、第三人称讨论及私聊都没有回应。
fn night_question(s:&EngineState, heard:&str, name:&str, topics:&[String]) -> Option<TopicFit> {
    let mut target=false;
    let mut best=None;
    let switched=|line:&str| s.active_characters().map(|c|c.name.as_str()).chain([
        "韩队长","韩队","队长","小康","康哥","方师傅","老方","方叔","小满","林小满","赵霞","赵姨","赵姐","赵阿姨"
    ]).chain(script(s).into_iter().flat_map(|b| b.incidents.iter()).filter_map(|i|i.npc.as_ref())
        .flat_map(|w| std::iter::once(w.name.as_str()).chain(w.aliases.iter().map(String::as_str))))
        .any(|other| other!=name && !other.is_empty() && line.strip_prefix(other)
        .is_some_and(|tail|tail.starts_with(['，',',','、','！','!',':','：',' ','？','?','你','您'])));
    let mut quoted=false;
    for sent in heard.split_inclusive(['。','？','?','!','！','；',';','\n']) {
        let mut line=sent.trim();
        let was_quote=quoted;
        let mut has_quote=false;
        for ch in line.chars(){
            match ch {
                '“'|'『'|'「'|'‘'=>{has_quote=true;quoted=true}
                '”'|'』'|'」'|'’'=>{has_quote=true;quoted=false}
                '"'=>{has_quote=true;quoted=!quoted}
                _=>{}
            }
        }
        // 引述别人的一问不能算现场追问。自己问一个带引号的词仍算数。
        if was_quote || (has_quote && (quoted || !line.ends_with(['？','?']))) {target=false;continue}
        for prefix in ["请问，","等一下，","等等，","对了，","先别急，","麻烦问一下，","请问"] {
            if let Some(next)=line.strip_prefix(prefix) {line=next.trim();break}
        }
        let head=line.strip_prefix(name).filter(|tail|tail.starts_with(
            ['，',',','、','！','!',':','：',' ','？','?','你','您']));
        let asked_now=head.is_some();
        let words=head.unwrap_or(line).trim_start_matches(['，',',','、',':','：',' ']);
        let denied=["别问","不必问","不要问","不用问","没问","我问的不是","不许问","别回答",
            "不用回答","我不是问","不要回答","你别问","您别问","别跟我说","不是问你","不用说"]
            .iter().any(|w|words.starts_with(w));
        // 电梯里只有一个人能把手伸到门缝。必须是当面请求，不能让
        // “韩队长，让她伸手”或“她把手伸出来了”变成给门里人的第二个问题。
        let through_gap = name=="门里的女人" && !switched(line) &&
            ["能把","能不能","你能","你把","你先把","把左手","把手","请把","麻烦把","可以把","可不可以"]
                .iter().any(|start|line.starts_with(start)) &&
            ["门缝","门底下","门边"].iter().any(|word|line.contains(word)) &&
            ["伸","贴","递","放到"].iter().any(|word|line.contains(word)) &&
            line.contains('手') && !line.contains("她的") && !line.contains("不要");
        let direct=asked_now || (target && !switched(line)) || through_gap;
        target=false;
        if denied || !direct {continue}
        let request=through_gap || words.ends_with(['？','?','吗','呢']) ||
            ["请告诉","告诉我","说说","你还记得","您还记得","我想问","能不能","能说说","先伸","把左手",
             "伸出","露一下","手腕贴","袖子挽","麻烦你","麻烦您","请把","给我看看","给我们看","帮我看",
             "给我看","让我看看","让我们看看","你帮我","你说说","能否","请你","能给","麻烦把","你先说"]
                .iter().any(|t|words.contains(t));
        if !request {target=asked_now;continue}
        let hits=topics.iter().filter(|t|words.contains(t.as_str()));
        if let Some(longest)=hits.clone().map(|t|t.chars().count()).max(){
            best=best.max(Some((longest,hits.count())));
        }
    }
    best
}

/// 旁白可指明刚才真正动手的人。只按已公开的行动回执取名，且必须仍与镜头同室。
/// 选项尚未落定、没有唯一经手者或旧档缺少回执时，退回中性称呼。
pub(crate) fn narrated(state:&EngineState, text:&str, room:Option<&str>) -> String {
    if !text.contains("〔经手·") || !local_cast(state) { return text.to_owned(); }
    let mut result=String::new();
    let mut rest=text;
    while let Some((before,tag))=rest.split_once("〔经手·") {
        result.push_str(before);
        let Some((ref_id,tail))=tag.split_once('〕') else { return result };
        let mut matches=state.clues.iter()
            .filter(|(_,earned)|earned.iter().any(|id|id==ref_id))
            .filter_map(|(id,_)|state.character(id))
            .filter(|c| state.in_lineup(&c.id) && room==Some(state.scene(&c.id).scene_id.as_str()));
        let name = matches.next().filter(|_|matches.next().is_none()).map_or("一名队员",|v|v.name.as_str());
        result.push_str(name);
        rest=tail;
    }
    result.push_str(rest);
    result
}

/// 场记只为已经在现场揭晓的后果署名。只按实际取得的回执认人，
/// 不读取行动意图、密谈和模型理由。多人、不在档、标记有误时宁可不写。
pub(crate) fn field_record(state:&EngineState, p:&mut serde_json::Value, note:&str, key:&str) {
    if note.trim().is_empty() {return}
    let mut out=String::new();
    let mut part=note;
    while let Some((lead,tag))=part.split_once("〔经手·") {
        let Some((clue,tail))=tag.split_once('〕') else {return};
        let mut people=state.clues.iter().filter(|(_,bag)|bag.iter().any(|k|k==clue))
            .filter_map(|(id,_)|state.character(id));
        let Some(who)=people.next() else{return};
        if people.next().is_some(){return}
        out.push_str(lead);
        if state.lineup.iter().filter_map(|id|state.character(id)).any(|c|c.id!=who.id && c.name==who.name){
            let Some(slot)=state.lineup.iter().position(|id|*id==who.id) else {return};
            out.push_str(&format!("{}号位的",slot+1));
        }
        out.push_str(&who.name);
        part=tail;
    }
    out.push_str(part);
    p["field_note"]=json!(out);
    if !key.trim().is_empty(){ p["memory_key"]=json!(key); }
}

pub(crate) fn serial(state: &EngineState) -> bool {
    state.world.world_data_version.starts_with("2.") && script(state).is_some()
}

pub(crate) fn case_play(state: &EngineState) -> bool {
    state.world.world_data_version.starts_with("2.1.") && serial(state)
}

/// 具备独立 NPC 席位的新故事才启用额外的保密、分路与答话约束。
pub(crate) fn local_cast(state: &EngineState) -> bool {
    case_play(state) && script(state).is_some_and(|b| !b.witnesses.is_empty())
}

/// 只有已经坐实且不可挽回的现场条件才触发剧情失败。各组之间为或、组内为且。
pub(crate) fn check_loss(state: &mut EngineState) {
    if serial(state) && script(state).is_some_and(|s| s.fail_when.iter().any(|r|
        !r.is_empty() && r.iter().all(|t| condition_holds(state,t)))) {
        state.objectives_impossible = true;
    }
}

/// 双线本只在新一局分配起点，不移动已开场或读档中的人。
pub(crate) fn opening(state: &mut EngineState) {
    if !serial(state) || state.round != 1 || state.scenario_state["story"].is_object() { return }
    let rooms = script(state).map(|s| s.opening_rooms.clone()).unwrap_or_default();
    // 多人分头搜救按名单轮流落位。旧本仍要求逐人明确指定。
    let rotate = local_cast(state) && rooms.len() >= 2 && rooms.len() < state.lineup.len();
    if (rotate || rooms.len() == state.lineup.len()) && rooms.iter()
        .all(|r| state.world.scenes.iter().any(|s| s.scene_id == *r)) {
        for (id, room) in state.lineup.iter().zip(rooms.iter().cycle()) {
            state.scene_by_character.insert(id.clone(), room.clone());
        }
    }
    state.scenario_state["story"] = json!({"aired":{}});
    crate::night_shift::open(state);
}

pub(crate) fn remember(state: &mut EngineState, id: &str) {
    if serial(state) {
        state.scenario_state["story"]["aired"][id] = json!(state.round);
    }
}

pub(crate) fn elapsed(state: &EngineState, id: &str) -> Option<u32> {
    let when = state.scenario_state["story"]["aired"].get(id)?.as_u64()?;
    state.round.checked_sub(u32::try_from(when).ok()?)
}

pub(crate) fn record_cast(state: &mut EngineState) {
    if local_cast(state) { answer::commit(state) }
}

pub(crate) fn answer_now(state: &mut EngineState, events: &mut EventBuilder,
    source: &mut dyn crate::command::DecisionSource, seconds: u32) {
    let started = std::time::Instant::now();
    let mut left = seconds;
    // 不同房间的第一问互不占位。每次成功都锁定房间和父事件，绝不重复问同一席。
    for _ in 0..state.lineup.len().max(1) {
        if !answer::answer(state, events, source, left) { break; }
        left = seconds.saturating_sub(started.elapsed().as_secs().min(u32::MAX as u64) as u32);
    }
    if !source.has_role_choices() || !script(state).is_some_and(|b|!b.witnesses.is_empty()) {
        interleave(state,events,true);
    }
}

/// 无论选择何种语言模型，NPC 的时机来自现场，绝不从动机或私聊推断触发器。
/// 选择从发言前的一份快照同时产生。每处每阶段最多一个，读档不得再插一条。
pub(crate) fn interleave(state: &mut EngineState, events: &mut EventBuilder, conversations: bool) {
    if !serial(state) { return }
    let Some(s) = script(state) else { return };
    let mut rooms = BTreeSet::new();
    // 自主回答（包括承认不知道）可以没有剧本中的编号。用本轮已经
    // 公开的回答占住这一间屋，也按提问事件去重，包含两次发言之间读档。
    let mut answered = BTreeSet::new();
    if conversations && case_play(state) {
        for event in events.current_cycle().iter().rev().take_while(|e| e.round_id == state.round) {
            if event.visibility != "public" || event.event_type != "KeeperBeatPlayed"
                || event.payload["story_turn"] != "answer" { continue; }
            if let Some(room) = event.payload["scene_id"].as_str() { rooms.insert(room); }
            if let Some(id) = event.parent_event_id.as_deref() { answered.insert(id); }
        }
    }
    let mut picked = Vec::new();
    for incident in &s.incidents {
        if conversations == incident.asked.is_empty() { continue }
        let room = incident.room().unwrap_or("");
        if elapsed(state, &incident.beat_id) == Some(0) {
            rooms.insert(room);
        }
    }
    let mut eligible = Vec::new();
    for i in &s.incidents {
        let room = i.room().unwrap_or("");
        if conversations == i.asked.is_empty() || rooms.contains(room)
            || state.keeper_fired.contains(&i.beat_id)
            || !i.trigger.iter().all(|t| condition_holds(state, t))
            || i.after.as_ref().is_some_and(|id| elapsed(state, id).is_none_or(|n| n < i.delay)) {
            continue
        }
        let (parent,fit) = if conversations {
            let Some((id,fit)) = i.just_asked(state, events) else { continue };
            if answered.contains(id.as_str()) {continue}
            (Some(id),fit)
        } else { (None,(0,0)) };
        eligible.push((i,room,parent,fit));
    }
    if conversations {
        eligible.sort_by_key(|choice| std::cmp::Reverse(choice.3));
    }
    for (i,room,parent,_) in eligible {
        if !rooms.insert(room) {continue}
        let mut p = json!({
            "beat_id":i.beat_id, "title":i.title, "narration":i.fallback_narration,
            "source":"script_fallback", "story_turn": if conversations { "answer" } else { "initiative" }
        });
        if !room.is_empty() { p["scene_id"] = json!(room); }
        field_record(state,&mut p,&i.note,&i.memory_key);
        if let Some(npc) = &i.npc { npc.speak(state, &mut p); }
        if let Some(who) = parent.as_ref()
            .filter(|_| case_play(state))
            .and_then(|id| events.current_cycle().iter().rev().find(|e| &e.event_id == id))
            .and_then(|e| e.actor_id.as_deref())
            .and_then(|id| state.character(id)) {
            p["npc_to"] = json!(who.name);
        }
        picked.push((i.beat_id.clone(), p, parent));
    }
    for (id, payload, parent) in picked {
        remember(state, &id);
        crate::night_shift::witness(state, &id, payload["scene_id"].as_str());
        state.keeper_fired.push(id.clone());
        events.push("KeeperBeatPlayed", Some("keeper"), Some(&id), payload, "public", "program",
            state.round, &format!("r{}-world-{}",state.round,id), state.save_seq);
        if let Some(last) = events.entries.last_mut() { last.parent_event_id = parent; }
    }
    state.refresh_objectives();
}

/// 每个选择有可察觉的实际区别。权重只影响不联网时的一次行动分配，
/// 不能替远端模型下决定、推断同伴想法或覆盖其合法选择。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lean {
    #[serde(default)] pub risk: i32,
    #[serde(default)] pub trust: i32,
}

fn tilt(label: &str) -> i32 {
    if label.contains('高') { 1 } else if label.contains('低') { -1 } else { 0 }
}

pub(crate) fn rank(c: &CharacterCard, option: &ActionDef, s: &KeeperWorld, seed: u64) -> i32 {
    let v = s.lean.get(&option.action_id).cloned().unwrap_or_default();
    let taste = v.risk.clamp(-3,3) * tilt(&c.risk_preference)
        + v.trust.clamp(-3,3) * tilt(&c.trust_tendency);
    // 混入局种与实际在场者。读档、换回放速度和无关对话均不会重抽。
    let mut n = seed;
    for b in c.id.bytes().chain(option.action_id.bytes()) {
        n = n.wrapping_add(u64::from(b)).wrapping_mul(6364136223846793005).rotate_left(13);
    }
    taste * 13 + c.attributes.get(option.effective_check_attr()) * 6 + ((n >> 40) % 97) as i32
}

pub(crate) fn rank_here(state: &EngineState, c: &CharacterCard, option: &ActionDef, book: &KeeperWorld) -> i32 {
    rank(c, option, book, state.seed) + crate::night_shift::weight(state, c, option, book)
}

/// 同一组的方案互斥；没有指定并行时先办眼前一件。允许多个独立任务同时推进的场景
/// 必须明确声明，且每人仍只能提交一次，不在未见队友的房间里给别人派活。
pub(crate) fn local_action(ctx: &RoleContext<'_>, s: &KeeperWorld) -> ScriptPayload {
    let state = ctx.state;
    if !s.inferences.is_empty() && crate::night_shift::active(state) {
        return crate::night_shift::on_duty(ctx, s);
    }
    let me = ctx.character_id;
    let room = state.scene(me);
    let mut used = BTreeSet::new();
    let mut groups = BTreeSet::new();
    let mut assignments = BTreeMap::new();
    let mut people = state.active_characters()
        .filter(|c| crate::party::available(c) && state.scene(&c.id).scene_id == room.scene_id)
        .collect::<Vec<_>>();
    people.sort_by_key(|c| &c.id);
    for a in room.legal_actions.iter().filter(|a| !matches!(a.action_id.as_str(), "wait" | "observe")) {
        let group = s.choices.iter().enumerate().find(|(_,opts)| opts.contains(&a.action_id));
        if let Some((index, _)) = group {
            if !groups.insert(index) { continue }
        }
        let options = room.legal_actions.iter().filter(|option| {
            group.map_or(option.action_id == a.action_id, |(_, opts)| opts.contains(&option.action_id))
        }).collect::<Vec<_>>();
        let selected = people.iter().filter(|c| !used.contains(c.id.as_str()))
            .flat_map(|c| options.iter().copied().filter_map(move |o| {
                can_offer_action(state, &c.id, o).then(|| (*c, o, rank_here(state,c,o,s)))
            })).max_by_key(|(_,_,r)| *r);
        let Some((lead, picked, _)) = selected else { continue };
        if picked.priority == Priority::Move {
            if !assignments.is_empty() { break }
            for person in &people {
                if can_offer_action(state, &person.id, picked) {
                    assignments.insert(person.id.as_str(), picked);
                }
            }
            break
        }
        used.insert(lead.id.as_str());
        assignments.insert(lead.id.as_str(), picked);
        if !s.parallel_rooms.contains(&room.scene_id) || used.len() == people.len() { break }
    }
    let Some(task) = assignments.get(me) else { return ScriptPayload::Skip };
    ScriptPayload::Action(ActionIntent {
        character_id: me.into(), action_id: task.action_id.clone(), target: None,
        intent_text: task.description.clone(),
    })
}

/// 同一件事情两人抢着办，后来者没能执行。只认同室、当轮已经发生的公开动作。
/// 不播失败者准备选择的另一条路、提交的理由和真实姓名以外的角色数据。
pub(crate) fn crossed_actions(
    state: &EngineState, events: &mut EventBuilder, actor: &str, action: &ActionDef, corr: &str,
) {
    if action.visibility != "public" || action.priority == Priority::Move || !serial(state) {
        return;
    }
    let Some(book) = script(state) else { return };
    // 旧 serial 行为「慢了一步」只对声明了互斥分组的剧本（choices 非空）生效；
    // 没有分组数据的剧本里两人碰巧选了同一动作，不当作抢办同一件事。
    if book.choices.is_empty() { return; }
    let scene = &state.scene(actor).scene_id;
    let group = book.choices.iter().find(|list|list.contains(&action.action_id));
    let prior = events.current_cycle().iter().rev()
        .take_while(|e|e.round_id == state.round)
        .find(|e| e.event_type == "WorldAdvanced" && e.visibility == "public"
            && e.payload["story_action"] == true && e.payload["walking"] != true
            && e.payload["content_hidden"] != true && e.payload["scene_id"].as_str() == Some(scene)
            && e.actor_id.as_deref().is_some_and(|id|id != actor)
            && e.payload["action_id"].as_str().is_some_and(|id|
                id == action.action_id || group.is_some_and(|list|list.iter().any(|t|t == id))));
    let Some(first) = prior else { return };
    let Some(lead) = first.actor_id.as_deref().and_then(|id|state.character(id)) else { return };
    let Some(later) = state.character(actor) else { return };
    if lead.name == later.name || !later.alive || !state.in_lineup(&lead.id) { return; }
    let parent=first.event_id.clone();
    let story=format!("{}慢了一步，{}已经抢先动了手。",later.name,lead.name);
    let payload=json!({
        "beat_id":format!("现场让步_{}_{}",state.round,actor), "scene_id":scene,
        "title":"慢了一步", "narration":story, "story_turn":"crossed", "source":"script_fallback"
    });
    events.push("KeeperBeatPlayed",Some("keeper"),None,payload,"public","program",state.round,corr,state.save_seq);
    if let Some(event)=events.entries.last_mut(){event.parent_event_id=Some(parent)}
}

/// 数值只能取剧本给出的整数区间。只有相同类型、同名、同量程的读数窗才连通。
/// 更新各处仪表不等于各处的人都能知道谁做了什么，事件只在操作的地方发出。
pub(crate) fn advance_meter(state: &mut EngineState, actor: &str, spec: &str,
    events: &mut EventBuilder, corr: &str) -> Result<(), &'static str> {
    let (id,raw)=spec.split_once('=').ok_or("读数变化格式无效")?;
    let delta=raw.parse::<i64>().map_err(|_|"读数变化不是整数")?;
    if !serial(state) || delta == 0 {return Err("未启用此读数变化")}
    let here=state.scene(actor);
    let room=here.scene_id.clone();
    let meter=here.facts.iter().find(|f| f.fact_id==id && f.fact_type=="meter" && !f.mutable
        && f.visible_to.iter().any(|id|id=="all")).ok_or("仪表不在这里")?;
    let values=&meter.allowed_values;
    let previous=state.fact_value(&room,id).and_then(serde_json::Value::as_i64).ok_or("当前读数无效")?;
    let (min,max)=values.first().and_then(serde_json::Value::as_i64)
        .zip(values.last().and_then(serde_json::Value::as_i64)).ok_or("量程无效")?;
    if min>=max || i64::try_from(values.len()).ok()!=max.checked_sub(min).and_then(|x|x.checked_add(1))
        || !values.iter().enumerate().all(|(n,x)|x.as_i64()==min.checked_add(n as i64)) {
        return Err("量程必须为连续递增整数")
    }
    let next=previous.saturating_add(delta).clamp(min,max);
    let linked=state.world.scenes.iter().filter(|s|s.facts.iter().any(|f|
        f.fact_id==id && f.fact_type=="meter" && !f.mutable && f.allowed_values==*values
            && f.visible_to.iter().any(|id|id=="all")))
        .map(|s|format!("{}:{id}",s.scene_id)).collect::<Vec<_>>();
    for key in linked { state.facts.insert(key,json!(next)); }
    events.push("WorldFactChanged",Some(actor),None,json!({"scene_id":room,"fact_id":id,"fact_type":"meter",
        "old":previous,"new":next,"scope":"discovered","field_note":format!("{id}从{previous}格变为{next}格。")}),
        "public","program",state.round,corr,state.save_seq);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::CallType;
    use std::path::PathBuf;
    fn scene() -> (EngineState, EventBuilder) {
        let data = maingodspace_core::schema::load_data_dir(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
        let mut w = data.worlds.into_iter().find(|w| w.world_id=="闹鬼屋").unwrap();
        w.world_data_version = "2.0.0".into();
        let a = w.scenes[0].scene_id.clone();
        let b = w.scenes[1].scene_id.clone();
        let mut state = EngineState::new(data.constants,data.rules,w,data.characters);
        state.set_lineup(vec!["R01".into(),"R02".into()]).unwrap();
        let k = serde_json::from_value(json!({
            "ensemble":true,"opening_rooms":[a,b],
            "incidents":[
                {"beat_id":"ask","title":"答话","trigger":[format!("at_scene:{a}")],
                 "fallback_narration":"他把牌子翻过来。","asked":["领用"],
                 "npc":{"name":"何师傅","line":"昨天就领走了。"}},
                {"beat_id":"first","title":"钥匙","trigger":[format!("at_scene:{a}")],
                 "fallback_narration":"何师傅拿出了钥匙。"},
                {"beat_id":"rival","title":"竞争","trigger":[format!("at_scene:{a}"), "round_lt:2"],
                 "fallback_narration":"何师傅收起钥匙。"},
                {"beat_id":"next","title":"换锁","trigger":[format!("at_scene:{b}"), "missing_beat:rival"],
                 "after":"first","delay":2,"fallback_narration":"一把锁落在地上。"}
            ]})).unwrap();
        state.keeper_catalog.worlds.insert("闹鬼屋".into(),k);
        opening(&mut state);
        (state, EventBuilder::default())
    }

    fn read(s:&EngineState, id:&str, e:&EventBuilder) -> Vec<String> {
        RoleContext::from_events(s,id,CallType::Action,0,&e.entries).public_events.into_iter()
            .filter_map(|evt| evt.payload["beat_id"].as_str().map(str::to_owned)).collect()
    }

    #[test]
    fn no_early_repeat_or_remote_witness_after_save() {
        let (mut s,mut e) = scene();
        interleave(&mut s,&mut e,false);
        assert_eq!(read(&s,"R01",&e),["first"]);
        assert!(read(&s,"R02",&e).is_empty());
        let mut restored = EngineState::from_snapshot(&s.to_snapshot(),s.constants,s.rules,s.world).unwrap();
        restored.keeper_catalog = s.keeper_catalog;
        opening(&mut restored);
        interleave(&mut restored,&mut e,false);
        assert_eq!(e.entries.len(),1);
        restored.round = 2;
        interleave(&mut restored,&mut e,false);
        assert_eq!(e.entries.len(),1);
        restored.round = 3;
        interleave(&mut restored,&mut e,false);
        assert_eq!(read(&restored,"R02",&e),["next"]);
        assert_eq!(read(&restored,"R01",&e),["first"]);
        assert!(condition_holds(&restored,"elapsed:first=2"));
        assert!(!condition_holds(&restored,"elapsed:next=1"));
        assert!(condition_holds(&restored,"any:keeper_beat:next|keeper_beat:rival"));
    }

    #[test]
    fn direct_and_one_followup_only_match_the_question_not_the_setup() {
        let topics=vec!["比三".to_string(),"手势".to_string()];
        for yes in ["石满，旧票先不动。你刚才隔着纱门比三和七，是什么意思？",
            "我不知道。石满，刚才的手势是什么意思？","石满！您比三和七指谁?",
            "石满，先别上车。刚才你比三和七是冲着谁的？"] {
            assert!(directed_question(yes,"石满",&topics).is_some(),"{yes}");
        }
        for no in ["我问过石满，他的手势是什么意思？", "石满，你打了个手势。你吃过饭了？",
            "石满，你好。于灯，你刚才的手势呢？","石满，别问他手势的事，好吗？",
            "石满，车来了。先等下。你看过那个手势吗？","石满给谁比三和七？",
            "石满，那人问『手势是什么意思？』","石满，你别问手势了，好吗？","石满，不用回答。你比三干嘛？"] {
            assert!(directed_question(no,"石满",&topics).is_none(),"{no}");
        }
    }

    #[test]
    fn mall_question_only_reaches_the_right_person_even_when_the_first_line_is_context() {
        let (mut s, _) = scene();
        s.world.world_data_version="2.1.0".into();
        let hit=|line:&str,who:&str|night_question(&s,line,who,&["门缝".into(),"手腕".into(),"手机".into()]).is_some();
        for yes in ["小康，你先别动。刚才那通电话是从他手机上打来的吗？","请问，小康，手机能给我看一眼吗？"]{
            assert!(hit(yes,"小康"),"{yes}");
        }
        for no in ["小康，你别问手机的事，好吗？","小康，别急。大孟，他用的手机在哪？",
            "有人说“小康，你手机里还有录音吗？”","小康把手机放下了吗？","我不是问小康，手机给我看看？"]{
            assert!(!hit(no,"小康"),"{no}");
        }
        for yes in ["能把左手伸到门缝这儿，让我看看手腕吗？不用抬头。",
            "门里的女人，把左手伸出来，手腕贴门缝。"] {
            assert!(hit(yes,"门里的女人"),"{yes}");
        }
        for no in ["韩队长，能把她的手伸到门缝让我看看吗？","我们已经看见门缝里的手腕了。","大孟，把手电照到门缝里吗？"]{
            assert!(!hit(no,"门里的女人"),"{no}");
        }
    }

    #[test]
    fn an_answer_without_an_incident_id_survives_the_second_wave_and_snapshot() {
        let (mut s, mut e) = scene();
        s.world.world_data_version="2.1.0".into();
        crate::events::public_words(&s,&mut e,"R01","何师傅，是谁领用的？","first-wave");
        let parent=e.entries.last().unwrap().event_id.clone();
        let room=s.scene("R01").scene_id.clone();
        e.push("KeeperBeatPlayed",Some("keeper"),Some("unsure"),json!({
            "scene_id":room,"story_turn":"answer","beat_id":"未答_现场",
            "npc_name":"何师傅","npc_to":"沈九","npc_line":"这事我不清楚。",
            "narration":"何师傅摇了摇头。"
        }),"public","program",s.round,"answer",1);
        e.entries.last_mut().unwrap().parent_event_id=Some(parent.clone());
        let mut restored=EngineState::from_snapshot(&s.to_snapshot(),s.constants,s.rules,s.world).unwrap();
        restored.keeper_catalog=s.keeper_catalog;
        interleave(&mut restored,&mut e,true);
        crate::events::public_words(&restored,&mut e,"R01","何师傅，昨天领用的呢？","second-wave");
        interleave(&mut restored,&mut e,true);
        assert!(restored.keeper_fired.is_empty());
        assert_eq!(e.entries.iter().filter(|a|a.parent_event_id.as_ref()==Some(&parent)).count(),1);
        assert_eq!(read(&restored,"R01",&e),["未答_现场"]);
        assert!(read(&restored,"R02",&e).is_empty());
        restored.round+=1;
        crate::events::public_words(&restored,&mut e,"R01","何师傅，昨天是谁领用的？","again");
        interleave(&mut restored,&mut e,true);
        assert_eq!(restored.keeper_fired,["ask"]);
    }

    #[test]
    fn only_audible_named_public_question_reaches_supplier() {
        let (mut s,mut e) = scene();
        let question="何师傅，是谁领用的？";
        for (sender,access,kind,words) in [
            ("R02","public","public",question),
            ("R01","private","private",question),
            ("R01","public","private",question),
            ("R01","public","public","没问何师傅，谁领用的？"),
            ("R01","public","public","何师傅，不用领用了。"),
            ("R01","public","public","何师傅，你的饭呢？"),
        ] {
            e.push("CommunicationSent",Some(sender),None,json!({"kind":kind,"body":words}),
                access,"ai_intent",s.round,"talk",1);
            interleave(&mut s,&mut e,true);
            assert!(s.keeper_fired.is_empty());
        }
        crate::events::public_words(&s,&mut e,"R01",question,"direct");
        let asked = e.entries.last().unwrap().event_id.clone();
        interleave(&mut s,&mut e,true);
        interleave(&mut s,&mut e,true);
        assert_eq!(s.keeper_fired,["ask"]);
        let reply = e.entries.last().unwrap();
        assert_eq!(reply.parent_event_id.as_deref(),Some(asked.as_str()));
        assert_eq!(reply.payload["npc_line"],"昨天就领走了。");
        assert_eq!(read(&s,"R01",&e),["ask"]);
        assert!(read(&s,"R02",&e).is_empty());
    }
}

