//! 《偷天换日》夜巡。位置、身份、个人行为各记各的，只按实做的动作裁定。
//! 案底保存在本周目的私有存档。角色不能读案底和队友计数，也不能从动作菜单倒推真相。
use std::collections::{BTreeMap, BTreeSet};

use maingodspace_core::model::{ActionDef, CharacterCard};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{events::EventBuilder, keeper::KeeperWorld, state::EngineState};

#[cfg(test)]
mod tests;

const MALL: &str = "偷天换日";
const COBBLER: &str = "方师傅";
const GUARD: &str = "小康";
const MOTHER: &str = "赵霞";
const DAUGHTER: &str = "小满";
const SHEET: &str = "推床";
const NEAR: &str = "门边";
const FAR: &str = "墙边";

pub(crate) fn active(s: &EngineState) -> bool {
    s.world.world_id == MALL && crate::drama::case_play(s)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Visit {
    looks: Vec<u32>,
    turns: Vec<u32>,
    claims: Vec<(u32, String)>,
    // 贴在自己胸前的照片能挡住一次普通袭击。
    spent: bool,
    #[serde(default)]
    seen: BTreeSet<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Victim {
    place: String,
    moves: u32,
    found: bool,
    known: bool,
}

impl Victim {
    fn at(place: &str, witnessed: bool) -> Self {
        Self { place: place.into(), moves: 0, found: witnessed, known: witnessed }
    }

    fn carry(&mut self, place: &str, hidden: bool) -> bool {
        if self.place == place || (!self.known && (hidden || self.moves > 0)) { return false; }
        self.place = place.into();
        self.moves += 1;
        true
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Night {
    /// 开局确定谁来替班。此后只读存档，不根据掉线、队伍人数或未提交的发言重抽。
    victim: String,
    first_bay: String,
    bodies: BTreeMap<String, Victim>,
    team: BTreeMap<String, Visit>,
    // 每一次已经排定的实操都有唯一场次编号。意图重发、重掷或中途读档都不能多算。
    resolved: BTreeSet<String>,
}
impl Night {
    fn start(seed: u64) -> Self {
        let victim = if seed & 1 == 0 { MOTHER } else { DAUGHTER };
        let first_bay = if seed & 2 == 0 { NEAR } else { FAR };
        let mut bodies = BTreeMap::new();
        bodies.insert(COBBLER.into(), Victim::at("货架底下", false));
        bodies.insert(victim.into(), Victim::at("洗手池", false));
        Self { victim: victim.into(), first_bay: first_bay.into(), bodies, ..Self::default() }
    }

    fn at(&self, place: &str) -> Option<&str> {
        self.bodies.iter().find_map(|(who,b)| (b.place == place).then_some(who.as_str()))
    }
    fn complete(&self) -> bool {
        !self.bodies.is_empty() && self.bodies.values().all(|v| v.known && v.found)
    }
    fn recognized(&self, who: &str) -> bool { self.bodies.get(who).is_some_and(|v| v.known) }
    fn load(s: &EngineState) -> Option<Self> {
        if !active(s) { return None; }
        serde_json::from_value(s.scenario_state["story"]["night"].clone()).ok()
    }
    fn save(&self, s: &mut EngineState) {
        s.scenario_state["story"]["night"] = json!(self);
    }
}

pub(crate) fn open(s: &mut EngineState) {
    if active(s) && s.scenario_state["story"]["night"].is_null() {
        Night::start(s.seed).save(s);
    }
}

fn visit(s: &EngineState, actor: &str) -> Option<Visit> {
    if !active(s) || !s.in_lineup(actor) { return None; }
    let value=&s.scenario_state["story"]["night"];
    if !value.is_object() { return None; }
    serde_json::from_value(value["team"][actor].clone()).ok().or_else(||Some(Visit::default()))
}

/// 个人提示只重述本人真正做过的事。无须从大段回放里猜测，也不教角色隐藏规则。
pub(crate) fn personal(s: &EngineState, actor: &str) -> Option<String> {
    let v = visit(s, actor)?;
    let mut text = format!("我的值班证照片{}。", if v.spent { "已碎" } else { "完好" });
    if !v.looks.is_empty() {
        let rounds = v.looks.iter().map(u32::to_string).collect::<Vec<_>>().join("、");
        text.push_str(&format!("第{rounds}轮我仰头认过人。"));
    }
    if !v.turns.is_empty() { text.push_str(&format!("曾回头{}次。", v.turns.len())); }
    if let Some((_, name)) = v.claims.last() { text.push_str(&format!("上次我报的是{name}。")); }
    Some(text)
}

/// 现场笔录只增加给亲耳听见的人。未播出的证词、程序真相和另一房间的事均不计。
pub(crate) fn witness(s: &mut EngineState, id: &str, room: Option<&str>) {
    let Some(mut n)=Night::load(s) else { return };
    for role in s.active_characters().filter(|c| c.alive && room.is_none_or(|r|s.scene(&c.id).scene_id==r)) {
        n.team.entry(role.id.clone()).or_default().seen.insert(id.into());
    }
    n.save(s);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reason {
    /// 本人听到的这几条旁白合起来才构成依据。没有满足就不使用此推理。
    pub seen: Vec<String>,
    pub weight: i32,
}

/// 单机推断与网络失联时的行动选择。绝不读取哪位遇难、遗体所在或其他队员的印象。
pub(crate) fn weight(s: &EngineState, c: &CharacterCard, a: &ActionDef, book: &KeeperWorld) -> i32 {
    let Some(reasons) = book.inferences.get(&a.action_id) else { return 0 };
    let Some(v) = visit(s, &c.id) else { return 0 };
    reasons.iter().filter(|r| !r.seen.is_empty() && r.seen.iter().all(|id| v.seen.contains(id)))
        .map(|r| r.weight.clamp(-160,160)).sum::<i32>().clamp(-260,260)
}

/// 判词给已经布置好的现场使用，不向模型提供条件本身。
pub(crate) fn test(s: &EngineState, key: &str) -> bool {
    let Some(n)=Night::load(s) else { return false };
    match key {
        "母亲" => n.victim == MOTHER,
        "女儿" => n.victim == DAUGHTER,
        "在场死亡" => n.recognized(GUARD),
        "活着" => !n.bodies.contains_key(GUARD),
        "已认" => n.recognized(&n.victim),
        "未认" => !n.recognized(&n.victim),
        "门边" | "墙边" => n.at(key)==Some(COBBLER),
        "齐了" => n.complete(),
        "有漏" => !n.complete(),
        "还没找到" => n.bodies.values().any(|v|!v.found),
        "碰过禁忌" => n.team.values().any(|v|v.looks.len()>=4),
        "全证" => n.team.values().all(|v|!v.spent && v.looks.len()<4),
        _ => false,
    }
}

/// 一次性分支只发生在仓库停电的那个时点。现场不会为配合玩家猜测而再调换位置。
impl Night {
    fn shuffle(&mut self) -> Result<(), &'static str> {
        let bay = self.first_bay.clone();
        let other = if bay == NEAR { FAR } else { NEAR };
        let decoy = if self.recognized(GUARD) { GUARD } else { self.victim.as_str() }.to_owned();
        let drag = |n: &mut Night, id: &str, place: &str, hidden: bool| -> Result<(), &'static str> {
            if n.bodies.get_mut(id).is_some_and(|v| v.carry(place, hidden)) { Ok(()) }
            else { Err("遗体位置有误，不能再搬动") }
        };
        if self.recognized(GUARD) && self.recognized(&self.victim) {
            // 已经辨认过的人仍能被移走。这一具不再需要重找。
            let id = self.victim.clone();
            drag(self, &id, "空货梯", false)?;
            drag(self, &id, "锁柜", true)?;
        }
        if self.recognized(&decoy) {
            drag(self, &decoy, "卸货架", false)?;
        }
        drag(self, &decoy, other, false)?;
        drag(self, COBBLER, &bay, false)?;
        Ok(())
    }
}

fn tell(s: &EngineState, events: &mut EventBuilder, actor: &str, title: &str, what: &str, corr: &str) {
    let scene=&s.scene(actor).scene_id;
    let id=format!("巡{}_{}_{}",s.round,actor,events.entries.len());
    let parent=events.current_cycle().iter().rev().find(|e| e.round_id==s.round &&
        e.event_type=="WorldAdvanced" && e.actor_id.as_deref()==Some(actor) && e.payload["story_action"]==true)
        .map(|e|e.event_id.clone());
    events.push("KeeperBeatPlayed",Some("keeper"),Some(&id), json!({
        "beat_id":id, "title":title, "narration":what, "field_note":what,
        "scene_id":scene,"story_turn":"incident","source":"script_fallback"
    }),"public","program",s.round,corr,s.save_seq);
    if let Some(e)=events.entries.last_mut(){e.parent_event_id=parent;}
}

fn taboo(s:&mut EngineState, events:&mut EventBuilder, actor:&str, corr:&str, name:&str) {
    let hp = s.character(actor).map_or(0,|c| c.status.hp);
    if hp<=0 {return}
    tell(s, events, actor,"第四次", &format!("{name}扬起脸去认人。下巴才抬起来，膝盖就弯了。旁边的人扶住{name}，手指按在颈侧，已经摸不到脉搏了。"),corr);
    if let Some(c) = s.character_mut(actor) {
        c.alive = false;
        c.status.hp = 0;
    }
    s.deaths_this_world=s.deaths_this_world.saturating_add(1);
    // 禁忌只结算这一次，绝不弹出一个救不了人的扣费按钮，也不消耗装备或首死豁免。
    let decision=crate::intervention::decision_id_for(s.round,actor);
    if !s.handled_decision_ids.contains(&decision) { s.handled_decision_ids.push(decision); }
    events.push("DamageApplied", Some(actor), None, json!({"amount":hp,"hp_after":0}),
        "public","program",s.round,corr,s.save_seq);
    events.push("CharacterDied",Some(actor),None,json!({"cause":"night_taboo","irreversible":true,
        "scene_id":s.scene(actor).scene_id}),"public","program",s.round,corr,s.save_seq);
}

fn ordinary(s:&mut EngineState,events:&mut EventBuilder,actor:&str,corr:&str,name:&str,
            guarded:bool,reason:&str) -> Vec<String> {
    let result=if guarded {
        format!("一只手掐住了{name}的脖子。值班证里传来一声脆响。那只手松开了，照片碎成了几片。")
    } else {
        format!("一只手掐住了{name}的脖子。胸前的塑料套晃了两下，里面早就没有完整的照片了。")
    };
    tell(s,events,actor,"身后那只手",&format!("{reason}{result}"),corr);
    if !guarded {
        // 普通袭击仍可触发防护、首死豁免和主神救援。
        s.apply_effect("damage:1000",actor,events,corr)
    } else { vec![] }
}

/// 先看当前位置有没有本人见过的目标，再允许为该动作写任何记号。
/// 这里只验证能否看到对象，绝不验证报出的名字是否正确。
pub(crate) fn can_identify(s:&EngineState, actor:&str, effect:&str) -> bool {
    let Some((place, claim))=effect.split_once(':') else {return false};
    let room=s.scene(actor).scene_id.as_str();
    let Some(n)=Night::load(s) else {return false};
    let Some(v)=n.team.get(actor) else {return false};
    let visible = match (room,place) {
        ("员工通道",SHEET) => v.seen.contains("D11"),
        ("卸货口", NEAR|FAR) => v.seen.contains("E03") && v.seen.contains("E10"),
        _ => false,
    };
    visible && match claim {
        GUARD => v.seen.contains("B12b"),
        MOTHER|DAUGHTER|COBBLER => true,
        _ => false,
    } && n.at(place).and_then(|id|n.bodies.get(id)).is_some_and(|b|b.found)
}

/// 仅在通过动态前置、实际完成动作以后调用。聊天、推测、读档重播和作废的行动均不是指认。
pub(crate) fn resolve(s:&mut EngineState, actor:&str, effect:&str,
    events:&mut EventBuilder,corr:&str) -> Result<Vec<String>, &'static str> {
    let mut n = Night::load(s).ok_or("未进入夜巡")?;
    let who = s.character(actor).filter(|c| c.alive && s.in_lineup(actor)).ok_or("不在当班名单")?;
    let name = who.name.clone();
    let room = s.scene(actor).scene_id.clone();
    let key = format!("{}:{actor}:{effect}",s.round);
    if !n.resolved.insert(key) { return Ok(vec![]); }
    let mut attack = None;
    let mut notice = None;
    let mut fatal = false;
    let mut clue = None;
    match effect {
        "认人" | "认人回头" | "回头" => {
            let v=n.team.entry(actor.to_owned()).or_default();
            if effect.starts_with("认人") {
                v.looks.push(s.round);
                fatal = v.looks.len()>=4;
            }
            if !fatal && effect.ends_with("回头") {
                v.turns.push(s.round);
                attack=Some(format!("{name}回过头。刚才站在正前方的那个人一下子不见了。"));
            }
        }
        "见证" if room=="中庭" => {
            n.bodies.entry(GUARD.into()).or_insert_with(|| Victim::at("服务台",true));
        }
        "移走" if room=="监控室" => {
            if let Some(k)=n.bodies.get_mut(GUARD) {
                if !k.carry("员工电梯",false) || !k.carry("纸箱后",true) {
                    return Err("这次移动缺少目击依据");
                }
            }
        }
        "推床" if room=="员工通道" => {
            let Some(b)=n.bodies.get_mut(&n.victim) else {return Err("没有找到保洁工")};
            b.found=true;
            // 是当班人搬到亮处检查，不消耗两只鬼的移尸次数。
            b.place=SHEET.into();
        }
        "停电" if room=="卸货口" => { n.shuffle()?; }
        "查验" if room=="卸货口" => {
            for b in n.bodies.values_mut().filter(|b| b.place==NEAR || b.place==FAR) {
                b.found = true;
            }
        }
        "交班" if room=="卸货口" => {
            clue = Some(if n.complete() {"交班完成"} else {"交班遗漏"});
        }
        other if other.starts_with("报:") => {
            let (place, claim) = other.trim_start_matches("报:").split_once(':').ok_or("指认时须指定位置和姓名")?;
            if !matches!(claim, COBBLER|GUARD|MOTHER|DAUGHTER)
                || !((place==SHEET && room=="员工通道") ||
                    (matches!(place, NEAR|FAR) && room=="卸货口")) { return Err("无法在这里指认"); }
            let actual=n.at(place).ok_or("此处没有遗体")?.to_owned();
            let body=n.bodies.get_mut(&actual).ok_or("缺少辨认对象")?;
            if !body.found {return Err("尚未见到遗体")}
            n.team.entry(actor.to_owned()).or_default().claims.push((s.round,claim.to_owned()));
            let label=if place==SHEET {"推床上"}else{place};
            let said=format!("{name}指着{label}的人，向对讲机报了{claim}的名字。");
            if actual == claim {
                if body.known {
                    notice=Some(format!("{said}先前写在交班簿上的那行字亮了一下。还是原来那一行。"));
                } else {
                    body.known=true;
                    notice=Some(format!("{said}交班簿上慢慢洇出一行蓝字，写的正是“{claim}”。"));
                }
            } else { attack=Some(said) }
        }
        _ => return Err("未定义或不在本处的夜巡动作"),
    }
    let guarded=if attack.is_some() {
        let v=n.team.entry(actor.to_owned()).or_default();
        !std::mem::replace(&mut v.spent,true)
    } else {false};
    n.save(s);
    if fatal { taboo(s,events,actor,corr,&name); }
    if let Some(reason)=attack {return Ok(ordinary(s,events,actor,corr,&name,guarded,&reason))}
    if let Some(text)=notice { tell(s,events,actor,"对讲机里的名字",&text,corr); }
    if let Some(id)=clue {return Ok(s.apply_effect(&format!("gain_clue:{id}"),actor,events,corr))}
    Ok(vec![])
}


// Offline dialogue may refer to an earlier fact only if this listener
// witnessed it. An empty list is never evidence for a conclusion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recollection {
    pub seen: Vec<String>,
    pub line: String,
}

pub(crate) fn recall(s: &EngineState, actor: &str, book: &KeeperWorld, beat: &str) -> Option<String> {
    let cases = book.recollections.get(beat)?;
    let v = visit(s, actor)?;
    if !v.seen.contains(beat) { return None; }
    cases.iter()
        .find(|r| !r.seen.is_empty() && r.seen.iter().all(|key|v.seen.contains(key)))
        .map(|r| r.line.clone())
}

/// 单机的岗位按当夜的公开队列轮换。排班只考虑存活与在场，选中后才算本人的
/// 见闻、性格和代价。全员转场不靠队长代办。此函数不参与 Sol 的意图裁定。
pub(crate) fn on_duty(ctx: &crate::command::RoleContext<'_>, book: &KeeperWorld)
    -> crate::command::ScriptPayload
{
    use crate::command::{ActionIntent, ScriptPayload, can_offer_action};
    use maingodspace_core::model::Priority;
    let s=ctx.state;
    let actor=ctx.character_id;
    let Some(me)=s.character(actor) else {return ScriptPayload::Skip};
    let room=s.scene(actor);
    let team=s.lineup.iter().filter(|other|s.character(other).is_some_and(|c|
        crate::party::available(c) && s.scene(other).scene_id==room.scene_id)).collect::<Vec<_>>();
    if team.is_empty() {return ScriptPayload::Skip}
    // 用与身份和位置无关的轮值偏移。没有按案底或最有把握的人挑执行人。
    let slot=(s.round.saturating_sub(1) as usize + (s.seed >> 16) as usize % team.len()) % team.len();
    let chosen=team[slot]==actor;
    let Some(v)=visit(s,actor) else { return ScriptPayload::Skip };
    let knows_count=v.seen.contains("C04a") || v.seen.contains("C04b");
    // 对讲机报过这个位置却没写上名字，同室听众不该在补报时照抄。
    // 只按本人实际看到的公开动作与交班簿结果，不读取别人的目标或未执行的意图。
    let repeated = |action:&str| {
        let Some(place)=action.strip_prefix("补报") else {return false};
        if !v.seen.contains("E11c"){return false}
        let prev=format!("指认{place}");
        ctx.public_events.iter().any(|e|
            e.round_id<s.round && e.visibility=="public" && e.event_type=="WorldAdvanced"
            && e.payload["story_action"]==true && e.payload["scene_id"]==room.scene_id
            && e.payload["action_id"]==prev && e.payload["content_hidden"]!=true)
    };
    let current = room.legal_actions.iter()
        .filter(|a| !matches!(a.action_id.as_str(),"wait"|"observe"))
        .filter(|a| (chosen || a.priority==Priority::Move) && can_offer_action(s,actor,a))
        .max_by_key(|a|{
            let mut score=crate::drama::rank_here(s,me,a,book);
            if repeated(&a.action_id) {score-=230}
            for effect in &a.success_effects {
                if knows_count && effect.starts_with("night:认人") && v.looks.len()>=3 {score-=145}
                if v.spent && effect=="night:回头" && v.seen.contains("C03") {score-=130}
            }
            score
        });
    match current {
        Some(a) => ScriptPayload::Action(ActionIntent{
            character_id:actor.into(),action_id:a.action_id.clone(),target:None,intent_text:a.description.clone()
        }),
        None => ScriptPayload::Skip
    }
}
