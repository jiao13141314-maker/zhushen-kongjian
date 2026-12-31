//! 第六版《末班升笼》。旧公馆的存档和角色协议不变。
//! Board 只放在发薪厅公开过的事。Pocket 只给本人。封条 jobs 直到天亮都只由裁定器持有。
use super::{draw, evidence, night::use_device, DecisionSource, EngineState, EventBuilder, Live, Seat};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;

mod choices;
mod shift;
mod hearing;
mod lines;

pub(super) fn active(s: &EngineState) -> bool {
    s.world.world_data_version == "2.0.0"
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Stage { Arrival, Deal, Bill, Night, Dawn, Claims, Question, Answer, Rejoin, Ballot, Runoff, Verdict, Return, Receipt, Closed }

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Ending { Exposed, Raised, Majority, Broken }

impl Ending {
    fn side(self) -> &'static str {
        match self {
            Self::Exposed | Self::Raised => "救井人",
            Self::Majority | Self::Broken => "代班鬼",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Job { Lift, Reverse, Watch(Seat), Call(Seat), Fetch }
impl Job {
    fn oily(self) -> bool { matches!(self, Job::Lift | Job::Reverse) }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Story { Lever, Caller(Seat), Saw(Seat, bool), Salvage, Clean }
impl Story {
    fn claim(self, speaker: Seat) -> (Seat, bool) {
        match self {
            Self::Saw(i, yes) => (i, yes),
            Self::Lever => (speaker, true),
            _ => (speaker, false),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Pocket {
    // 仅两名代班鬼互认。个人的主张可以和本人亲眼所见不一致。
    partner: Option<Seat>,
    salt: u64,
    nerve: u8,
    duty: u8,
    notes: Vec<(u32, Job, Option<bool>)>,
}

#[derive(Serialize, Deserialize)]
struct Person {
    id: String,
    name: String,
    trade: Option<usize>,
    alive: bool,
    // 工号从零起算，展示时统一加一。换牌不会改变席位。
    badge: usize,
    speech: Option<String>,
    vote: Option<Seat>,
}

#[derive(Serialize, Deserialize)]
struct Pin {
    lender: Seat,
    borrower: Option<Seat>,
    holder: Option<Seat>,
    bent: bool,
    installed: bool,
    repaid: bool,
}

#[derive(Serialize, Deserialize)]
struct Print {
    day: u32,
    // 记录当班持牌人。日后还牌不追改底稿。
    badges: Vec<usize>,
    present: Vec<Seat>,
    odd: Option<bool>,
    upper: Option<bool>,
    slips: Option<Vec<(Seat, Seat)>>,
    called: Seat,
    recovered: Option<Seat>,
    checks: Vec<(Seat, bool)>,
    reports: Vec<(Seat, Story)>,
}

#[derive(Serialize, Deserialize)]
struct Poll {
    day: u32,
    runoff: bool,
    votes: Vec<Option<Seat>>,
    leaders: Vec<Seat>,
}

#[derive(Serialize, Deserialize)]
struct Trial {
    asker: Seat,
    speaker: Seat,
    target: Seat,
    claim: bool,
    actual: bool,
    question: String,
    event: String,
    counter: Option<(Seat,String)>,
}

#[derive(Serialize, Deserialize)]
struct Board {
    seats: Vec<Person>,
    pin: Pin,
    // 饭票的去向和是否当众交出可见，没谈成的报价不记进公账。
    ticket: Option<Seat>,
    disclosed: Option<bool>,
    day: u32,
    dial: Seat,
    debt: usize,
    notches: u32,
    cracks: u32,
    phase: String,
    headline: String,
    order: Vec<Seat>,
    records: Vec<Print>,
    polls: Vec<Poll>,
    trial: Option<Trial>,
    nominee: Option<Seat>,
    winner: Option<Ending>,
}

#[derive(Serialize, Deserialize)]
struct Lift {
    version: u8,
    last_round: u32,
    next: Stage,
    public: Board,
    pockets: Vec<Pocket>,
    jobs: Vec<Option<Job>>,
}

impl Board {
    fn living(&self) -> impl Iterator<Item = Seat> + '_ {
        self.seats.iter().enumerate().filter_map(|(i,p)| p.alive.then_some(i))
    }

    fn rank(&self, i: Seat) -> usize {
        (i + self.seats.len() - self.dial) % self.seats.len()
    }

    fn name(&self, i: Seat) -> &str { &self.seats[i].name }
    fn num(&self, i: Seat) -> usize { self.seats[i].badge + 1 }

    fn need(&self) -> u32 {
        self.seats.len() as u32 - 2 + u32::from(self.pin.bent)
    }

    fn status(&self) -> String {
        let pin = if self.pin.installed { "保险销已装好".into() }
            else if let Some(i) = self.pin.holder {
                format!("{}拿着{}保险销", self.name(i), if self.pin.bent { "弯掉的" } else { "完好的" })
            } else { "销子掉在栅门后".into() };
        format!("扶正 {}/{} 格，断齿 {}/3，{}。", self.notches, self.need(), self.cracks, pin)
    }

    fn caption(&mut self, live: &mut Live<'_>, stage: &str, body: String) {
        self.phase = if self.day == 0 { stage.into() } else { format!("第{}班 · {stage}", self.day) };
        self.headline = body;
        self.clear_lines();
        live.announce(&self.phase, &self.headline);
    }

    fn clear_lines(&mut self) {
        self.order.clear();
        for p in &mut self.seats { p.speech = None; }
    }

    fn say(&mut self, live: &mut Live<'_>, i: Seat, kind: &str, to: Option<Seat>, body: String) -> String {
        debug_assert!(self.seats[i].alive && !self.order.contains(&i));
        self.order.push(i);
        let mut p = json!({"kind":"public","name":self.name(i),"scene_id":super::ROOM,
            "body":body,"speech_order":self.order.len(),"dialogue_kind":kind});
        if let Some(j) = to { p["addressed_to"] = json!(self.seats[j].id); }
        self.seats[i].speech = Some(body);
        let entry = live.events.push("CommunicationSent", Some(&self.seats[i].id), None, p,
            "public", "ai_intent", live.round, &live.corr, live.save_seq);
        if kind == "answer" {
            if let (Some(t), Some(e)) = (&self.trial, live.events.entries.last_mut()) {
                e.parent_event_id = Some(t.event.clone());
            }
        }
        entry.event_id
    }

    fn remove(&mut self, i: Seat, live: &mut Live<'_>) {
        self.seats[i].alive = false;
        if self.pin.holder == Some(i) {
            self.pin.holder = None;
            live.announce("脱手", &format!("{}的保险销滚到栅门后。下班得有人放下自己的活，钻进去把它装回去。", self.name(i)));
        }
    }
}

impl Lift {
    fn open(s: &EngineState) -> Result<Self,String> {
        let party = s.active_characters().collect::<Vec<_>>();
        if !(3..=5).contains(&party.len()) || party.iter().any(|c| !crate::party::available(c)) {
            return Err("末班升笼需要三至五名存活的出战队员".into());
        }
        let n = if party.len()==3 { 7 } else { 8 };
        let lender = party.len();
        let mut seats = Vec::new();
        let mut pockets = Vec::new();
        let mut deal = (0..n).collect::<Vec<_>>();
        deal.sort_by_key(|&i| draw(s.seed,0,"lift06/deal",i));
        for i in 0..n {
            let salt = draw(s.seed,0,"lift06/seat",i);
            let (id,name,trade,nerve,duty) = if let Some(c) = party.get(i) {
                let conflict = party.iter().any(|o| o.id != c.id && o.name==c.name)
                    || lines::STAFF.iter().any(|p| p.0 == c.name);
                let name = if conflict { format!("{}（{}席）",c.name,i+1) } else { c.name.clone() };
                let risk = match c.risk_preference.as_str() {"高"=>80,"低"=>25,_=>52};
                (c.id.clone(),name,None,risk,40+(salt%36) as u8)
            } else {
                let k = i-lender;
                let (name,_,nerve,duty) = lines::STAFF[k];
                let mut id = name.to_string();
                while s.character(&id).is_some() { id.push_str("·住客"); }
                (id,name.into(),Some(k),nerve,duty)
            };
            seats.push(Person { id,name,trade,alive:true,badge:i,speech:None,vote:None });
            let partner = if i == deal[0] { Some(deal[1]) }
                else if i == deal[1] { Some(deal[0]) } else { None };
            pockets.push(Pocket { partner,salt,nerve,duty,notes:vec![] });
        }
        let pin = Pin { lender,borrower:None,holder:Some(lender),bent:false,installed:false,repaid:false };
        let public = Board {
            seats,pin,ticket:None,disclosed:None,day:0,dial:(draw(s.seed,0,"lift06/dial",n) % n as u64) as usize,
            debt:lender,notches:0,cracks:0,phase:String::new(),headline:String::new(),order:vec![],
            records:vec![],polls:vec![],trial:None,nominee:None,winner:None,
        };
        Ok(Self { version:2, last_round:0, next:Stage::Arrival, public,pockets,jobs:vec![None;n] })
    }

    fn result(&self) -> Option<Ending> {
        let b = &self.public;
        let ghosts = b.living().filter(|&i| self.pockets[i].partner.is_some()).count();
        if ghosts == 0 { Some(Ending::Exposed) }
        else if 2*ghosts >= b.living().count() { Some(Ending::Majority) }
        else if b.cracks >= 3 { Some(Ending::Broken) }
        else if b.pin.installed && b.notches >= b.need() { Some(Ending::Raised) }
        else { None }
    }

    fn finish(&mut self, state:&mut EngineState, live:&mut Live<'_>) {
        let Some(outcome) = self.result() else { return };
        let b = &mut self.public;
        self.next = Stage::Closed;
        b.winner = Some(outcome);
        let saved = matches!(outcome,Ending::Exposed | Ending::Raised);
        let both = b.pin.repaid && b.seats[b.pin.lender].alive
            && b.pin.borrower.is_some_and(|j| b.seats[j].alive);
        if saved {
            evidence(state,live,"公馆胜印");
            if both { evidence(state,live,"换回的工牌"); }
        } else { state.objectives_impossible = true; }
        for f in state.world.scenes.iter_mut().flat_map(|room| &mut room.facts) {
            if matches!(f.fact_id.as_str(),"显影盘"|"安全索") { f.mutable=false; }
        }
        let ending = match outcome {
            Ending::Exposed => "最后一张湿工牌落地，钟里的手也松了。压住井梯的两条人影散开，井底的人一个接一个爬了上来。高秉顺那根扁担上，十二个饭盒一个不少。",
            Ending::Raised => "销子咬住了。铁笼一停，最先递出来的是十二个摞在一起的饭盒。有人在笼里拿鞋跟敲了一长一短。直到最后一个人上来，绞车也没再倒退。",
            Ending::Majority => "两只手抢一根闸柄，活人已经压不住了。笼门拉开，里面穿着去年的工衣。账房那本空白的簿子上，十二份夜饭全勾成了丧饭。",
            Ending::Broken => "第三颗齿弹进显影盘，铁笼一路滑到了井底。点工夹里吐出十二张没领过的饭票，票上盖的都是明天的日期。",
        };
        b.caption(live,"终局",format!("{}胜。{ending}",outcome.side()));
        if let Some(i) = b.pin.borrower {
            let line = if both && saved { "两人把工牌翻过来，背面都多了一道挤出来的指印。十二个人，挨个按的。" }
                else if b.pin.repaid { "两块工牌早已各归原主。窗里传来一句，今天发不了钱了。" }
                else if b.pin.installed { "销子装上了，换出去的牌却再也没凑成一对。" }
                else { "那张换牌的收条还压在茶杯下，交销一栏空着。" };
            live.announce("收条", &format!("任红缨跟{}换过牌。{line}",b.name(i)));
        }
        if let Some(owner)=b.ticket {
            let scene=match (b.seats[owner].trade,b.disclosed) {
                (Some(1),Some(false))=>"罗知行把旧账簿锁好。高家的喜钱够了，十二个工人的名字却还得靠家里人一个个来认。",
                (Some(1),_)=>"账房的算盘下压着十二张饭票。这十二个人，罗知行再也没法拿一页白纸打发了。",
                (Some(3),_)=>"饭票夹进一份去年的抚恤申请。蒲巧珍在末尾补了一行，先查灶房发出去几双筷子。",
                _=>"高家门口那床喜被，四角还差两朵花。送饭的扁担上多了一只布袋，里头装着十二份没结的账。",
            };
            live.announce("喜钱",scene);
        }
        let names=(0..b.seats.len()).filter(|&i| self.pockets[i].partner.is_some())
            .map(|i| b.name(i)).collect::<Vec<_>>().join("、");
        live.announce("去年那页",&format!("热气烘干发薪簿，两个湿指印底下露出了名字。{names}。"));
    }
}

pub(super) fn advance(s:&mut EngineState, events:&mut EventBuilder, source:Option<&mut dyn DecisionSource>)
    -> Result<(),String>
{
    let mut game = if s.scenario_state.is_null() {
        if s.round != 1 { return Err("缺少升笼存档，不能重新发牌".into()) }
        Lift::open(s)?
    } else { Lift::restore(s)? };
    if game.last_round == s.round || game.next==Stage::Closed { return Ok(()) }
    if game.last_round.checked_add(1) != Some(s.round) { return Err("升笼班次与回合不符".into()) }
    let mut live = Live { events, round:s.round,save_seq:s.save_seq,corr:format!("r{}-lift",s.round) };
    match game.next {
        Stage::Arrival => game.arrival(&mut live),
        Stage::Deal => game.deal(s,&mut live,source),
        Stage::Bill => game.bill(s,&mut live,source),
        Stage::Receipt => game.receipt(s,&mut live,source)?,
        Stage::Night => game.night(s,&mut live,source),
        Stage::Dawn => game.dawn(s,&mut live)?,
        Stage::Claims => game.claims(s,&mut live,source),
        Stage::Question => game.question(s,&mut live,source)?,
        Stage::Answer => game.answer(s,&mut live,source)?,
        Stage::Rejoin => game.rejoin(s,&mut live,source)?,
        Stage::Ballot => game.ballot(s,&mut live,source,false)?,
        Stage::Runoff => game.ballot(s,&mut live,source,true)?,
        Stage::Verdict => game.verdict(s,&mut live)?,
        Stage::Return => game.give_back(s,&mut live,source)?,
        Stage::Closed => return Ok(()),
    }
    game.finish(s,&mut live);
    game.last_round=s.round;
    s.scenario_state=serde_json::to_value(game).map_err(|_| "升笼记录保存失败".to_string())?;
    Ok(())
}

pub(super) fn project(s:&EngineState) -> Value {
    let Ok(game)=Lift::restore(s) else {return Value::Null};
    let b=&game.public;
    let players=b.seats.iter().enumerate().map(|(i,p)| {
        let mut v=json!({"id":p.id,"name":p.name,"alive":p.alive,"seat":i+1,"npc":p.trade.is_some(),
            "badge":p.badge+1});
        if b.winner.is_some() {
            v["role"]=json!(if game.pockets[i].partner.is_some() {"代班鬼"} else {"救井人"});
        }
        if let Some(msg)=&p.speech {
            v["speech"]=json!(msg);
            if let Some(at)=b.order.iter().position(|&j|j==i) { v["speech_order"]=json!(at+1); }
        }
        if let Some(j)=p.vote { v["vote"]=json!(b.seats[j].id); }
        v
    }).collect::<Vec<_>>();
    let mut v=json!({"mode":"deduction","phase":b.phase,"headline":b.headline,"players":players,
        "day":b.day,"status":b.status()});
    if let Some(end)=b.winner { v["winner"]=json!(end.side()); }
    v
}

mod restore;
mod tickets;
#[cfg(test)]
mod tests;
