//! 《雾钟公馆》一回合推进一次桌面阶段。引擎负责时钟、付费、落盘和结算。
//! 留声机上的公证记录与每位住客的密封手记分开存。行为模型不接收全体身份表。

use maingodspace_core::model::CharacterCard;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{events::EventBuilder, state::EngineState};

mod minds;
mod night;
mod hearing;
mod voices;
mod actors;
mod lift;

use minds::{Mind, Voice};
use night::Night;
use crate::command::DecisionSource;

const WORLD: &str = "雾钟公馆";
const ROOM: &str = "听证厅";
type Seat = usize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Role { Cutter, Auditor, Lamplighter, Witness }

impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Cutter => "剪声人",
            Self::Auditor => "验音师",
            Self::Lamplighter => "掌灯人",
            Self::Witness => "见证人",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Winner { Keepers, Cutters }
impl Winner {
    fn name(self) -> &'static str {
        match self { Self::Keepers => "守钟方", Self::Cutters => "剪声方" }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Stage { Opening, Night, Dawn, Statements, Hearing, Ballot, Runoff, Verdict, Closed }

#[derive(Serialize, Deserialize)]
struct Guest {
    id: String,
    name: String,
    npc: bool,
    alive: bool,
    // 仅白天放逐时翻牌。夜里失声的席位直到终局才公开身份。
    shown: Option<Role>,
    speech: Option<String>,
    vote: Option<Seat>,
}

#[derive(Serialize, Deserialize)]
struct Trace {
    day: u32,
    seat: Seat,
    // 原声针复核后才有值。未复核的蜡印没有公开的真伪标志。
    authentic: Option<bool>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum ClaimKind { Dark, Clear, Steps, Quiet, Doubt, Support, Question, Rebuttal }

impl ClaimKind {
    fn scan(self) -> bool { matches!(self, Self::Dark | Self::Clear) }
    fn against(self) -> bool {
        matches!(self, Self::Dark | Self::Steps | Self::Doubt | Self::Question | Self::Rebuttal)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Claim {
    day: u32,
    actor: Seat,
    about: Seat,
    kind: ClaimKind,
    verified: Option<bool>,
}

#[derive(Serialize, Deserialize)]
struct Poll {
    day: u32,
    runoff: bool,
    votes: Vec<Option<Seat>>,
    leaders: Vec<Seat>,
}

#[derive(Serialize, Deserialize)]
struct Table {
    day: u32,
    dial: Seat,
    seats: Vec<Guest>,
    #[serde(default)]
    speech_order: Vec<Seat>,
    /// 七席首夜，空椅的副筒只留下行凶者所在的三席范围。名单在天明时公开。
    #[serde(default)]
    resonance: Vec<Seat>,
    claims: Vec<Claim>,
    traces: Vec<Trace>,
    polls: Vec<Poll>,
    attacked: Vec<Seat>,
    phase: String,
    headline: String,
    winner: Option<Winner>,
}

impl Table {
    fn living(&self) -> impl Iterator<Item = Seat> + '_ {
        (0..self.seats.len()).filter(|&i| self.seats[i].alive)
    }

    fn name(&self, i: Seat) -> &str { &self.seats[i].name }

    fn clockwise(&self, i: Seat) -> usize {
        (self.seats.len() + i - self.dial) % self.seats.len()
    }

    fn say(&mut self, actor: Seat, line: String, kind:&str, to:Option<Seat>, live: &mut Live<'_>) {
        let recipient = to.map(|i| self.seats[i].id.clone());
        self.speech_order.push(actor);
        let guest = &mut self.seats[actor];
        debug_assert!(guest.alive);
        let mut message = json!({"kind":"public","body":line,"name":guest.name,"scene_id":ROOM,
            "speech_order":self.speech_order.len(),"dialogue_kind":kind});
        if let Some(id)=&recipient { message["addressed_to"] = json!(id) }
        let parent = live.events.entries.last().filter(|e| kind=="answer" && e.round_id==live.round
            && e.event_type=="CommunicationSent" && e.actor_id==recipient
            && e.payload["dialogue_kind"]=="question" && e.payload["addressed_to"]==guest.id)
            .map(|e|e.event_id.clone());
        live.events.push("CommunicationSent", Some(&guest.id), None,
            message, "public", "ai_intent",
            live.round, &live.corr, live.save_seq);
        if let Some(last) = live.events.entries.last_mut() { last.parent_event_id=parent }
        guest.speech = Some(line);
    }

    fn caption(&mut self, title: &str, headline: String, live: &mut Live<'_>) {
        self.phase = if self.day == 0 { title.into() } else { format!("第 {} 日 · {title}", self.day) };
        self.headline = headline;
        live.announce(&self.phase, &self.headline);
    }

    fn clear_speeches(&mut self) {
        self.speech_order.clear();
        for p in &mut self.seats { p.speech = None }
    }
}

/// 同一剧本只有这一份真相。公开视图必须逐字段组装，绝不序列化此结构给 UI。
#[derive(Serialize, Deserialize)]
struct Case {
    version: u8,
    last_round: u32,
    next: Stage,
    table: Table,
    minds: Vec<Mind>,
    night: Option<Night>,
    nominee: Option<Seat>,
}

struct Live<'a> {
    events: &'a mut EventBuilder,
    round: u32,
    save_seq: u64,
    corr: String,
}
impl Live<'_> {
    fn announce(&mut self, title: &str, text: &str) {
        self.events.push("KeeperBeatPlayed", Some("keeper"), None,
            json!({"beat_id":format!("雾钟_{}_{}", self.round, title), "title":title,
                "scene_id":ROOM, "narration":text}), "public", "program",
            self.round, &self.corr, self.save_seq);
    }
}

/// 每个选择都有独立的确定性种子。增加一句台词不会重洗身份或改变其余人的票。
fn draw(seed: u64, day: u32, purpose: &str, seat: Seat) -> u64 {
    let bytes = Sha256::digest(format!("fog:v1|{seed}|{day}|{purpose}|{seat}").as_bytes());
    u64::from_le_bytes(bytes[..8].try_into().expect("SHA-256 前八字节"))
}

impl Case {
    fn new(state: &EngineState) -> Result<Self, String> {
        let party: Vec<&CharacterCard> = state.active_characters().filter(|c| crate::party::available(c)).collect();
        if !(3..=5).contains(&party.len()) || party.len() != state.active_characters().count() {
            return Err("《雾钟公馆》需要三至五名存活的轮回者出战。".into());
        }
        let count = if party.len() == 3 { 7 } else { 8 };
        let mut seats = Vec::with_capacity(count);
        let mut profiles = Vec::with_capacity(count);
        for &card in &party {
            let name = if party.iter().any(|c| c.id != card.id && c.name == card.name) {
                format!("{}（{}席）", card.name, seats.len() + 1)
            } else { card.name.clone() };
            seats.push(Guest {
                id: card.id.clone(), name, npc: false,
                alive: true, shown: None, speech: None, vote: None,
            });
            profiles.push(Voice::from_card(card));
        }
        let mut residents = voices::RESIDENTS;
        residents.sort_by_key(|(name, _)| draw(state.seed, 0, name, count));
        for (name, voice) in residents {
            if seats.len() == count { break }
            if state.character(name).is_some() || seats.iter().any(|p| p.name == name || p.id == name) { continue }
            // 直播对名册外角色直接显示 actor_id，因此公馆住客以本名作为本局 ID。
            seats.push(Guest {
                id: name.into(), name: name.into(), npc: true,
                alive: true, shown: None, speech: None, vote: None,
            });
            profiles.push(voice.profile());
        }
        if seats.len() != count { return Err("公馆住客与出战名册重名，无法排席。".into()) }
        let mut order: Vec<_> = (0..count).collect();
        order.sort_by_key(|&i| draw(state.seed, 0, "deal", i));
        let mut roles = vec![Role::Witness; count];
        roles[order[0]] = Role::Cutter;
        roles[order[1]] = Role::Cutter;
        roles[order[2]] = Role::Auditor;
        roles[order[3]] = Role::Lamplighter;
        let minds = profiles.into_iter().enumerate().map(|(i, profile)| {
            let partner = match i {
                s if s == order[0] => Some(order[1]),
                s if s == order[1] => Some(order[0]),
                _ => None,
            };
            Mind::new(roles[i], partner, profile, draw(state.seed, 0, "mind", i))
        }).collect();
        Ok(Self {
            version: 1, last_round: 0, next: Stage::Opening, minds, night: None, nominee: None,
            table: Table {
                day: 0, dial: 0, seats, speech_order:vec![], resonance: vec![], claims: vec![], traces: vec![], polls: vec![], attacked: vec![],
                phase: String::new(), headline: String::new(), winner: None,
            },
        })
    }

    fn read(state: &EngineState) -> Result<Self, String> {
        let case: Self = serde_json::from_value(state.scenario_state.clone())
            .map_err(|_| "《雾钟公馆》的听证记录无法读取，已停止本轮，未重抽身份。".to_string())?;
        let t = &case.table;
        let n = t.seats.len();
        let roster = t.seats.iter().filter(|p| !p.npc).count();
        let valid = matches!((n, roster), (7, 3) | (8, 4 | 5)) && case.version == 1
            && case.minds.len() == n && t.dial < n && case.next != Stage::Opening
            && t.speech_order.iter().enumerate().all(|(at,&i)|i<n && !t.speech_order[..at].contains(&i))
            && t.day <= case.last_round && t.day < u32::MAX && case.last_round > 0
            && (t.resonance.is_empty() || (n == 7 && t.resonance.len() == 3
                && t.resonance.windows(2).all(|w| w[0] < w[1]) && t.resonance[2] < n))
            && t.seats.iter().enumerate().all(|(i, s)| {
                !s.id.is_empty() && !t.seats[..i].iter().any(|other| other.id == s.id)
                    && (if s.npc { state.character(&s.id).is_none() }
                        else { state.active_characters().any(|c| c.id==s.id) })
                    && s.vote.is_none_or(|v| v < n && v != i)
                    && s.shown.is_none_or(|r| !s.alive && r == case.minds[i].role)
            })
            && t.traces.iter().all(|x| x.seat < n && x.day <= t.day)
            && t.attacked.iter().all(|&i| i < n && case.minds[i].role != Role::Cutter)
            && t.claims.iter().all(|c| c.actor < n && c.about < n && c.actor != c.about && c.day <= t.day)
            && t.polls.iter().all(|p| p.votes.len() == n && p.day <= t.day
                && p.votes.iter().enumerate().all(|(i, v)| v.is_none_or(|j| i != j && j < n))
                && !p.leaders.is_empty() && p.leaders.iter().all(|&i| i < n))
            && case.minds.iter().enumerate().all(|(i, m)| m.valid(i, &case.minds)
                && m.notes.iter().all(|note|note.day>0 && note.day<=t.day))
            && case.minds.iter().filter(|m| m.role == Role::Cutter).count() == 2
            && case.minds.iter().filter(|m| m.role == Role::Auditor).count() == 1
            && case.minds.iter().filter(|m| m.role == Role::Lamplighter).count() == 1
            && case.nominee.is_none_or(|s| s < n && t.seats[s].alive)
            && (case.next == Stage::Verdict) == case.nominee.is_some()
            && (case.next == Stage::Dawn) == case.night.is_some()
            && case.night.as_ref().is_none_or(|p| p.valid(t, &case.minds))
            && (case.next != Stage::Runoff || t.polls.last().is_some_and(|p| p.day == t.day
                && !p.runoff && p.leaders.len() > 1 && p.leaders.iter().all(|&i| t.seats[i].alive)))
            && (case.next == Stage::Closed) == t.winner.is_some();
        if !valid { return Err("《雾钟公馆》的座次或听证阶段不完整，未继续推演。".into()) }
        let dark = t.living().filter(|&i| case.minds[i].role == Role::Cutter).count();
        let settled = if dark == 0 { Some(Winner::Keepers) }
            else if dark * 2 >= t.living().count() { Some(Winner::Cutters) } else { None };
        if settled != t.winner { return Err("公馆票型与已保存的胜负不一致。".into()) }
        Ok(case)
    }

    fn open(&mut self, live: &mut Live<'_>) {
        let table = &mut self.table;
        table.caption("入席", format!(
            "一九三四年，灯船沉没案重审前夜。厅里坐着{}个人，桌上那卷蜡筒却只够刻一句证词。两名剪声人混在席间。",
            if table.seats.len() == 7 { "七" } else { "八" }), live);
        live.announce("密约", "信封里藏着各自的身份。验音师能查阵营，掌灯人能保一席，见证人能听脚步。剪声人若占半数，录音就归他们。放逐两名剪声人，原声才能出庭。");
        let mut spare = [
            "我的信封没写名字，只有一层湿掉的火漆。",
            "铜铃底下有一串凹痕，跟座号相同。我先收好了。",
            "我把票箱搬近一点。等会儿谁改了票，大家都看得见。",
            "别碰那张水手服，袖口里还缝着孩子的名字。",
        ].into_iter();
        for (i, mind) in self.minds.iter().enumerate() {
            let mut line = voices::arrival(mind.profile.voice);
            if table.seats.iter().any(|s| s.speech.as_deref() == Some(line)) {
                line = spare.next().unwrap_or(line);
            }
            table.say(i, line.into(), "opening", None, live);
        }
        live.announce("干预", "厅中两件旧物还能用。原声针可复核蜡印或验音证词。点亮回声灯，可以挡下一次夜袭或放逐。失声只退出本场听证。");
        self.next = Stage::Night;
    }

    /// 每次可能减员后立即判阵营，绝不让失声者再发言或投票。
    fn check_result(&mut self, state: &mut EngineState, live: &mut Live<'_>) -> bool {
        let active = self.table.living().count();
        let cutters = self.table.living().filter(|&i| self.minds[i].role == Role::Cutter).count();
        if cutters < 2 { evidence(state, live, "剪声人的断刃") }
        let winner = if cutters == 0 {
            evidence(state, live, "公馆胜印");
            if !self.table.seats.iter().any(|s| s.shown.is_some_and(|r| r != Role::Cutter)) {
                evidence(state, live, "无错逐的签名册");
            }
            Winner::Keepers
        } else if 2 * cutters >= active {
            state.objectives_impossible = true;
            Winner::Cutters
        } else {
            return false;
        };
        self.next = Stage::Closed;
        self.table.winner = Some(winner);
        // 宣布胜负到引擎正式结算之间仍有主神指令窗口。已无后续听证，关闭这两项机关。
        for f in state.world.scenes.iter_mut().filter(|s| s.scene_id == ROOM).flat_map(|s| &mut s.facts) {
            if matches!(f.fact_id.as_str(), "原声针" | "回声灯") { f.mutable = false }
        }
        let ending = match winner {
            Winner::Keepers if state.objectives_completed.iter().any(|id| id == "O03") =>
                "无人被错逐。唱针越过最后一道接缝，船长的命令终于传进法庭。『把救生艇放回去，头等舱还没走。』",
            Winner::Keepers =>
                "天光照进公馆，求救声后那句扣下救生艇的命令清晰可辨。书记员把被错逐者的名字补在证人栏里。",
            Winner::Cutters if cutters == 2 =>
                "两个声音一起报了平安。等门外的书记员接过蜡筒，求救那一段已经被截掉了。",
            Winner::Cutters =>
                "最后一个剪声人将备用蜡筒换上转盘。满庭只听见海鸥，沉船那晚仿佛从未有人呼救。",
        };
        self.table.caption("终局", format!("{}胜。{ending}", winner.name()), live);
        let cards = self.minds.iter().enumerate().map(|(i, m)| {
            format!("{}（{}）", self.table.name(i), m.role.name())
        }).collect::<Vec<_>>().join("、");
        live.announce("拆封", &format!("信封全部拆开。{cards}。"));
        let forged = self.table.traces.iter().filter(|x| self.minds[x.seat].role != Role::Cutter)
            .map(|x| format!("第{}夜的{}", x.day, self.table.name(x.seat))).collect::<Vec<_>>();
        if !forged.is_empty() {
            live.announce("蜡印底稿", &format!("检视底稿，{}曾被栽赃。", forged.join("、")));
        }
        true
    }
}

/// 公证物由出战队伍的首位成员代管。客观目标仍按剧本的 objective_rules 读取。
fn evidence(state: &mut EngineState, live: &mut Live<'_>, clue: &str) {
    if state.clues.values().any(|known| known.iter().any(|id| id == clue)) { return }
    if let Some(holder) = state.alive_character_ids().first() {
        state.apply_effect(&format!("gain_clue:{clue}"), holder, live.events, &live.corr);
        state.refresh_objectives();
    }
}

pub fn step(state: &mut EngineState, events: &mut EventBuilder) -> Result<(), String> {
    step_with_roles(state,events,None)
}

pub(crate) fn step_with_roles(
    state:&mut EngineState, events:&mut EventBuilder, source:Option<&mut dyn DecisionSource>,
) -> Result<(),String> {
    if state.world.world_id != WORLD { return Err("听证规则仅适用于《雾钟公馆》。".into()) }
    if state.world_ended.is_some() || state.player_aborted { return Ok(()) }
    if lift::active(state) { return lift::advance(state, events, source) }
    let mut case = if state.scenario_state.is_null() {
        if state.round != 1 { return Err("公馆的听证记录缺失，不能重新抽取身份。".into()) }
        Case::new(state)?
    } else { Case::read(state)? };
    if case.last_round == state.round || case.next == Stage::Closed { return Ok(()) }
    if case.last_round > state.round { return Err("听证进度晚于当前回合，未重复执行。".into()) }
    let mut live = Live {
        events, round: state.round, save_seq: state.save_seq, corr: format!("r{}-fog", state.round),
    };
    match case.next {
        Stage::Opening => case.open(&mut live),
        Stage::Night => {
            let orders=actors::decide(state,&mut live,source,&case.table,&case.minds,actors::Task::Night,&[]);
            case.nightfall(state.seed, &mut live, &orders)?;
        }
        Stage::Dawn => case.dawn(state, &mut live)?,
        Stage::Statements => case.statements(state, &mut live, source),
        Stage::Hearing => case.hearing(state, &mut live, source),
        Stage::Ballot => case.ballot(state, false, &mut live, source)?,
        Stage::Runoff => case.ballot(state, true, &mut live, source)?,
        Stage::Verdict => case.verdict(state, &mut live)?,
        Stage::Closed => return Ok(()),
    }
    case.last_round = state.round;
    state.scenario_state = serde_json::to_value(case).map_err(|_| "无法保存听证进度".to_string())?;
    Ok(())
}

/// 只交付已公开的内容。即使被淘汰也不能借此看到密封的夜间手记。
pub fn project(state: &EngineState) -> Value {
    if state.world.world_id != WORLD || state.scenario_state.is_null() { return Value::Null }
    if lift::active(state) { return lift::project(state) }
    let Ok(case) = Case::read(state) else { return Value::Null };
    let t = &case.table;
    let players = t.seats.iter().enumerate().map(|(i, p)| {
        let mut view = json!({"id":p.id, "name":p.name, "alive":p.alive, "npc":p.npc, "seat":i+1});
        if let Some(role) = p.shown.or_else(|| t.winner.map(|_| case.minds[i].role)) {
            view["role"] = json!(role.name());
        }
        if let Some(line) = &p.speech {
            view["speech"] = json!(line);
            if let Some(i) = t.speech_order.iter().position(|x| *x==i) {
                view["speech_order"]=json!(i+1);
            }
        }
        if let Some(v) = p.vote { view["vote"] = json!(t.seats[v].id) }
        view
    }).collect::<Vec<_>>();
    let mut view = json!({"mode":"deduction", "phase":t.phase, "headline":t.headline,
        "players":players, "day":t.day});
    if !t.resonance.is_empty() {
        view["echo_seats"] = json!(t.resonance.iter().map(|&i| &t.seats[i].id).collect::<Vec<_>>());
    }
    if let Some(winner) = t.winner { view["winner"] = json!(winner.name()) }
    view
}
