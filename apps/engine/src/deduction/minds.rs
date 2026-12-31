//! 单席决策只接收公开桌面和本人的手记。白天不可查看别人查了谁、守了谁或准备投谁。
//! 这里的返回值都是意图，夜间行动及同票裁决由各自的主持流程统一执行。

use super::{draw, CharacterCard, Claim, ClaimKind as K, Role, Seat, Table};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) enum Voice {
    Broker, Brawler, Mediator, Watchmaker, Singer, Purser, Photographer, Nurse, Ferryman, Reporter, Porter,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Profile {
    pub(super) voice: Voice,
    // 信任高的人给证词更大权重。胆量影响跳身份和反驳，观察影响辨别脚步和追认票型。
    trust: i32,
    nerve: i32,
    eye: i32,
}

impl Voice {
    pub(super) fn profile(self) -> Profile {
        use Voice::*;
        let (trust, nerve, eye) = match self {
            Broker => (2, 1, 5), Brawler => (1, 5, 2), Mediator => (5, 2, 3),
            Watchmaker => (1, 2, 5), Singer => (4, 4, 3), Purser => (2, 4, 4),
            Photographer => (2, 1, 5), Nurse => (5, 2, 4), Ferryman => (3, 5, 2),
            Reporter => (2, 5, 4), Porter => (4, 3, 3),
        };
        Profile { voice: self, trust, nerve, eye }
    }

    pub(super) fn from_card(c: &CharacterCard) -> Profile {
        let trust = if c.trust_tendency.starts_with('高') { 5 }
            else if c.trust_tendency.starts_with('低') { 1 } else { 3 };
        let nerve = match c.risk_preference.as_str() { "高" => 5, "低" => 1, _ => 3 };
        let voice = if nerve == 5 { Self::Brawler }
            else if trust >= 4 || c.attributes.social > c.attributes.observation { Self::Mediator }
            else { Self::Broker };
        Profile { voice, trust, nerve, eye: c.attributes.observation.clamp(1, 5) }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Note {
    pub(super) day: u32,
    pub(super) about: Seat,
    pub(super) finding: K,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Mind {
    pub(super) role: Role,
    pub(super) partner: Option<Seat>,
    pub(super) profile: Profile,
    salt: u64,
    pub(super) notes: Vec<Note>,
    pub(super) last_ward: Option<Seat>,
}

impl Table {
    /// 只从已公证的记录推断阵营。夜袭只会指向守钟方，挡下夜袭的对象也因此洗清。
    pub(super) fn established(&self, i: Seat) -> Option<bool> {
        if let Some(r) = self.seats[i].shown { return Some(r == Role::Cutter) }
        if self.attacked.contains(&i) { return Some(false) }
        if let Some(ok) = self.traces.iter().filter(|x| x.seat == i).find_map(|x| x.authentic) {
            return Some(ok);
        }
        self.claims.iter().filter(|c| c.about == i && c.kind.scan())
            .find_map(|c| c.verified.map(|ok| (c.kind == K::Dark) == ok))
    }

    fn claimed_check(&self, i: Seat) -> bool {
        self.claims.iter().any(|c| c.actor == i && c.kind.scan())
    }

    pub(super) fn pressure(&self, i: Seat) -> i32 {
        self.claims.iter().filter(|c| c.day + 1 >= self.day && c.about == i)
            .map(|c| if c.kind.against() { 1 } else { -1 }).sum()
    }

    /// 已亮牌的投票结果和公证过的证词会反向影响发言人的公信力。
    fn credibility(&self, i: Seat) -> i32 {
        let mut score = 0;
        for c in self.claims.iter().filter(|c| c.actor == i && c.kind.scan()) {
            if let Some(dark) = self.established(c.about) {
                score += if (c.kind == K::Dark) == dark { 2 } else { -6 };
            }
        }
        for poll in self.polls.iter().filter(|p| !p.runoff) {
            if let Some(v) = poll.votes[i].and_then(|v| self.seats[v].shown) {
                score += if v == Role::Cutter { 2 } else { -1 };
            }
            if let Some(promised) = self.claims.iter().find(|c| c.day == poll.day
                && c.actor == i && c.kind == K::Rebuttal) {
                if poll.votes[i].is_some_and(|v| v != promised.about) { score -= 1 }
            }
        }
        score.clamp(-6, 5)
    }
}

impl Mind {
    pub(super) fn new(role: Role, partner: Option<Seat>, profile: Profile, salt: u64) -> Self {
        Self { role, partner, profile, salt, notes: vec![], last_ward: None }
    }

    pub(super) fn valid(&self, me: Seat, minds: &[Mind]) -> bool {
        let pair = match self.partner {
            Some(other) => self.role == Role::Cutter && me != other && minds.get(other)
                .is_some_and(|m| m.role == Role::Cutter && m.partner == Some(me)),
            None => self.role != Role::Cutter,
        };
        pair && self.last_ward.is_none_or(|i| self.role == Role::Lamplighter && i < minds.len())
            && self.notes.iter().all(|n| n.about < minds.len() && n.about != me
                && matches!((self.role,n.finding),
                    (Role::Auditor,K::Dark | K::Clear) | (Role::Witness,K::Steps | K::Quiet)))
            && self.notes.windows(2).all(|w| w[0].day < w[1].day)
            && [self.profile.trust, self.profile.eye, self.profile.nerve].iter().all(|x| (1..=5).contains(x))
    }

    fn roll(&self, t: &Table, purpose: &str, target: Seat, span: u64) -> i32 {
        (draw(self.salt, t.day, purpose, target) % span) as i32
    }

    /// 同一段证词在不同人的眼中分量不同。确证优先于猜测，旧账按亮牌结果重新计分。
    fn suspicion(&self, t: &Table, me: Seat) -> Vec<i32> {
        let p = self.profile;
        let mut score: Vec<_> = (0..t.seats.len()).map(|i| {
            self.roll(t, "prior", i, 13) - 6 - (1 + p.eye / 2) * t.credibility(i)
        }).collect();
        if !t.resonance.is_empty() && !t.resonance.iter().any(|&i| t.established(i) == Some(true)) {
            // 自己和查明清白的人可以从首夜范围中排除。另一名剪声人仍可能在范围外。
            let possible: Vec<_> = t.resonance.iter().copied().filter(|&i| {
                i != me && t.established(i).is_none()
                    && !self.notes.iter().any(|n| n.about == i && n.finding == K::Clear)
            }).collect();
            for &i in &possible {
                score[i] += match possible.len() { 1 => 80, 2 => p.eye + 4, _ => p.eye + 1 };
            }
        }
        for x in &t.traces {
            if x.authentic.is_some() { continue }
            // 首夜真蜡只能来自副筒听见的三席之一。印在范围外，观察力强的人更愿意替被栽赃者翻案。
            if x.day == 1 && !t.resonance.is_empty() && !t.resonance.contains(&x.seat) {
                score[x.seat] -= 2 * p.eye;
            } else {
                score[x.seat] += if x.day == t.day { 5 + p.trust } else { 2 };
            }
        }
        for c in t.claims.iter().filter(|c| c.actor != me && c.day + 1 >= t.day) {
            let credibility = t.credibility(c.actor);
            let weight = (p.trust + credibility + 1).clamp(-2, 8);
            let impact = match c.kind {
                K::Dark => weight * 2 + 4, K::Clear => -weight - 3,
                K::Steps => weight, K::Quiet => -weight / 2,
                K::Doubt | K::Question => weight / 2, K::Support => -weight / 2,
                K::Rebuttal => weight / 3,
            };
            score[c.about] += if c.day == t.day { impact } else { impact / 2 };
            if c.about == me && c.kind.against() {
                score[c.actor] += if c.kind == K::Dark && self.role != Role::Cutter { 55 } else { p.nerve };
            }
            // 只有本人持有验音师的信封，才能断定另一个验音师在冒认。
            if self.role == Role::Auditor && c.kind.scan() {
                score[c.actor] += 35;
            }
        }
        // 不同住客有不同的个人取舍。只有确实发生过的投票与担保才构成人情或旧怨。
        let previous = t.polls.iter().rev().find(|p| p.day < t.day && !p.runoff);
        for i in t.living().filter(|&i| i != me) {
            let defended_me = t.claims.iter().any(|c| c.actor == i && c.about == me
                && matches!(c.kind, K::Support | K::Clear));
            if defended_me { score[i] -= p.trust - 1 }
            match p.voice {
                Voice::Brawler | Voice::Ferryman | Voice::Porter => {
                    if previous.is_some_and(|p| p.votes[i] == Some(me)) { score[i] += 5 }
                }
                Voice::Broker | Voice::Purser | Voice::Reporter => {
                    if t.credibility(i) < 0 { score[i] += 4 }
                }
                Voice::Mediator | Voice::Nurse | Voice::Singer => {
                    if t.claims.iter().any(|c| c.actor == i && c.kind == K::Support
                        && t.established(c.about) == Some(false)) { score[i] -= 3 }
                }
                Voice::Photographer | Voice::Watchmaker => {
                    if t.traces.iter().any(|x| x.seat == i && x.authentic.is_none()
                        && x.day == 1 && t.resonance.contains(&i)) { score[i] += 4 }
                }
            }
        }
        for note in &self.notes {
            match note.finding {
                K::Dark => score[note.about] = 300,
                K::Clear => score[note.about] = -300,
                K::Steps if note.day == t.day => score[note.about] += p.eye + 4,
                K::Quiet if note.day == t.day => score[note.about] -= 3,
                _ => {}
            }
        }
        for i in t.living() {
            if let Some(dark) = t.established(i) {
                score[i] = if dark { 400 } else { -400 };
            }
        }
        score
    }

    /// 选票不依赖提交次序。剪声人保护同伙，确证或众矢之的时可能弃保。
    pub(super) fn vote(&self, t: &Table, me: Seat, candidates: &[Seat], runoff: bool) -> Option<Seat> {
        let mut score = self.suspicion(t, me);
        if let Some(ally) = self.partner {
            for i in t.living() {
                if t.established(i).is_some() { continue }
                if i == ally {
                    score[i] = if t.pressure(i) >= 4 && self.profile.nerve <= 3 { 25 } else { -200 };
                } else {
                    score[i] += t.pressure(i) * 3 + if t.claimed_check(i) { 7 } else { 0 };
                }
            }
        }
        candidates.iter().copied().filter(|&i| i != me && t.seats[i].alive)
            .max_by_key(|&i| {
                let reconsider = if runoff { self.roll(t, "second", i, 6) } else { 0 };
                (score[i] + reconsider, self.roll(t, "ballot", i, 997))
            })
    }

    pub(super) fn suspect(&self, t: &Table, me: Seat) -> Seat {
        self.vote(t, me, &t.living().collect::<Vec<_>>(), false)
            .expect("未终局时场内还有其他席位")
    }

    /// 剪声人只认识彼此。根据公开跳职、质询和往日票型选择威胁最大的人。
    pub(super) fn strike(&self, t: &Table, me: Seat, choice:Option<Seat>) -> Option<(Seat, i32)> {
        let ally = self.partner?;
        t.living().filter(|&i| i != me && i != ally && choice.is_none_or(|x|x==i)).map(|i| {
            let danger = t.claims.iter().filter(|c| c.actor == i && c.kind.against()
                && (c.about == me || c.about == ally)).count() as i32;
            let value = self.roll(t, "strike", i, 14) + danger * 5 + t.credibility(i) * 2
                + if t.claimed_check(i) { 19 } else { 0 }
                + if t.established(i) == Some(false) { 6 } else { 0 }
                - t.pressure(i).max(0) * 2;
            (i, value)
        }).max_by_key(|&(_, v)| v)
    }

    pub(super) fn trace(&self, t: &Table, me: Seat, victim: Seat) -> Seat {
        // 刻印需要时间，性急的剪声人更易在现场留下真迹。
        let cover = if t.seats.len() == 8 { 10 } else { 0 };
        if self.roll(t, "forge", me, 100) >= 68 + cover - self.profile.nerve * 6 { return me }
        t.living().filter(|&i| i != me && i != victim && Some(i) != self.partner && t.established(i).is_none())
            .max_by_key(|&i| self.roll(t, "plant", i, 9) + t.pressure(i) * 2).unwrap_or(me)
    }

    pub(super) fn watch(&self, t: &Table, me: Seat) -> Option<Seat> {
        let scores = self.suspicion(t, me);
        t.living().filter(|&i| i != me && t.established(i).is_none())
            .filter(|&i| self.role != Role::Auditor || !self.notes.iter().any(|n| n.about == i))
            .max_by_key(|&i| (scores[i], self.roll(t, "listen", i, 997)))
    }

    pub(super) fn ward(&self, t: &Table, me: Seat) -> Option<Seat> {
        let scores = self.suspicion(t, me);
        t.living().filter(|&i| self.last_ward != Some(i) && t.established(i) != Some(true))
            .max_by_key(|&i| {
                let self_preservation = if i == me { 6 - self.profile.nerve } else { 0 };
                let witness = if t.claimed_check(i) && t.credibility(i) >= 0 { 15 } else { 0 };
                self.roll(t, "light", i, 10) + witness + self_preservation - scores[i].clamp(-7, 10)
            })
    }

    pub(super) fn testimony(&self, t: &Table, me: Seat) -> Claim {
        let claim = |about, kind| Claim { day: t.day, actor: me, about, kind, verified: None };
        let suspect = self.suspect(t, me);
        if let Some(ally) = self.partner {
            let fake = me < ally || !t.seats[ally].alive || t.pressure(me) >= 2;
            if fake && (t.claimed_check(me) || self.roll(t, "bluff", me, 10) < 4 + self.profile.nerve) {
                let fresh = |i| !t.claims.iter().any(|c| c.actor == me && c.about == i && c.kind.scan());
                if t.seats[ally].alive && t.pressure(ally) > 0 && fresh(ally) && t.established(ally).is_none() {
                    return claim(ally, K::Clear);
                }
                if suspect != ally && fresh(suspect) && t.established(suspect).is_none() {
                    return claim(suspect, K::Dark);
                }
            }
            if suspect != ally && t.pressure(ally) >= 2 && t.seats[ally].alive && t.established(ally).is_none() {
                return claim(ally, K::Support);
            }
            return claim(suspect, K::Doubt);
        }
        if let Some(note) = self.notes.iter().rev().find(|n| n.day == t.day && t.seats[n.about].alive) {
            let disclose = match note.finding {
                K::Dark => true,
                K::Clear => t.day > 1 || t.pressure(note.about) > 0 || self.profile.nerve >= 3
                    || t.living().any(|s| s != me && t.claimed_check(s)),
                K::Steps => true,
                K::Quiet => self.profile.trust >= 3 || t.pressure(note.about) >= 1,
                _ => false,
            };
            if disclose { return claim(note.about, note.finding) }
        }
        if t.day == 1 && !t.resonance.is_empty() && self.profile.eye >= 4 {
            if let Some(x) = t.traces.first().filter(|x| x.seat != me && !t.resonance.contains(&x.seat)
                && t.pressure(x.seat) >= 0 && !t.claims.iter().any(|c| c.about == x.seat && c.kind == K::Support))
            {
                return claim(x.seat, K::Support);
            }
        }
        if self.profile.trust >= 4 {
            if let Some(i) = t.living().find(|&i| i != me && t.established(i) == Some(false) && t.pressure(i) > 0) {
                return claim(i, K::Support);
            }
        }
        claim(suspect, K::Doubt)
    }
}
