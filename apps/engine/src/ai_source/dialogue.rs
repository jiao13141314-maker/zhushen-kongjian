//! 每个人只拿到自己亲耳听见、已经公开的发言，私聊只在当事人之间投递。
use maingodspace_ai::{CommunicationOutput, PrivateMessage, PublicMessage};
use super::{tactics, CallType, EngineState, RoleContext};
use crate::command::{ReplyIntent, ScriptPayload};

pub(super) fn name<'a>(state: &'a EngineState, id: &'a str) -> &'a str {
    state.character(id).map_or(id, |c| c.name.as_str())
}

pub(super) fn introduction(ctx:&RoleContext<'_>) -> Option<String> {
    let s=ctx.state;
    if ctx.call_type!=CallType::Communication || s.round!=1 || s.world.world_id!="零点退房"
        || s.world.world_data_version.starts_with("2.")
        || s.scene(ctx.character_id).scene_id!=s.world.starting_scene_id { return None }
    let people=s.active_characters().filter(|c|crate::party::available(c)
        && s.scene_by_character.get(&c.id)==s.scene_by_character.get(ctx.character_id))
        .map(|c|c.id.as_str()).collect::<Vec<_>>();
    let focus=match people.iter().position(|&id|id==ctx.character_id)? {
        0 if people.len()==1 => "先认清柜台前的人，挑一件你正看见的怪事说出来。",
        0 => "留心窗外和大堂钟。两处看起来像同一个时候吗？",
        1 => "留心柜台那人的胸牌和没签的纸联。叫出他的名字，回应他刚才的话。",
        _ => "看一眼手边的东西，和你在镜面里看见的一样吗？",
    };
    Some(format!("你是到前台办退房的住客。开场先说清眼前一处异样，再提自己的打算。{focus}只说当下看见的，没量过的时间不要报数，猜测要说成猜测。"))
}

const REQUESTS: &[&str] = &["能否", "麻烦", "请你", "帮我", "你去", "告诉我", "要不要", "能不能",
    "你看看", "你帮", "你盯", "你查", "你来", "你负责", "你先", "你留意"];

pub(super) fn asks(text: &str) -> bool {
    text.contains(['?', '？']) || REQUESTS.iter().any(|part| text.contains(part))
}

// 转述里的称呼和问号不改变听众。保持字节位置，只从原文截取最终交给角色的那段话。
fn outside_quotes(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(['“', '‘', '「', '『', '"']) { return text.into() }
    let mut result = String::with_capacity(text.len());
    let mut close = None;
    for ch in text.chars() {
        let quoted = close.is_some();
        if !quoted {
            close = match ch {
                '“' => Some('”'), '‘' => Some('’'), '「' => Some('」'), '『' => Some('』'),
                '"' => Some('"'), _ => None,
            };
        } else if close == Some(ch) {
            close = None;
        }
        if quoted || close.is_some() { result.extend(std::iter::repeat_n('_', ch.len_utf8())); }
        else { result.push(ch); }
    }
    result.into()
}

// 只核对同室的人和亲耳听到的称呼。不能去剧本的证人名册里找还没出现的人。
fn changed_listener(ctx: &RoleContext<'_>, sentence: &str) -> bool {
    let s = ctx.state;
    let room = s.scene(ctx.character_id);
    let here = &room.scene_id;
    let mut parts = sentence.split(['，', ',', '：', ':', '！', '!', '、']).peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_none() { break }
        let word = part.trim();
        if word.is_empty() || word.chars().count() > 12 { continue }
        if matches!(word, "大家" | "各位" | "你们" | "伙计们")
            || s.active_characters().any(|c| s.scene_by_character.get(&c.id) == Some(here)
                && crate::party::available(c) && (word == c.name || word == c.id))
            || (word.chars().count() >= 2 && (room.description.contains(word)
                || room.visible_information.iter().any(|v| v.contains(word))))
            || ctx.public_events.iter().rev().any(|e| e.payload["scene_id"] == *here
                && super::speaking::addressable(e).is_some_and(|(speaker, _)| speaker == word))
        { return true }
    }
    false
}

fn request_clause(clause: &str) -> bool {
    let clause = clause.trim_start();
    // “你去了”“你来过”在讲过去的事，“你去开门”才是在请求对方行动。
    REQUESTS.iter().any(|&prefix| clause.strip_prefix(prefix).is_some_and(|rest|
        !rest.starts_with(['过', '了']) && !(prefix == "你先" && rest.starts_with('前'))))
}

/// 允许先说来由再发问。越过一整句解释后，只把明确朝向听众的问句接回原称呼。
pub(super) fn directed<'a>(ctx: &RoleContext<'_>, original: &'a str, name: &str, id: &str) -> Option<(&'a str, bool)> {
    let text = outside_quotes(original);
    for (offset, _) in text.char_indices().filter(|(i, _)| {
        *i == 0 || text[..*i].ends_with(['。','，',',','？','?','！','!','；',';',' ', '、','\n'])
    }) {
        let line = text[offset..].trim_start();
        let Some(tail) = [name, id].into_iter().filter(|s| !s.is_empty())
            .find_map(|s| line.strip_prefix(s)) else { continue };
        if !tail.starts_with(['，',',','：',':','！','!','、',' ','你']) { continue }
        let spoken = tail.trim_start_matches(['，',',','：',':','！','!','、',' ']);
        let start = text.len() - line.len();
        let mut end = text.len() - spoken.len();
        for (index, chunk) in spoken.split_inclusive(['。','？','?','！','!','；',';','\n']).enumerate() {
            end += chunk.len();
            let sentence = chunk.trim();
            if changed_listener(ctx, sentence) { break }
            let question = sentence.ends_with(['？','?']);
            let begins = |starts: &[&str]| starts.iter().any(|v| sentence.starts_with(v));
            // “我看见你去了楼上”只是叙述，不能因为里面有“你去”就替人派活。
            if !question && !sentence.split(['，', ',']).any(request_clause) { continue }
            if question && (sentence.contains("难道") ||
                begins(&["我哪知道", "我怎么知道", "这还用问", "这不是明摆着", "你还用问"])) { break }
            let direct = begins(&["你", "您", "那你", "那您", "所以你", "所以您", "请你", "请您"])
                && !begins(&["你们", "那你们", "所以你们"]);
            let follows = index == 1 && begins(&["刚才", "能不能", "方便", "听见",
                "看见", "记得", "有没有", "能帮", "麻烦"]);
            if index == 0 || follows || (direct && (question || index == 1)) {
                return Some((&original[start..end], question));
            }
            if question { break }
        }
    }
    None
}

fn recipient<'a>(ctx: &RoleContext<'_>, incoming: &'a [PrivateMessage], contacts: &[String])
    -> Option<&'a PrivateMessage>
{
    // 仅一轮回复。优先直接请求，多个请求按投递顺序，不能拿另一人的私信组织这次回答。
    incoming.iter().filter(|m| m.to == ctx.character_id && contacts.contains(&m.from))
        .min_by_key(|m| !asks(&m.body))
}

pub(super) fn threads(ctx: &RoleContext<'_>, contacts: &mut Vec<String>) -> Vec<PrivateMessage> {
    let (mut incoming, mut replies) = tactics::private_parts(ctx);
    let me = ctx.character_id;
    let line = |mut m: PrivateMessage, reply: bool| {
        let outgoing = m.from == me;
        let peer = name(ctx.state, if outgoing { &m.to } else { &m.from });
        let label = match (outgoing, reply) {
            (true, false) => format!("你私下对{peer}说"),
            (true, true) => format!("你已答复{peer}"),
            (false, true) => format!("{peer}回复了你"),
            (false, false) if ctx.call_type == CallType::PrivateReply && asks(&m.body) =>
                format!("待你回答·{peer}问你"),
            (false, false) if ctx.call_type == CallType::PrivateReply =>
                format!("待你回答·{peer}私下对你说"),
            (false, false) => format!("{peer}私下对你说"),
        };
        m.from = format!("【{label}】{}", m.from);
        m
    };
    if ctx.call_type == CallType::PrivateReply {
        let chosen = recipient(ctx, &incoming, contacts).cloned();
        contacts.clear();
        if let Some(m) = chosen {
            contacts.push(m.from.clone());
            return vec![line(m, false)];
        }
        return vec![];
    }
    // 两人互发私信时，来信与回复的方向相反。不要把两次主动发言错当成一问一答。
    let mut result = Vec::new();
    for m in incoming.drain(..) {
        let reply = replies.iter().position(|r| m.from == r.to && m.to == r.from);
        result.push(line(m, false));
        if let Some(i) = reply { result.push(line(replies.remove(i), true)) }
    }
    result.extend(replies.into_iter().map(|m| line(m, true)));
    result
}

pub(super) fn open_request<'a>(ctx: &'a RoleContext<'_>) -> Option<(&'a super::EventEntry, &'a str, bool)> {
    let me = ctx.character_id;
    let current = ctx.state.round;
    let my_name = name(ctx.state, me);
    let words = ctx.public_events.iter().rev().copied().take_while(|e| e.round_id.saturating_add(1) >= current)
        .filter(|e| e.event_type == "CommunicationSent" && e.visibility == "public"
            && e.payload["kind"] == "public");
    words.clone().filter_map(|e| {
        let speaker = e.actor_id.as_deref()?;
        if speaker == me || (e.round_id != current && ctx.call_type != CallType::Communication)
            || !crate::command::can_whisper(ctx.state, speaker, me)
            || !ctx.state.character(speaker).is_some_and(crate::party::available) { return None }
        // addressed_to 只记录开头的称呼。第二句可能改问另一人，按每句话实际喊的名字判断。
        let (line, question) = directed(ctx, e.payload["body"].as_str()?, my_name, me)?;
        let answered = words.clone().take_while(|later| later.event_id != e.event_id)
            .any(|later| later.actor_id.as_deref() == Some(me)
                && (later.parent_event_id.as_ref() == Some(&e.event_id)
                    || later.payload["body"].as_str().is_some_and(|body| body.trim_start()
                        .strip_prefix(name(ctx.state, speaker))
                        .is_some_and(|s| s.starts_with(['，',',','！','!',' '])))));
        (!answered).then_some((e, line, question))
    }).min_by_key(|(e,_,_)| if crate::drama::case_play(ctx.state) {
        e.round_id != current
    } else { e.round_id == current })
}

/// 保留本人原话在问答中的先后顺序。不从否定句、假设或别人的话推断承诺，
/// 也不把「等」解释成整轮所有事情都不能做。
pub(super) fn follow_through(ctx: &RoleContext<'_>, public: &[PublicMessage], resources: &mut String) {
    if ctx.call_type != CallType::Action || !crate::drama::case_play(ctx.state) { return }
    let me = ctx.character_id;
    let spoke = public.iter().any(|m| m.round == ctx.state.round && m.speaker == me);
    let (mail, replies) = tactics::private_parts(ctx);
    if !spoke && !mail.iter().chain(&replies).any(|m| m.from == me) { return }
    resources.push_str("\n核对你本轮的原话。");
    if tactics::shared_choice(ctx) {
        resources.push_str("两人抢着做同一件事，没谈妥换手就让先接的人来。");
    }
    resources.push_str("叫人暂缓时，自己也别马上做那件事。答应另做的事仍可做。\
        对方说不清不算证实，缺证据就继续核实、观察或等待。确有新证据可以改主意。");
}

pub(super) fn own_label(ctx: &RoleContext<'_>) -> String {
    format!("你本轮的原话（{}）", name(ctx.state, ctx.character_id))
}

pub(super) fn orient(ctx: &RoleContext<'_>, public: &mut Vec<PublicMessage>, visible: &mut Vec<String>) {
    let me = ctx.character_id;
    let my_name = name(ctx.state, me);
    let current = ctx.state.round;
    if ctx.call_type != CallType::PrivateReply {
        // 点名的问题和说话缘由一同置顶，不让旁白把问题挤掉，也不重复原文。
        let focus = open_request(ctx).and_then(|(event,line,question)| {
            let i = public.iter().rposition(|m| m.round == event.round_id
                && event.actor_id.as_ref() == Some(&m.speaker) && event.payload["body"] == m.body)?;
            Some((i,line.to_owned(),question))
        });
        super::speaking::cue(ctx, focus.is_some(), visible);
        if let Some((i, line, question)) = focus {
            let m = public.remove(i);
            let max = ctx.state.constants.context.public_message_max_chars as usize;
            let quote = if line.chars().count() <= max {
                line.clone()
            } else {
                // 名字由上方提示给出。句子过长时保住最后真正要问的内容。
                let skip = line.chars().count().saturating_sub(max.saturating_sub(1));
                format!("…{}",line.chars().skip(skip).collect::<String>())
            };
            let who = name(ctx.state, &m.speaker);
            let timing = if m.round == current { "这轮" } else { "上轮" };
            let kind = if question { "问你" } else { "请你帮忙" };
            visible.push(format!("{timing}{who}公开点名{kind}「{quote}」"));
            let rest = m.body.replacen(&line, "", 1);
            let rest = rest.trim_matches(['，',',',' ', '、']);
            if !rest.is_empty() {
                public.insert(i, PublicMessage { body:rest.to_owned(), ..m });
            }
        }
    }
    if ctx.call_type == CallType::PrivateReply && crate::drama::case_play(ctx.state) {
        visible.push("若来信只是在提醒你，简短接住，补一条有用的不同意见或约定，不必把提醒再念回去。现场还没有的东西，别说你在检查。".into());
    }
    for m in public {
        let id = m.speaker.as_str();
        m.speaker = if id == "KP" {
            "现场旁白".into()
        } else if id == me && m.round == current && ctx.call_type == CallType::Action
            && crate::drama::case_play(ctx.state) {
            own_label(ctx)
        } else if id == me {
            format!("你自己（{my_name}）")
        } else {
            format!("{}（{id}）", name(ctx.state, id))
        };
    }
}

pub(super) fn plain(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric() || *c == '_').collect()
}

/// 只用于有本地证人的公开话语。按分句删去来历和任务，保留当面称呼及可以独立提出的问题。
/// 不尝试为说话人编造替代的动机。私聊和个人见闻不调用这个函数。
pub(crate) fn public_local_line(line: &str) -> String {
    let line = line.trim();
    if !local_secret(&plain(line)) { return line.to_owned() }

    // 同一句常把来源、期限、要办的事分开说。按完整语义识别后，再逐句去掉这些部分。
    // 单独的称呼先留着，下一句仍然可以问这个人。没有其余内容就连称呼一起丢掉。
    const CUT: &[char] = &['，', ',', '。', '.', '？', '?', '！', '!', '；', ';', '：', ':', '\n'];
    let mut out = String::new();
    let mut addressed = false;
    for part in line.split_inclusive(CUT) {
        let text = plain(part);
        if text.is_empty() || local_secret(&text) || task_fragment(&text, part.ends_with(['？','?'])) { continue }
        let kept = part.trim().trim_start_matches(['“','”','「','」','『','』','"']);
        addressed = out.is_empty() && kept.ends_with(['，',',','：',':','！','!','。']) &&
            (text.chars().count() <= 4 || ["那位","师傅","队长","老师","警官","先生","女士"]
                .iter().any(|end| text.ends_with(end)));
        out.push_str(kept);
    }
    // 删去片段以后再检查一次，避免拼接出的新句子仍是任务复述。
    if addressed || local_secret(&plain(&out)) { return String::new() }
    out.trim_end_matches(['，',',','：',':','；',';']).trim().to_owned()
}

fn local_secret(text: &str) -> bool {
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if has(&["主神","轮回者","轮回空间","系统任务","副本任务","通关条件","系统给我们",
        "系统要求","任务目标","任务要求","完成任务才能","我们的任务是","系统派我们"]) { return true }
    if has(&["用对讲机报","拿对讲机报","对着对讲机报","交班簿才会","登记才算数","名字才会写","名字不在这儿喊","名字先不喊"])
        || private_orders(text, false)
    { return true }
    let all = has(&["所有","全部","每个","每一","各人","任务","找齐","找全","认全"]);
    let deadline = has(&["天亮前","天亮以前","天亮之前","黎明前","日出前","破晓前","拂晓前","到天亮"]);
    (deadline || all) && (mentions_dead(text) || has(&["谁死了","死了谁","死的都有谁","死的都是谁"]))
        && (identifies(text) || has(&["报完","名字都","都得","一个不漏"]))
        || deadline && identifies(text) && has(&["每个人的身份","他们分别是谁","楼里谁死了"])
        || has(&["交班簿","对讲机"]) && has(&["报对","自动写","自己写","自动记","就会写","才会记"])
        || has(&["照片","值班证"]) && has(&["替我挡","挡一次","替本人挡","触犯禁忌"])
        || has(&["挪一次","搬一次"]) && mentions_dead(text) && has(&["没认","未辨认","不知身份"])
}

/// 任务保密针对交付条件。当地人本来就认识伤员、演员和渡口，可以照常求救、问路。
/// 只在整段已经命中时再查被停顿隔开的短句，例如“拆台前，……，散场时，……”。
fn private_orders(text: &str, fragment: bool) -> bool {
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    let order = has(&["让我们把","要我们把","交代了","任务","必须","要求我们","才算过关"]);
    let deadline = has(&["拆台前","拆台以前","拆台之前","散场前","散场时","散场后","散场以前","散场之前"]);
    let escort = has(&["送到","送去","送往","送至","送陈松","护送","运到","抬到","带到","送他到"]);
    let leave = has(&["带出剧场","带离剧场","带出这个剧场","离开剧场","带唐梨出去","救出剧场"])
        || has(&["带出去","救出去","带出来","救出来"]) && has(&["唐梨","她"]);
    let empty = has(&["柜子里","柜里","柜内","柜子内","柜中"])
        && has(&["不许","不能","不得","不准","不留","不剩","别留","别剩","必须空","得空","一个人也"]);
    if has(&["老渡口"]) && escort && (order || has(&["陈松","伤员"]) || fragment)
        || leave && (order || (deadline || has(&["活着"])) && has(&["唐梨","她"]))
        || empty && (order || deadline || has(&["散场","拆台"]))
    {
        return true;
    }
    fragment && (empty || leave && has(&["唐梨","活着","她"])
        || ["把受伤的陈松","把陈松","把唐梨"].iter().any(|s| text.ends_with(s))
        || matches!(text, "拆台前"|"拆台之前"|"拆台以前"|"散场时"|"散场前"|"散场后"|"散场之前"|"散场以前")
        || has(&["两岸各有人声称见过他","弄清你们各自看见的事发生在什么时候"])
        || has(&["交代了","要我们把","让我们把"]) && has(&["陈松","唐梨","伤员"]))
}

fn mentions_dead(text: &str) -> bool {
    ["死者","死去的人","死掉的人","死了的人","死人","遇难者","遗体","尸体","死的是"]
        .iter().any(|w| text.contains(w))
}

fn identifies(text: &str) -> bool {
    ["查清","查明","弄清","搞清","确认","核实","核对","认出","认全","认清",
        "找到","找出","找齐","找全","报出","报对","登记","认出来","弄明白"]
        .iter().any(|w| text.contains(w))
}

// 只有整段已经命中保密信息才查省略了主语的分句。普通的报案、问死者姓名或问交班时间照常保留。
fn task_fragment(text: &str, question: bool) -> bool {
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    (!question && (private_orders(text, true)
        || has(&["天亮前","天亮以前","天亮之前","黎明前","日出前","破晓前","拂晓前"])))
        || has(&["任务","通关","本地人不知道","只有我们知道","你们不知道这件事","触犯禁忌",
            "无法救援","报对了","自动写","就会写","只能挪一次","只能搬一次","得留在能看见的地方"])
        || mentions_dead(text) && (identifies(text) || has(&["所有","每个","全部","没认","未辨认"]))
        || identifies(text) && has(&["各人","每个","他们","身份","名字","是谁","谁死","死了谁"])
        || ["否则","不然","我们必须","必须得","得把所有","我们接到","我们收到"]
            .iter().any(|start| text.starts_with(start))
}

fn repeats_impression(state: &EngineState, id: &str, text: &str) -> bool {
    let normalized = plain(text);
    crate::insight::heard(state, id).iter().any(|line| {
        // 只比对天赋词表的实际内容。姓名与回合号本身不属于片语。
        let words = line.rsplit_once('「').and_then(|(_, s)| s.strip_suffix('」')).unwrap_or(line);
        let key = plain(words);
        !key.is_empty() && normalized.contains(&key)
    })
}

fn quoted(text: &str, body: &str) -> bool {
    let secret = plain(body);
    if secret.is_empty() { return false }
    let line = plain(text);
    if line == secret { return true }
    if secret.chars().count() >= 4 && line.contains(&secret) { return true }
    // 长私信只引用其中一句也须拦住，不把单独一个称呼误判成转述。
    body.split(['。', '！', '？', '；', '，', ',', '!', '?'])
        .map(plain).any(|part| part.chars().count() >= 6 && line.contains(&part))
}

pub(super) fn echoes_private(ctx: &RoleContext<'_>, text: &str) -> bool {
    let (incoming, replies) = tactics::private_parts(ctx);
    repeats_impression(ctx.state, ctx.character_id, text)
        || incoming.iter().chain(&replies).any(|m| quoted(text, &m.body))
}

// “我找到钥匙了，是你掉的吗？”先给了亲历，再追问一句。只放行本人的
// 明确陈述，不把称呼、感叹、复问或假设当作答复。按原样保留通讯内容。
fn observed_then_asked(body: &str, partner: &str) -> bool {
    let body = body.trim_start_matches(partner).trim_start_matches(['，', ',', ' ', '、']);
    let Some((before, after)) = body.rsplit_once(['，', ',', '；', ';']) else { return false };
    let note = before.trim();
    if note.is_empty() || plain(after).is_empty() || note.contains(['?', '？', '“', '”', '"', '「', '」'])
        || ["如果", "要是", "要不", "怎么", "是否", "哪个", "哪儿", "哪里", "什么", "谁", "难道", "吗", "呢", "能不能", "有没有", "假如", "万一"]
            .iter().any(|word| note.contains(word))
    {
        return false;
    }
    let Some(mut report) = note.strip_prefix('我') else { return false };
    for when in ["刚才", "刚刚", "刚", "也", "只", "已经", "确实"] {
        if let Some(rest) = report.strip_prefix(when) {report=rest;break}
    }
    ["摸到", "听见", "看到", "看见", "捡到", "找到", "拿到", "听到", "发现", "试过", "看过",
     "没看清", "没听清", "没看到", "没看见", "没听见", "没找到", "不知道", "不清楚"]
        .iter().any(|start| report.starts_with(start))
}

pub(super) fn violation(ctx: &RoleContext<'_>, c: &CommunicationOutput) -> Option<&'static str> {
    let text = c.body.trim();
    let me = ctx.character_id;
    if repeats_impression(ctx.state, me, text) { return Some("private_echo") }
    for card in ctx.state.active_characters() {
        if let Some(tail) = text.strip_prefix(&card.name) {
            if tail.starts_with(['：', ':']) { return Some("dialogue_only") }
            if tail.starts_with(['，', ',', '！', '!', '、', ' '])
                && (card.id == me || c.target_id.as_ref().is_some_and(|id| id != &card.id))
                && ctx.state.active_characters().filter(|other| other.name == card.name).count() == 1
            {
                return Some("wrong_addressee");
            }
        }
        if text.starts_with(&card.id) && text[card.id.len()..].starts_with(['，', ',', '：', ':', ' ']) {
            return Some("dialogue_only");
        }
    }
    if ctx.public_events.iter().rev().take_while(|e| e.round_id.saturating_add(1) >= ctx.state.round)
        .any(|e| e.event_type == "KeeperBeatPlayed" && e.payload["narration"].as_str()
            .is_some_and(|line| text.chars().count() >= 8 && line.contains(text)))
    {
        return Some("dialogue_only");
    }
    let (incoming, replies) = tactics::private_parts(ctx);
    if incoming.iter().chain(&replies).any(|m| {
        let peer = if m.to == me { &m.from } else { &m.to };
        c.target_id.as_ref() != Some(peer) && quoted(text, &m.body)
    }) { return Some("private_echo") }
    if ctx.call_type == CallType::PrivateReply {
        let ask = incoming.iter().find(|m| m.to == me && Some(&m.from) == c.target_id.as_ref())?;
        let answer = plain(text.trim_start_matches(name(ctx.state, &ask.from)));
        if plain(&ask.body) == plain(text) || answer.is_empty() || (asks(&ask.body)
            && (matches!(answer.as_str(), "收到" | "嗯" | "哦" | "知道了" | "明白" | "再说" | "好的")
                || (text.ends_with(['?', '？']) && !text.contains(['。', '！', '!'])
                    && !(crate::drama::case_play(ctx.state) && observed_then_asked(text, name(ctx.state, &ask.from))))))
        {
            return Some("unanswered_question");
        }
    }
    None
}

/// 只有在线角色发来的实际私信会到这里。没有答复依据时不杜撰线索或替队友承诺。
pub(super) fn local_reply(ctx: &RoleContext<'_>) -> ScriptPayload {
    let (incoming, _) = tactics::private_parts(ctx);
    let Some(m) = recipient(ctx, &incoming, &tactics::contacts(ctx)) else { return ScriptPayload::Skip };
    if !asks(&m.body) { return ScriptPayload::Skip }
    let who = name(ctx.state, &m.from);
    let here = ctx.state.scene(ctx.character_id);
    let reply = if ["在哪里", "在哪儿", "到哪了", "你在哪"].iter().any(|s| m.body.contains(s)) {
        format!("{who}，我在{}。你到哪儿了？", here.name)
    } else if let Some(a) = here.legal_actions.iter().find(|a| !a.name.is_empty() && m.body.contains(&a.name)
        && !matches!(a.action_id.as_str(), "wait" | "observe") && tactics::available(ctx.state, ctx.character_id, a))
    {
        format!("{who}，{}这事我能试试，成不成还说不准。", a.name)
    } else {
        format!("{who}，我这边还没弄清，先别照我的猜测冒险。")
    };
    ScriptPayload::Reply(Some(ReplyIntent {
        character_id: ctx.character_id.into(), to_character_id: m.from.clone(), body: reply,
    }))
}
