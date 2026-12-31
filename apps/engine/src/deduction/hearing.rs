//! 发言按钟针顺序公开，后发言者能回应前面的证词。投票改为同时密封，统一唱票。

use super::{night::use_device, voices, Case, Claim, ClaimKind as K, EngineState, Live, Poll, Seat, Stage, Table};
use super::{actors::{decide,Task},DecisionSource};

impl Table {
    fn ordered(&self) -> Vec<Seat> {
        let mut order: Vec<_> = self.living().collect();
        order.sort_by_key(|&i| self.clockwise(i));
        order
    }

    fn record(&mut self, c: Claim, text: String, kind:&str, to:Option<Seat>, live: &mut Live<'_>) {
        self.say(c.actor, text, kind, to, live);
        self.claims.push(c);
    }

    pub(super) fn names(&self, ids: &[Seat]) -> String {
        ids.iter().map(|&i| self.name(i)).collect::<Vec<_>>().join("、")
    }
}

impl Case {
    pub(super) fn statements(&mut self, state: &mut EngineState, live: &mut Live<'_>, source:Option<&mut dyn DecisionSource>) {
        let t = &mut self.table;
        let orders=decide(state,live,source,t,&self.minds,Task::Statement,&[]);
        t.clear_speeches();
        t.caption("陈词", format!("从{}起顺时针陈词。任何人都可以自称验音师。原声针能复核验词，也能查验蜡印。", t.name(t.dial)), live);
        for i in t.ordered() {
            let c = orders.statements.get(&i).copied().unwrap_or_else(||self.minds[i].testimony(t, i));
            let mut text = voices::testimony(t, c, self.minds[i].profile.voice);
            if let Some(first) = t.seats.iter().find(|p| p.speech.as_ref() == Some(&text)) {
                text = voices::agreement(t, c, &first.name);
            }
            t.record(c, text, "statement", None, live);
        }
        self.verify(state, live);
        self.next = Stage::Hearing;
    }

    pub(super) fn hearing(&mut self, state: &mut EngineState, live: &mut Live<'_>, source:Option<&mut dyn DecisionSource>) {
        let t = &mut self.table;
        t.caption("当庭质询", "每次只问一席，被点名的人可以反驳。钟响后封票。".into(), live);
        self.verify(state, live);
        let t = &mut self.table;
        let orders=decide(state,live,source,t,&self.minds,Task::Hearing,&[]);
        t.clear_speeches();
        let mut asked = vec![];
        let mut speakers = vec![];
        let limit = if t.living().count() > 4 { 2 } else { 1 };
        // 先给相互矛盾的证词发言权，同一人不会占用两次答辩机会。
        for _ in 0..limit {
            let pair = t.ordered().into_iter().filter(|i| !speakers.contains(i))
                .map(|i| (i, orders.targets.get(&i).copied().unwrap_or_else(||self.minds[i].suspect(t, i))))
                .filter(|(_, x)| !asked.contains(x) && !speakers.contains(x))
                .max_by_key(|&(i, x)| {
                    let clash = t.claims.iter().any(|c| c.day == t.day && c.actor == x
                        && c.about == i && c.kind.against());
                    let disputed = t.claims.iter().any(|c| c.actor == x && c.kind.scan());
                    (clash, disputed, t.pressure(x))
                });
            let Some((actor, about)) = pair else { break };
            let q = Claim { day: t.day, actor, about, kind: K::Question, verified: None };
            let exchange=voices::Challenge::new(t,actor,about);
            t.record(q, exchange.question(t), "question", Some(about), live);
            let mind = &self.minds[about];
            let reply = orders.targets.get(&about).copied().unwrap_or_else(||mind.suspect(t, about));
            let c = Claim { day: t.day, actor: about, about: reply, kind: K::Rebuttal, verified: None };
            t.record(c, exchange.answer(t, reply, mind.profile.voice), "answer", Some(actor), live);
            speakers.extend([actor, about]);
            asked.push(about);
        }
        self.next = Stage::Ballot;
    }

    pub(super) fn ballot(&mut self, state: &mut EngineState, runoff: bool, live: &mut Live<'_>,
        source:Option<&mut dyn DecisionSource>) -> Result<(), String> {
        self.verify(state, live);
        let t = &mut self.table;
        let active = t.ordered();
        let candidates = if runoff {
            let tied = t.polls.last().ok_or("听证记录缺少首轮票型")?.leaders.clone();
            t.clear_speeches();
            live.announce("平票申辩", &format!("请{}依次申辩。只在同票席之间重投。", t.names(&tied)));
            for &i in &tied {
                let mind = &self.minds[i];
                let about = mind.vote(t, i, &tied, true).ok_or("平票席没有其他候选人")?;
                let c = Claim { day: t.day, actor: i, about, kind: K::Rebuttal, verified: None };
                t.record(c, voices::runoff(t, i, about, mind.profile.voice), "runoff", None, live);
            }
            tied
        } else {
            active.clone()
        };
        let task=if runoff {Task::Runoff} else {Task::Vote};
        let orders=decide(state,live,source,t,&self.minds,task,&candidates);
        if !runoff { t.clear_speeches(); }
        let mut votes = vec![None; t.seats.len()];
        let mut counts = vec![0_usize; t.seats.len()];
        // 同票席只申辩，由其余人复投。全体同票时改由所有人复投，仍不能投自己。
        for &i in &active {
            if runoff && candidates.len() < active.len() && candidates.contains(&i) { continue }
            let v = orders.targets.get(&i).copied().or_else(||self.minds[i].vote(t, i, &candidates, runoff))
                .ok_or("听证没有合法投票对象")?;
            votes[i] = Some(v);
            counts[v] += 1;
        }
        let high = counts.iter().copied().max().unwrap_or(0);
        if high == 0 { return Err("票箱没有有效选票".into()) }
        let leaders: Vec<_> = active.iter().copied().filter(|&i| counts[i] == high).collect();
        let mut lines = vec![];
        for (i, v) in votes.iter().enumerate() {
            t.seats[i].vote = *v;
            if let Some(x) = v { lines.push(format!("{}投给{}", t.name(i), t.name(*x))) }
        }
        live.announce(if runoff { "复投票单" } else { "记名票单" }, &format!("{}。", lines.join("，")));
        if !runoff {
            for c in t.claims.iter().filter(|c| c.day == t.day && c.kind == K::Rebuttal) {
                if let Some(v) = votes[c.actor].filter(|&v| v != c.about) {
                    live.announce("改票", &format!("{}答辩时指向{}，落笔却写了{}。",
                        t.name(c.actor), t.name(c.about), t.name(v)));
                }
            }
        }
        t.polls.push(Poll { day: t.day, runoff, votes, leaders: leaders.clone() });
        if leaders.len() > 1 && !runoff {
            t.caption("平票", format!("{}各得{high}票。{}，再平则按天明时公布的钟针顺序裁决。",
                t.names(&leaders), if leaders.len() == active.len() { "全席申辩后重投" } else { "同票席申辩，由其余人复投" }), live);
            self.next = Stage::Runoff;
        } else {
            // active 从当日钟针起点顺时针排列。这里无需抽签，更不查身份。
            let candidate = leaders[0];
            let decision = if leaders.len() > 1 {
                format!("{}复投各得{high}票。钟针从{}起，最先指到{}。", t.names(&leaders), t.name(t.dial), t.name(candidate))
            } else {
                format!("{}以{high}票被提请放逐。", t.name(candidate))
            };
            t.caption(if runoff { "复投裁决" } else { "唱票" },
                format!("{decision}落槌前，回声灯可护下次放逐。"), live);
            self.nominee = Some(candidate);
            self.next = Stage::Verdict;
        }
        Ok(())
    }

    pub(super) fn verdict(&mut self, state: &mut EngineState, live: &mut Live<'_>) -> Result<(), String> {
        let i = self.nominee.take().ok_or("唱票记录缺少放逐对象")?;
        let t = &mut self.table;
        t.clear_speeches();
        let name = t.name(i).to_string();
        let outcome = if use_device(state, live, "回声灯", "护下次放逐", "熄灭") {
            format!("回声灯先响了一声。{name}的放逐被撤销，信封没有拆开。")
        } else {
            let role = self.minds[i].role;
            t.seats[i].shown = Some(role);
            t.seats[i].alive = false;
            t.seats[i].speech = None;
            format!("{name}交出铜铃，退出听证。信封上写着『{}』。", role.name())
        };
        t.caption("落槌", outcome, live);
        if !self.check_result(state, live) { self.next = Stage::Night }
        Ok(())
    }
}
