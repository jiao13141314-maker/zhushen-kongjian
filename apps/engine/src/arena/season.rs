//! 第二版竞技场。公开痕迹跨拍存档，密封意图只存在于本拍，永远不进读档或投影。
mod bridge;
mod radio;
mod orders;
mod rules;
#[cfg(test)]
mod tests;

use super::{draw, EngineState, EventBuilder, Match, Play, BLUE, RED};
use crate::command::DecisionSource;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Out, Take, Guard, Hit(usize), Trail(usize),
    Pledge, Offer(usize), Accept(usize),
}

#[derive(Default, Serialize, Deserialize)]
struct Seat {
    // 本人上一拍公开校验过哪一席，只能追一拍。
    trail: Option<usize>,
    exposed: bool,
    broken: bool,
    cargo: i32,
    pledge: bool,
    kept: u32,
    bands: u8,
    offers: Option<usize>,
    partners: u8,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Story {
    seats: Vec<Seat>,
    saved: u8,
    channel: u8,
    archive: u8,
    net: Option<usize>,
    turning: bool,
    first_breach: Option<usize>,
    #[serde(default)]
    last_words: String,
}

#[derive(Default)]
struct Outcome {
    checked: bool,
    shield: i32,
    loss: i32,
    hit: bool,
    stopped: bool,
    points: i32,
    target: Option<usize>,
    action: String,
    say: String,
    roll: String,
}

struct Turn {
    round: u32,
    moves: Vec<Move>,
    results: Vec<Outcome>,
    // 只在当拍播送，重进时读正常事件日志。
    beats: Vec<(&'static str, String)>,
}

impl Turn {
    fn note(&mut self, title: &'static str, text: impl Into<String>) {
        self.beats.push((title, text.into()));
    }
}

impl Story {
    pub(super) fn new(n: usize, seed: u64) -> Self {
        Self {
            seats: (0..n).map(|_| Seat::default()).collect(),
            saved: 0, channel: 1 << (seed % 3), archive: 0, net: None,
            turning: false, first_breach: None, last_words: String::new(),
        }
    }

    fn traced(&self, g: &Match, i: usize, j: usize) -> bool {
        self.seats[j].exposed || self.seats.iter().enumerate().any(|(k,s)|
            s.trail == Some(j) && g.same_side(i,k) && g.players[k].hp > 0)
    }

    fn breach(&mut self, i: usize) {
        self.first_breach.get_or_insert(i);
        self.seats[i].broken = true;
        self.seats[i].exposed = true;
    }

    fn validate(&self, g: &Match, teams: bool) -> Result<(),String> {
        let n = self.seats.len();
        if n != g.players.len() || teams != (g.mode=="teams") ||
            (teams && n != 4 && n != 6) || (!teams && !(2..=4).contains(&n)) ||
            !matches!(self.channel,1|2|4) || self.archive > 7 || self.saved > 3 ||
            self.first_breach.is_some_and(|k| k>=n) || self.net.is_some_and(|k| k>=n) ||
            self.seats.iter().enumerate().any(|(i,s)| !(0..=3).contains(&s.cargo)
                || s.bands>7 || s.trail.is_some_and(|k| k>=n || g.same_side(i,k))
                || s.offers.is_some_and(|k| teams || k>=n || k==i)) {
            return Err("竞技存档的席位或现场记录不符".into());
        }
        Ok(())
    }

    pub(super) fn play(
        &mut self, g: &mut Match, state: &mut EngineState, e: &mut EventBuilder,
        source: Option<&mut dyn DecisionSource>, field: &str,
    ) -> Result<(), String> {
        let teams = state.world.world_id == super::TEAMS;
        self.validate(g,teams)?;
        let round = state.round;
        self.stats(g,state);
        let actions = self.decide(g,state,e,source,field);
        let mut t = Turn {round, moves:actions, results:g.players.iter().map(|_|Outcome::default()).collect(), beats:vec![]};
        // 先锁定双方所有选择，之后才掷骰、形成拦截和兑现契约。
        self.resolve(g,state,e,field,&mut t);
        self.publish(g,state,e,&t);
        Ok(())
    }

    fn resolve(&mut self, g:&mut Match, state:&mut EngineState, e:&mut EventBuilder, field:&str, t:&mut Turn) {
        let teams = g.mode == "teams";
        let round = t.round;
        let plays = t.moves.iter().enumerate().map(|(i,m)| match m {
            Move::Hit(j) => Play::Strike(*j),
            Move::Take if !self.seats[i].pledge => Play::Take,
            Move::Guard => Play::Guard,
            _ => Play::Out,
        }).collect::<Vec<_>>();
        let weather = g.outside.resolve(state.seed,round,field,&g.players,&plays);
        self.contest(g,state,e,t,&weather);
        for s in &mut self.seats { s.exposed = false; }
        if teams { self.bridge(g,t); } else { self.radio(g,t); }
        for (i,r) in t.results.iter_mut().enumerate() {
            let p = &mut g.players[i];
            self.seats[i].trail = match t.moves[i] {
                Move::Trail(j) if r.checked && !r.stopped => Some(j), _ => None,
            };
            if t.moves[i] == Move::Out {
                p.action = "离场".into();
                p.shield = 0;
                p.speech.clear();
                p.target.clear();
                continue;
            }
            r.points += weather[i].bonus;
            if weather[i].bonus>0 { r.action.push_str(" · 场外接应"); }
            if r.points!=0 { r.action.push_str(&format!(" {:+}",r.points)); }
            if !r.roll.is_empty() { r.action.push_str(&format!(" · {}",r.roll)); }
            p.hp = (p.hp-r.loss).max(0);
            if r.loss>0 {r.action.push_str(&format!(" · 护甲 −{}",r.loss));}
            if p.hp==0 {r.action.push_str(" · 离场"); self.seats[i].cargo=0; self.seats[i].pledge=false;}
            p.score += r.points;
            p.strikes = if matches!(t.moves[i],Move::Hit(_)) {p.strikes+1} else {0};
            p.shield = r.shield;
            p.action = r.action.clone();
            p.speech = r.say.clone();
        }
        for (i,r) in t.results.iter().enumerate() {
            g.players[i].target = r.target.map(|j|g.players[j].id.clone()).unwrap_or_default();
            if g.players[i].hp==0 || self.seats[i].offers.is_some_and(|j|g.players[j].hp==0) {
                self.seats[i].offers = None;
            }
        }
        g.last_round=round;
        self.verdict(g,t);
        // 此行供现有观战卡和下拍的公开棋面使用，不把合约状态机发往客户端。
        for (i,p) in g.players.iter_mut().enumerate().filter(|(_,p)|p.hp>0) {
            let s=&self.seats[i];
            let detail=if teams {
                if s.pledge {"已押灯".into()}else{format!("携灯{}",s.cargo)}
            } else { radio::tracks(s.bands) };
            p.action.push_str(&format!(" · {detail}"));
            if s.exposed {p.action.push_str(" · 背约暴露");}
            if self.turning && teams && !s.pledge && t.results[i].points>0 && matches!(t.moves[i],Move::Hit(_)|Move::Trail(_)) {
                p.action.push_str(" · 涵洞送灯");
            }
        }
        if g.winner.is_none() && round>=2 {
            g.outside.warn(state.seed,round,teams,&plays);
        }
    }

    fn verdict(&self, g:&mut Match, t:&mut Turn) {
        let teams = g.mode=="teams";
        let n=g.players.len();
        let mut sides=(0..n).filter(|i| !teams || *i==0 || *i==n/2)
            .map(|i|{
                let mut hp=0;
                let mut left=0;
                for (j,p) in g.players.iter().enumerate() {
                    if g.same_side(i,j) { hp+=p.hp; left+=usize::from(p.hp>0); }
                }
                (g.points(i),hp,left,g.players[i].order,i)
            }).collect::<Vec<_>>();
        let live=sides.iter().filter(|x|x.1>0).count();
        if live>0 {sides.retain(|x|x.1>0);}
        sides.sort_unstable_by(|a,b|b.cmp(a));
        let (score,_,_,_,i)=sides[0];
        let toll = if teams {format!("青 {} ∶ {} 赤",g.points(0),g.points(n/2))}
            else {format!("{}人留场 · {}枚夺核",live,g.goal)};
        if live>1 && score<g.goal && t.round<12 {
            g.headline=if teams {
                format!("{toll} · 已接回 {}/3 人",self.saved)
            } else {
                let lamp = self.net.map(|j|format!(" · 网瞄准{}",g.players[j].name)).unwrap_or_default();
                format!("{toll} · 下拍{}{lamp}",radio::track(self.channel))
            };
            return;
        }
        let p=&g.players[i];
        let winner=if teams {p.team.clone()}else{p.name.clone()};
        let why=if live==1 {"独自守到最后"}
            else if sides[0].0==sides[1].0 {
                if sides[0].1!=sides[1].1 {"同分，凭余甲胜出"}
                else if sides[0].2!=sides[1].2 {"同分，留场人数占优"}
                else {"同分同甲，由赛前顺位决胜"}
            } else if live==0 {"全员离场，凭得分胜出"}
            else if sides[1].0>=g.goal {"同时达标，得分更高"}
            else if score>=g.goal {"率先达标"}
            else if teams {"封闸时灯火更多"} else {"封舱时碎片更多"};
        g.winner_id=Some(if teams {winner.clone()} else {p.id.clone()});
        g.winner=Some(winner.clone());
        g.phase=if teams {"封闸"}else{"封舱"}.into();
        g.headline=if teams {format!("{winner}{why} · {toll}")}
            else {format!("{winner}{why} · {score} 枚碎片")};
        let ending=if teams {self.bridge_end(g)} else {self.radio_end(g,i)};
        t.note(if teams {"收据的背面"} else {"请摘下耳机"},ending);
    }

    fn publish(&mut self, g:&Match, state:&EngineState, e:&mut EventBuilder, t:&Turn) {
        let corr=format!("arena-{}",t.round);
        let mut beat=|title:&str, line:&str| {
            e.push("KeeperBeatPlayed",Some("system"),None,
                json!({"title":title,"narration":line,"arena":true}),
                "public","program",t.round,&corr,state.save_seq);
        };
        if t.round==1 {beat(&state.world.name,&state.world.description);}
        let end=t.beats.len()-usize::from(g.winner.is_some());
        for (title,line) in &t.beats[..end] {beat(title,line);}
        // 对话从已执行的动作中选取。履约、背约、追踪优先，台词不包含他人未公开的意图。
        let mut lines=g.players.iter().enumerate().filter(|(_,p)|!p.speech.is_empty())
            .map(|(i,p)|{
                let weight=match t.moves[i] {
                    Move::Accept(_)|Move::Offer(_)|Move::Pledge=>4,
                    _ if self.seats[i].exposed || p.action.contains("履约")=>5,
                    _ if t.results[i].hit || self.seats[i].trail.is_some()=>3,
                    _ if t.results[i].stopped=>2, _=>1,
                };
                (weight,draw(p.order,i,t.round,105),i)
            }).collect::<Vec<_>>();
        lines.sort_unstable_by(|a,b|b.cmp(a));
        let mut spoken=Vec::new();
        for (weight,_,i) in lines {
            let p=&g.players[i];
            if (!spoken.is_empty() && weight<3) || spoken.contains(&p.speech) ||
                self.last_words.lines().any(|q|q==p.speech) {continue;}
            e.push("CommunicationSent",Some(&p.id),None,
                json!({"kind":"public","body":p.speech,"name":p.name}),
                "public","program",t.round,&corr,state.save_seq);
            spoken.push(p.speech.clone());
            if spoken.len()==2 {break;}
        }
        self.last_words=spoken.join("\n");
        if let Some(note)=&g.outside.notice {
            let stage=match note.status.as_str() {"omen"=>"前兆","struck"=>"场外",_=>"消散"};
            e.push("KeeperBeatPlayed",Some("system"),None,
                json!({"title":format!("{stage} · {}",note.title),"narration":note.detail,"incident":note}),
                "public","program",t.round,&corr,state.save_seq);
        }
        let acts=g.players.iter().enumerate().filter(|(_,p)|p.action!="离场").map(|(i,p)|{
            let r=&t.results[i];
            let target=g.players.iter().find(|q|q.id==p.target).map(|q|format!("→{}",q.name)).unwrap_or_default();
            let loss=if p.hp==0 {"，破甲离场".into()}else if r.loss>0 {format!("（甲−{}）",r.loss)}else{String::new()};
            if matches!(t.moves[i],Move::Hit(_)) {
                let how=if r.hit {"命中"}else if p.action.contains("被挡住") {"被挡"}else{"未中"};
                let marks=if r.points!=0 && p.action.contains("涵洞送灯") {format!("，涵洞送灯 {:+}",r.points)}
                    else if r.points!=0 {format!(" {:+}",r.points)}else{String::new()};
                format!("{}{}{}{}{}{}",p.name,if g.mode=="teams"{"截击"}else{"突袭"},target,how,marks,loss)
            } else {
                let who=if t.moves[i]==Move::Guard && p.action.starts_with("护送") && !p.action.starts_with("护送同伴") {""}else{&target};
                format!("{}{}{}{}",p.name,p.action.split('·').next().unwrap_or("").trim(),who,loss)
            }
        }).collect::<Vec<_>>().join("，");
        e.push("KeeperBeatPlayed",Some("system"),None,
            json!({"title":g.phase,"narration":format!("{}。{}。",g.headline,acts),"arena":true}),
            "public","program",t.round,&corr,state.save_seq);
        for (title,line) in &t.beats[end..] {
            e.push("KeeperBeatPlayed",Some("system"),None,
                json!({"title":title,"narration":line,"arena":true}),
                "public","program",t.round,&corr,state.save_seq);
        }
    }
}
