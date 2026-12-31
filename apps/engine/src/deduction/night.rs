//! 熄灯时各席依据同一份公开记录独立提案。天亮前封存全部结果，读档不能重选。
//! 机关只消费已由引擎付费写入的事实。这里不接触神力、印记、干预次数或回合计时。

use super::{draw, minds::Note, Case, ClaimKind as K, EngineState, Live, Role, Seat, Stage, Table, Trace, ROOM};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize, Deserialize)]
pub(super) struct Night {
    attacker: Seat,
    victim: Seat,
    trace: Seat,
    ward: Option<Seat>,
    watch: Vec<Option<Seat>>,
}

impl Night {
    pub(super) fn valid(&self, t: &Table, minds: &[super::Mind]) -> bool {
        let present = |i: Seat| t.seats.get(i).is_some_and(|p| p.alive);
        present(self.attacker) && present(self.victim) && present(self.trace)
            && self.attacker != self.victim && self.trace != self.victim
            && minds[self.attacker].role == Role::Cutter && minds[self.victim].role != Role::Cutter
            && (self.trace == self.attacker || minds[self.trace].role != Role::Cutter)
            && self.ward.is_none_or(present) && self.watch.len() == t.seats.len()
            && self.watch.iter().enumerate().all(|(i, v)| v.is_none_or(|j| i != j && present(j)))
    }
}

/// 同一次改写只触发一次。普通掌灯人挡下的袭击不消耗主神的回声灯。
pub(super) fn use_device(
    state: &mut EngineState, live: &mut Live<'_>, key: &str, choice: &str, reset: &str,
) -> bool {
    if state.fact_value(ROOM, key).and_then(Value::as_str) != Some(choice) { return false }
    let path = format!("{ROOM}:{key}");
    state.facts.insert(path.clone(), json!(reset));
    live.events.push("WorldFactChanged", Some("system"), None,
        json!({"scene_id":ROOM, "fact_id":key, "field_path":path,
            "before":choice, "after":reset, "old":choice, "new":reset}),
        "public", "program", live.round, &live.corr, live.save_seq);
    true
}

impl Case {
    pub(super) fn nightfall(&mut self, seed: u64, live: &mut Live<'_>, orders:&super::actors::Orders) -> Result<(), String> {
        let t = &mut self.table;
        t.day += 1;
        t.clear_speeches();
        for seat in &mut t.seats { seat.vote = None }
        let active = t.living().collect::<Vec<_>>();
        if active.is_empty() { return Err("公馆已没有能参加听证的席位".into()) }
        t.dial = active[(draw(seed, t.day, "dial", 0) % active.len() as u64) as Seat];
        let mut bids = Vec::new();
        let mut watch = vec![None; t.seats.len()];
        let mut ward = None;
        for i in t.living() {
            let m = &self.minds[i];
            let target=orders.targets.get(&i).copied();
            match m.role {
                Role::Cutter => {
                    if let Some((target, urgency)) = m.strike(t, i, target) {
                        bids.push((i, target, urgency));
                    }
                }
                Role::Lamplighter => ward = target.or_else(||m.ward(t, i)),
                Role::Auditor | Role::Witness => watch[i] = target.or_else(||m.watch(t, i)),
            }
        }
        // 同伙同票照办，分歧时由感受到最大威胁的一人行动。全夜最多剪掉一席。
        let (attacker, victim, _) = bids.into_iter()
            .max_by_key(|&(i, _, score)| (score, draw(seed, t.day, "knife", i)))
            .ok_or("剪声方没有可提交的夜间目标")?;
        let trace = self.minds[attacker].trace(t, attacker, victim);
        self.night = Some(Night { attacker, victim, trace, ward, watch });
        t.phase = format!("第 {} 夜 · 熄灯", t.day);
        let sound = match t.day {
            1 => "钟锤落下，房门从外面锁死了。",
            2 => "水顺着吊灯往下淌。蜡筒倒转了半圈。",
            3 => "雾里有人摇船靠岸，缆绳却没有落在码头上。",
            _ => "走廊里只剩一盏灯。门缝下有一线铜光。",
        };
        t.headline = format!("{sound}{}席前的铜线突然绷紧。天亮前可点回声灯，护下次夜袭。", t.name(victim));
        live.announce(&t.phase, &t.headline);
        self.next = Stage::Dawn;
        Ok(())
    }

    pub(super) fn dawn(&mut self, state: &mut EngineState, live: &mut Live<'_>) -> Result<(), String> {
        let plan = self.night.take().ok_or("缺少已封存的夜间决定")?;
        let t = &mut self.table;
        // 先完成同时行动。只有验音师会收到确定阵营，见证人只知道有没有听见走动。
        for i in t.living() {
            if self.minds[i].role == Role::Lamplighter {
                self.minds[i].last_ward = plan.ward;
                continue;
            }
            let Some(about) = plan.watch[i] else { continue };
            let finding = if self.minds[i].role == Role::Auditor {
                if self.minds[about].role == Role::Cutter { K::Dark } else { K::Clear }
            } else {
                let moving = about == plan.attacker
                    || (self.minds[about].role == Role::Lamplighter && plan.ward.is_some())
                    || (self.minds[about].role == Role::Auditor && plan.watch[about].is_some());
                if moving { K::Steps } else { K::Quiet }
            };
            self.minds[i].notes.push(Note { day: t.day, about, finding });
        }
        t.attacked.push(plan.victim);
        let name = t.name(plan.victim).to_owned();
        let outcome = if plan.ward == Some(plan.victim) {
            format!("一盏手提灯挡在铜线前。{name}的铃还响着。掌灯人守对了位置。")
        } else if use_device(state, live, "回声灯", "护下次夜袭", "熄灭") {
            format!("铜线已断，回声灯把最后一个音节送了回来。{name}获救，灯芯燃尽。")
        } else {
            t.seats[plan.victim].alive = false;
            format!("{name}张了张嘴，没能说出一个字。这一席失声，身份封存。")
        };
        t.caption("天明", outcome, live);
        if self.check_result(state, live) { return Ok(()) }
        let t = &mut self.table;
        t.traces.push(Trace { day: t.day, seat: plan.trace, authentic: None });
        let clue = format!("唱针上压着{}的铃纹。真蜡和拓印都能留下这道痕。今天若复投仍平，从{}席起顺时针裁决。",
            t.name(plan.trace), t.name(t.dial));
        live.announce("蜡印", &clue);
        t.headline.push_str(&clue);
        if t.seats.len() == 7 && t.day == 1 {
            // 七席更早触及人数相等。空椅给出一条可交叉核验的真情报，排序不标记凶手。
            let mut others: Vec<_> = t.living()
                .filter(|&i| i != plan.attacker && i != plan.victim).collect();
            others.sort_by_key(|&i| draw(state.seed, t.day, "echo", i));
            others.truncate(2);
            others.push(plan.attacker);
            others.sort_unstable();
            let names = others.iter().map(|&i| t.name(i)).collect::<Vec<_>>().join("、");
            t.resonance = others;
            let echo = format!("第八把空椅下有一枚副筒，敲击声只来自三席。昨夜动剪的人就在{names}之中。");
            live.announce("空椅回声", &echo);
            t.headline.push_str(&echo);
        }
        self.verify(state, live);
        self.next = Stage::Statements;
        Ok(())
    }

    /// 未找到可核验的材料时保留原声针。每次只查一份尚未确证的材料，优先最近的。
    pub(super) fn verify(&mut self, state: &mut EngineState, live: &mut Live<'_>) {
        let t = &mut self.table;
        let result = match state.fact_value(ROOM, "原声针").and_then(Value::as_str) {
            Some("复核蜡印") => {
                let Some(k) = t.traces.iter().rposition(|x| x.authentic.is_none()
                    && t.seats[x.seat].alive && t.established(x.seat).is_none()) else { return };
                let x = &t.traces[k];
                let ok = self.minds[x.seat].role == Role::Cutter;
                let result = if ok {
                    format!("第{}夜，{}的铃纹直压入蜡。是真迹，这一席动过剪刀。", x.day, t.name(x.seat))
                } else {
                    format!("第{}夜，{}的铃纹左右相反。有人用拓片栽赃，这一席是清白的。", x.day, t.name(x.seat))
                };
                t.traces[k].authentic = Some(ok);
                use_device(state, live, "原声针", "复核蜡印", "收起");
                result
            }
            Some("复核验词") => {
                let Some(k) = t.claims.iter().rposition(|c| c.kind.scan() && c.verified.is_none()
                    && t.seats[c.about].alive && t.established(c.about).is_none()) else { return };
                let c = t.claims[k];
                let dark = self.minds[c.about].role == Role::Cutter;
                let ok = dark == (c.kind == K::Dark);
                t.claims[k].verified = Some(ok);
                use_device(state, live, "原声针", "复核验词", "收起");
                format!("{}第{}日的验词{}。{}属于{}。这次只核对证词内容。", t.name(c.actor), c.day,
                    if ok { "与原声吻合" } else { "和原声相反" }, t.name(c.about),
                    if dark { "剪声方" } else { "守钟方" })
            }
            _ => return,
        };
        live.announce("原声针", &result);
        t.headline = format!("原声针复核。{result}");
    }
}
