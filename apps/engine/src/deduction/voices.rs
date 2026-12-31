//! 将各席已经选好的证词、质询对象和理由写成台词。这里没有秘密身份表或未揭晓的行动。

use super::{Claim, ClaimKind as K, Role, Seat, Table, Voice};

pub(super) const RESIDENTS: [(&str, Voice); 8] = [
    ("祝衡", Voice::Watchmaker), ("白绮", Voice::Singer), ("杜平", Voice::Purser),
    ("林墨", Voice::Photographer), ("秦穗", Voice::Nurse), ("鲁河", Voice::Ferryman),
    ("姚秋", Voice::Reporter), ("老卢", Voice::Porter),
];

pub(super) fn arrival(voice: Voice) -> &'static str {
    match voice {
        Voice::Broker => "先算一笔账。这卷录音要是没了，谁能获利？",
        Voice::Brawler => "门我看过了，撬不开。把票箱推过来。",
        Voice::Mediator => "我们把每个人说的话记下来。明早少了一位，也有人替他作证。",
        Voice::Watchmaker => "我是修钟的。钟里多了一根连着剪刀的线，装得很新。",
        Voice::Singer => "我在那条船上唱过歌。那晚是我替小水手写的求救词。",
        Voice::Purser => "我是船上的账房。救生艇十六只，出港的时候一只不少。",
        Voice::Photographer => "我带了底片。雾太浓，只照到有人把空艇往回吊。",
        Voice::Nurse => "我在码头救了十三个人。他们醒来都问过同一个孩子。",
        Voice::Ferryman => "我撑小船过去的。有人吹哨叫我别靠近。谁吹的，我想听听。",
        Voice::Reporter => "报社把我的稿子压了三年。这回我想把说话的人也写进去。",
        Voice::Porter => "公馆的门归我管。今晚多送来两把钥匙，钥匙上全是蜡。",
    }
}

fn doubt(t: &Table, i: Seat, x: Seat, voice: Voice) -> String {
    let name = t.name(x);
    if t.established(x) == Some(true) {
        return format!("证据已经对上了，我投{name}。别让第二个人趁乱混过去。");
    }
    if let Some(p) = t.polls.iter().rev().find(|p| p.votes[x]
        .is_some_and(|v| t.seats[v].shown.is_some_and(|r| r != Role::Cutter))) {
        return format!("{name}第{}日投过{}。后来拆开信封，那里头可没有剪刀。", p.day, t.name(p.votes[x].unwrap()));
    }
    if t.polls.iter().any(|p| !p.runoff && p.votes[x] == Some(i)) {
        return format!("{name}，你在票上写过我的名字。我还等着你拿出依据。");
    }
    if t.claims.iter().any(|c| c.day == t.day && c.actor == x && c.about == i && c.kind.against()) {
        return format!("{name}，你刚才点了我的名。拿出能复核的东西，我们当面对一遍。");
    }
    if t.traces.last().is_some_and(|tr| tr.seat == x && tr.authentic.is_none()) {
        if t.day == 1 && t.resonance.contains(&x) {
            return format!("副筒记下了{name}，蜡上也有同一个人的纹路。两桩事都得解释。");
        }
        return match voice {
            Voice::Watchmaker | Voice::Photographer => format!("我得再看看{name}那道印，压痕到底是正的还是反的？"),
            Voice::Brawler | Voice::Ferryman => format!("蜡上有{name}的铃纹。先查这一席。"),
            Voice::Broker | Voice::Purser => format!("我把{name}记在第一行。那道蜡印还欠一个解释。"),
            Voice::Singer | Voice::Reporter => format!("我想请{name}把铜铃放到桌上，跟蜡印对一下。"),
            _ => format!("先别急着署名，我要听{name}把铃纹的事说清楚。"),
        };
    }
    if t.day == 1 && t.resonance.contains(&x) {
        return match voice {
            Voice::Brawler | Voice::Ferryman => format!("三选一，我指{name}。请把铃交出来验验。"),
            Voice::Purser | Voice::Broker => format!("副筒划了三席。我算下来，{name}的嫌疑最大。"),
            Voice::Singer | Voice::Mediator | Voice::Nurse =>
                format!("我反复听了那三声。{name}，我们能先听听你的解释吗？"),
            _ => format!("空椅下的副筒一共收了三个人的声音。我先问{name}。"),
        };
    }
    match voice {
        Voice::Broker => format!("如果只能复听一句，我选{name}的口供。"),
        Voice::Brawler => format!("我盯{name}。换票我会明说。"),
        Voice::Mediator => format!("我们先听{name}讲完，我还没法替这一席担保。"),
        Voice::Watchmaker => format!("钟摆过了两次，我还在想{name}的时间能不能对上。"),
        Voice::Singer => format!("我不太信{name}，等会儿请这一席再讲一遍。"),
        Voice::Purser => format!("这笔账先挂在{name}名下。唱票前我还会核一次。"),
        Voice::Photographer => format!("我想看清{name}手上有没有蜡。现在我最疑心这一席。"),
        Voice::Nurse => format!("我坐得离门近。{name}，能把你听见的动静说细一点吗？"),
        Voice::Ferryman => format!("船靠哪边我就看哪边。眼下我先盯{name}。"),
        Voice::Reporter => format!("我在{name}旁边画了个问号。下一轮先问这一席。"),
        Voice::Porter => format!("钥匙一直在我身上，我想知道{name}有没有碰那根线。"),
    }
}

pub(super) fn testimony(t: &Table, c: Claim, voice: Voice) -> String {
    let name = t.name(c.about);
    let day = t.day;
    match c.kind {
        K::Dark | K::Clear => {
            let result = if c.kind == K::Dark { "剪声方" } else { "守钟方" };
            match voice {
                Voice::Brawler | Voice::Ferryman => format!("我认验音师。昨夜验{name}，{result}。"),
                Voice::Singer | Voice::Nurse | Voice::Mediator => format!("我拿到验音师的信封。第{day}夜，我听出来{name}属于{result}。"),
                _ => format!("请把我的验音证词写明。第{day}夜，{name}，{result}。准许用原声针复听。"),
            }
        }
        K::Steps => match voice {
            Voice::Photographer | Voice::Watchmaker => format!("铃响后，{name}那边先有椅脚声，再有脚步。谁走过，我没看清。"),
            Voice::Brawler | Voice::Purser => format!("{name}那边有人走动。掌灯的也要出门，先记下来。"),
            _ => format!("我听的是{name}那一席。鞋跟敲在地板上，隔了两下又响了一声。"),
        },
        K::Quiet => match voice {
            Voice::Singer | Voice::Reporter => format!("我一直听着{name}那边，直到天明也没有脚步声。"),
            _ => format!("{name}那边很静。我能作证的只有这一点。"),
        },
        K::Support if !t.resonance.is_empty() && !t.resonance.contains(&c.about)
            && t.traces.first().is_some_and(|x| x.seat == c.about) =>
            format!("首夜的副筒里没有{name}。这道蜡印和回声对不上，我不信那道印。"),
        K::Support => format!("我愿意替{name}担保。要是投错了，这句话我认。"),
        _ => doubt(t, c.actor, c.about, voice),
    }
}

/// 两位住客报告相同事实时，后说话的人明确附议，不能像两次播放同一录音。
pub(super) fn agreement(t: &Table, c: Claim, first: &str) -> String {
    let about = t.name(c.about);
    let prior = t.claims.iter().rev().find(|a| a.day == t.day && a.about == c.about && a.kind == c.kind)
        .map(|a| t.name(a.actor)).unwrap_or(first);
    match c.kind {
        K::Dark | K::Clear => format!("我也认验音师。{prior}说的{about}，我验到的阵营也一样。"),
        K::Quiet => format!("我给{prior}补一句。{about}那边的确没听见动静。"),
        K::Steps => format!("{prior}听见的脚步，我也在{about}那边听见了。"),
        K::Support => format!("算我一份，我和{prior}一起替{about}担保。"),
        _ => format!("我同意{prior}的判断。请{about}先回答，别急着让下一席开口。"),
    }
}

/// 先选一条当庭说过的原话，再按同一件事组织质询和回答。两端都只读公开记录。
pub(super) struct Challenge {
    asker: Seat,
    respondent: Seat,
    topic: Topic,
}

enum Topic { Testimony(Claim), Wax, Ballot }

impl Challenge {
    pub(super) fn new(t: &Table, asker: Seat, respondent: Seat) -> Self {
        let statement = t.claims.iter().rev().copied().find(|c| c.day == t.day && c.actor == respondent
            && !matches!(c.kind,K::Question | K::Rebuttal));
        let disputed = t.claims.iter().rev().copied().find(|c| c.actor == respondent
            && c.kind.scan() && c.verified == Some(false));
        let topic = if let Some(c) = disputed.or_else(|| statement.filter(|c| c.kind.scan())) {
            Topic::Testimony(c)
        } else if t.traces.last().is_some_and(|x| x.seat == respondent && x.authentic.is_none()) {
            Topic::Wax
        } else {
            statement.map(Topic::Testimony).unwrap_or(Topic::Ballot)
        };
        Self { asker, respondent, topic }
    }

    pub(super) fn question(&self, t: &Table) -> String {
        let who = t.name(self.respondent);
        let question = match self.topic {
            Topic::Wax => "唱针上有你的铃纹，你愿意拿原声针验一遍吗？".into(),
            Topic::Ballot => "要是现在封票，你最怀疑谁？".into(),
            Topic::Testimony(c) => {
                let whom = if c.about == self.asker { "我" } else { t.name(c.about) };
                match c.kind {
                    K::Dark | K::Clear if c.verified == Some(false) =>
                        format!("你第{}日验{whom}那句话，和原声针的结果相反。你还坚持吗？",c.day),
                    K::Dark | K::Clear if c.verified == Some(true) =>
                        format!("原声针证实了你对{whom}的判断。凭这一句，能证明你是验音师吗？"),
                    K::Dark | K::Clear =>
                        format!("你说验出{whom}是{}。敢让原声针复听吗？",
                            if c.kind == K::Dark { "剪声方" } else { "守钟方" }),
                    K::Steps => format!("你听见{whom}那边有动静。光凭脚步，能认出谁动了剪刀吗？"),
                    K::Quiet => format!("你说{whom}那边很静。你敢保证{whom}一整夜都没离座吗？"),
                    K::Support => format!("你替{whom}担保。真到落笔时，你还会保{whom}吗？"),
                    _ => format!("你刚才点了{whom}的名。现在还觉得{whom}最可疑吗？"),
                }
            }
        };
        format!("{who}，{question}")
    }

    pub(super) fn answer(&self, t:&Table, against:Seat, voice:Voice) -> String {
        let person = t.name(self.asker);
        let whom = if against == self.asker { "你" } else { t.name(against) };
        let answer = match self.topic {
            Topic::Wax => "愿意。铃纹能拓，得看蜡上压的是正面还是反面。",
            Topic::Ballot => return format!("{person}，现在就写的话，我写{whom}。"),
            Topic::Testimony(c) => match c.kind {
                K::Dark | K::Clear if c.verified == Some(false) => "不坚持了。那句话我收回，别拿它定别人的罪。",
                K::Dark | K::Clear if c.verified == Some(true) => "不能。原声针只验了那句话，又没拆我的信封。",
                K::Dark | K::Clear => "敢。把我说的那句原样放一遍，大家一起听。",
                K::Steps => "认不出。灯也得有人提，我只听见鞋跟响。",
                K::Quiet => "我不敢保证。我只说没听见，没说那张椅子上一直有人。",
                K::Support if c.about == against => "不保了。我刚才把话说得太满，得改口。",
                K::Support => "我还保这一席。落笔时我会避开这个名字。",
                _ if c.about == against => "对。我还等着这一席把话说清楚。",
                _ => "我改主意了。刚才点过名，也得听别人说完。",
            },
        };
        let direction = match voice {
            Voice::Broker | Voice::Purser => format!("眼下这笔账，我先记在{whom}名下。"),
            Voice::Brawler | Voice::Ferryman => format!("我先盯{whom}。"),
            Voice::Mediator | Voice::Nurse => format!("我更想听{whom}再解释一遍。"),
            Voice::Photographer | Voice::Watchmaker => format!("我想再核对{whom}的证词。"),
            Voice::Singer | Voice::Reporter | Voice::Porter => format!("我最怀疑{whom}。"),
        };
        format!("{person}，{answer}{direction}")
    }
}

pub(super) fn runoff(t: &Table, speaker: Seat, against: Seat, voice: Voice) -> String {
    let name = t.name(against);
    if t.attacked.contains(&speaker) {
        return format!("夜里剪刀冲着我来，这件事全厅都看到了。请再核对{name}的说法。");
    }
    if let Some(claim) = t.claims.iter().rev().find(|c| c.actor == speaker && c.kind.scan()) {
        return format!("我为验过{}这句话负责。与我同票的人里，我最怀疑{name}。", t.name(claim.about));
    }
    match voice {
        Voice::Brawler | Voice::Ferryman => format!("我不求你们留情。把我和{name}的话摆在一起听。"),
        Voice::Photographer | Voice::Watchmaker | Voice::Broker =>
            format!("如果只能在同票席里挑，先把{name}的几份口供对一遍。"),
        _ => format!("再给我一晚作证的机会。请大家留心{name}这一席。"),
    }
}
