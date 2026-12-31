//! 只看同场名单和已经传到本人耳中的话，不看行动计划、预设答复和别人的角色卡。
use super::{dialogue, CallType, EngineState, RoleContext};

/// 对主动开口单独约定明确的沉默。残缺 JSON、空对象、截断和别的阶段仍走原校验。
pub(super) fn silent(ctx: &RoleContext<'_>, raw: &str) -> bool {
    ctx.call_type == CallType::Communication && crate::drama::serial(ctx.state)
        && serde_json::from_str::<serde_json::Value>(raw).is_ok_and(|reply|
            reply == serde_json::json!({"communication":null,"action":null}))
}

/// 同一房间的轮次和存活名单足以复原发言顺位。缺配置时仍由原席位的本地接管处理。
fn order<'a>(state: &'a EngineState, who: &str) -> Vec<&'a str> {
    let scene = state.scene_by_character.get(who);
    let mut seats = state.active_characters()
        .filter(|c| crate::party::available(c) && scene == state.scene_by_character.get(&c.id))
        .map(|c| c.id.as_str()).collect::<Vec<_>>();
    seats.sort_unstable();
    if !seats.is_empty() {
        let index = state.round.saturating_sub(1) as usize % seats.len();
        seats.rotate_left(index);
    }
    seats
}

pub(crate) fn communication_waves(state: &EngineState, roles: &[String]) -> (Vec<String>, Vec<String>) {
    if !crate::drama::serial(state) { return (roles.to_vec(), Vec::new()) }
    roles.iter().cloned().partition(|id| order(state, id).first().copied() == Some(id.as_str()))
}

/// 调度在预占调用次数、计时和故障处理之前查询。纯旁听仍保留当轮见闻和行动。
pub(crate) fn npc_floor(state: &EngineState, role: &str, cycle: &[super::EventEntry]) -> bool {
    if !crate::drama::case_play(state) || !cycle.iter().rev().take_while(|e| e.round_id == state.round)
        .any(|e| e.event_type == "KeeperBeatPlayed" && e.payload["floor"] == "npc") { return false }
    listening_only(&RoleContext::from_events(state, role, CallType::Communication, 0, cycle))
}

pub(super) fn listening_only(ctx: &RoleContext<'_>) -> bool {
    if ctx.call_type != CallType::Communication || !crate::drama::case_play(ctx.state) { return false }
    let Some(here) = ctx.state.scene_by_character.get(ctx.character_id) else { return false };
    ctx.public_events.iter().rev().take_while(|e| e.round_id == ctx.state.round)
        .any(|e| e.event_type == "KeeperBeatPlayed" && e.visibility == "public"
            && e.payload["scene_id"].as_str() == Some(here.as_str()) && e.payload["floor"] == "npc")
}

pub(super) fn addressable(e: &super::EventEntry) -> Option<(&str, &str)> {
    if e.event_type != "KeeperBeatPlayed" || e.visibility != "public" || e.payload["content_hidden"] == true { return None }
    let words = e.payload["npc_line"].as_str()?.trim();
    let name = e.payload["npc_name"].as_str()?.trim();
    if name.is_empty() || words.is_empty() || !e.payload["narration"].as_str()?.contains(words) {
        return None;
    }
    Some((name, words))
}

/// 只有已公开、确实说出口的话才能附上收话人。旧档或不明确的群体称呼不猜对象。
pub(super) fn npc_target(e: &super::EventEntry) -> Option<&str> {
    addressable(e)?;
    let to = e.payload["npc_to"].as_str()?.trim();
    (!matches!(to, "" | "大家" | "所有人" | "你们" | "众人" | "全体" | "在场所有人")
        && !to.contains(['\n','\r'])).then_some(to)
}

#[derive(Clone, Copy)]
enum Exchange<'a> {
    Open,
    Asked(&'a str),
    Waiting { from: &'a str, for_whom: &'a str },
    Answer { from: &'a str, to: &'a str },
}

/// 对方还没开过口时，也可能已经由现场介绍。只核对眼前文字中出现过的称呼，
/// 不读取未触发的 NPC 表、称呼别名或预设对答。
fn introduced<'a>(ctx: &RoleContext<'_>, text: &'a str) -> Option<&'a str> {
    let scene = ctx.state.scene(ctx.character_id);
    text.split(['。','！','!','？','?','\n']).filter_map(|line| {
        let (name, _) = line.trim().split_once(['，',',','：',':',' '])?;
        if !(2..=8).contains(&name.chars().count()) { return None }
        let (request, _) = dialogue::directed(ctx,text,name,"")?;
        if !request.contains(['你','您']) { return None }
        let visible = scene.description.contains(name)
            || scene.visible_information.iter().any(|info| info.contains(name))
            || ctx.public_events.iter().any(|e| e.event_type == "KeeperBeatPlayed"
                && e.payload["scene_id"] == scene.scene_id
                && e.payload["narration"].as_str().is_some_and(|n| n.contains(name)));
        visible.then_some(name)
    }).next()
}

/// 不查剧本里谁有预设回答。从听到的公开问话和后续回应恢复当前在谈的事。
fn exchange<'a>(ctx: &'a RoleContext<'_>) -> Exchange<'a> {
    let s = ctx.state;
    let me = ctx.character_id;
    let here = &s.scene(me).scene_id;
    let hears = ctx.public_events.iter().rev().copied()
        .take_while(|e| e.round_id == s.round)
        .filter(|e| e.visibility == "public" && e.payload["scene_id"].as_str().is_none_or(|v| v == here));
    for event in hears.clone() {
        if let Some((speaker, words)) = addressable(event) {
            let recipient = npc_target(event).or_else(|| {
                // 未写收话人时，只认说出口的明确称呼，绝不翻找剧本里的角色表。
                s.active_characters().filter(|c| crate::party::available(c) && s.scene_by_character.get(&c.id) == Some(here))
                    .map(|c| c.name.as_str()).find(|name| dialogue::directed(ctx, words, name, "").is_some())
            });
            let answer = event.payload["story_turn"] == "answer";
            if let Some(to) = recipient.filter(|_| if answer {
                words.contains(['？','?'])
            } else { dialogue::asks(words) }) {
                // 两个现场人物交谈不一定生成玩家问答的 parent_event_id。
                // 只把被问者当面回给提问人的话算作应答。
                if hears.clone().take_while(|later| later.event_id != event.event_id).any(|later| {
                    if let Some((who, _)) = addressable(later) {
                        return who == to && npc_target(later) == Some(speaker)
                            && later.parent_event_id.as_ref().is_none_or(|id| id == &event.event_id);
                    }
                    later.event_type == "CommunicationSent" && later.payload["kind"] == "public"
                        && later.actor_id.as_deref().is_some_and(|id| dialogue::name(s,id) == to)
                        && later.payload["addressed_to"].as_str().is_none_or(|id| dialogue::name(s,id) == speaker)
                })
                {
                    return Exchange::Answer { from: to, to: speaker };
                }
                return if to == dialogue::name(s, me) {
                    Exchange::Asked(speaker)
                } else {
                    Exchange::Waiting { from: speaker, for_whom: to }
                };
            }
            if answer {
                // 只能沿自己听见的那一条公开问题找人，不能跟随全局日志跨房间追溯。
                let parent = event.parent_event_id.as_ref().and_then(|id| hears.clone()
                    .skip_while(|e| e.event_id != event.event_id).skip(1).find(|e|
                    &e.event_id == id && e.event_type == "CommunicationSent" && e.payload["kind"] == "public"))
                    .and_then(|e| e.actor_id.as_deref()).map(|id| dialogue::name(s, id));
                if let Some(to) = recipient.or(parent) {
                    return Exchange::Answer { from: speaker, to };
                }
                return Exchange::Open;
            }
            if dialogue::asks(words) { return Exchange::Open }
            continue;
        }
        if event.event_type != "CommunicationSent" || event.payload["kind"] != "public" { continue }
        let (Some(id),Some(body)) = (event.actor_id.as_deref(),event.payload["body"].as_str()) else { continue };
        if id == me || !dialogue::asks(body) { continue }
        let mut known = s.active_characters().filter(|c| c.id != id && crate::party::available(c)
            && s.scene_by_character.get(&c.id) == Some(here))
            .map(|c| c.name.as_str()).chain(ctx.public_events.iter().rev().filter_map(|e| {
                if e.payload["scene_id"].as_str() != Some(here.as_str()) { return None }
                addressable(e).map(|(who,_)| who)
            }));
        let to = known.find(|name| dialogue::directed(ctx, body, name, "").is_some())
            .or_else(|| introduced(ctx,body));
        if let Some(to) = to {
            let from = dialogue::name(s, id);
            return if to == dialogue::name(s, me) {
                Exchange::Asked(from)
            } else {
                Exchange::Waiting { from, for_whom: to }
            };
        }
    }
    Exchange::Open
}

pub(super) fn waiting(ctx: &RoleContext<'_>) -> bool {
    ctx.call_type == CallType::Communication && crate::drama::serial(ctx.state)
        && matches!(exchange(ctx), Exchange::Waiting { .. })
        && dialogue::open_request(ctx).is_none()
}

/// 首位沉默时，另一人可以提出本室第一问。并发回答落地前再看一次实际发言，
/// 不窥探同伴的草稿、私信或其他房间，也不把 NPC 自己的陈述当成队员发言。
fn quiet_room(ctx: &RoleContext<'_>) -> bool {
    crate::drama::case_play(ctx.state) && !listening_only(ctx)
        && !ctx.public_events.iter().rev().take_while(|e| e.round_id == ctx.state.round)
            .any(|e| e.event_type == "CommunicationSent" && e.visibility == "public"
                && e.payload["kind"] == "public" && e.payload["body"].is_string())
}

/// 只比较两次在场名单。到场的人能看见谁在等自己，等候的人能看见谁进来了。
/// 缺少现场名单时只认亲眼看见的到达。两人一道转场不算分开后重逢。
fn just_met(ctx: &RoleContext<'_>, peer: &str) -> bool {
    let me = ctx.character_id;
    let now = ctx.state.round;
    if now <= 1 { return false }
    let here = &ctx.state.scene(me).scene_id;
    let recent = ctx.public_events.iter().rev().copied()
        .take_while(|e| e.round_id >= now-1)
        .filter(|e| e.event_type == "WorldAdvanced" && e.visibility == "public"
            && e.payload["content_hidden"] != true);
    let present = |who: &str, round| recent.clone().any(|e|
        e.round_id == round && e.actor_id.as_deref() == Some(who) && e.payload["broadcast"].is_array());
    if present(peer,now-1) { return false }
    let arrival = |who: &str| recent.clone().find_map(|e| {
        if e.round_id != now-1 || e.actor_id.as_deref() != Some(who) || e.payload["scene_to"] != *here {
            return None;
        }
        e.payload["scene_from"].as_str().filter(|from| *from != here)
    });
    let mine = arrival(me);
    if let Some(from) = arrival(peer) { return mine != Some(from) }
    mine.is_some() && present(me,now-1) && present(me,now) && present(peer,now)
}

fn partner_cue(ctx: &RoleContext<'_>, peers: &[&str]) -> String {
    let state = ctx.state;
    let peer = dialogue::name(state, peers[0]);
    if crate::drama::local_cast(state) && quiet_room(ctx) {
        if let Some(id) = peers.iter().find(|id| just_met(ctx, id)) {
            let back = dialogue::name(state, id);
            return format!("你和{back}刚碰头。叫住{back}，说一件你刚才亲眼看到或亲耳听到的事，问问对方那边怎么样。没听对方说过的事别替人猜。");
        }
        // 只用本人能走的不同出口判断能否分头。不提前传动作名、描述或同伴意图。
        let scene = state.scene(ctx.character_id);
        let mut exits = scene.legal_actions.iter().filter(|a|
            a.priority == maingodspace_core::model::Priority::Move
                && crate::command::can_offer_action(state, ctx.character_id, a))
            .flat_map(|a| &a.success_effects).filter_map(|s| s.strip_prefix("scene:"))
            .filter(|dest| *dest != scene.scene_id);
        if exits.next().is_some_and(|first| exits.any(|other| other != first)) {
            return format!("这里可以分头走。和{peer}说清你打算去哪儿，问对方愿不愿意查另一边。担心落单也可以约着一起走。只提眼前已知的去处。");
        }
    }
    if crate::drama::local_cast(state) {
        return format!("眼下最想跟{peer}说哪一句？可以叫住他、悄声提醒、问一处你没弄懂的事。说完就停，把答话留给他。没话也可以不说。");
    }
    format!("现在可以跟{peer}核对一件事。刚发生的事，哪一点会让你们做错决定？用平常的短句，先叫{peer}，把自己的疑问或不同意见说清。可以问对方怎么看。别替他答，别考他已经明说过的事。")
}

pub(super) fn cue(ctx: &RoleContext<'_>, addressed: bool, visible: &mut Vec<String>) {
    if ctx.call_type != CallType::Communication || !crate::drama::serial(ctx.state) { return }
    let state = ctx.state;
    let me = dialogue::name(state, ctx.character_id);
    let seats = order(state, ctx.character_id);
    let first = seats.first().copied() == Some(ctx.character_id);
    // 只按这一轮实际看到的镜头分配说话机会。不传编剧的题目、证词表或答案。
    let partners = crate::drama::case_play(state) && seats.len() > 1 &&
        ctx.public_events.iter().rev().take_while(|e| e.round_id == state.round).any(|e|
            e.visibility == "public" && e.event_type == "KeeperBeatPlayed"
            && e.payload["scene_id"] == state.scene(ctx.character_id).scene_id
            && e.payload["floor"] == "partners");
    let mut cue = if addressed && crate::drama::local_cast(state) {
        "同伴点了你。先接他最后那句话，问到了才补他不知道的部分。商量分工，答应或拒绝就行。别重述他的话。".to_string()
    } else if addressed {
        "先回答点你名的人。开头叫他的名字，先正面答那一句，再说依据。没看清就直说。别另问一件事。".to_string()
    } else {
        match exchange(ctx) {
            Exchange::Asked(who) => format!("{who}在问你。只答他关心的那件事，没听清就问明白。"),
            Exchange::Waiting { from, for_whom } =>
                format!("{from}在问{for_whom}。你在旁听，等{for_whom}开口。这时不要插话。"),
            Exchange::Answer { from, to } =>
                format!("{from}刚回答了{to}。只有这句话与你直接有关，或你能指出其中具体的误会，才有必要接话。"),
            Exchange::Open if first && partners => partner_cue(ctx, &seats[1..]),
            Exchange::Open if partners && !quiet_room(ctx) => {
                let lead = dialogue::name(state, seats[0]);
                format!("听听{lead}刚才的判断。你有不同看法、能补一条依据或看到危险，就叫住{lead}，只接他这件事。别把刚说的再讲一遍。")
            }
            Exchange::Open if first => {
                let mut lead = "这轮你先开口也可以。照常办事就好，有不明白的地方才开口问。".to_owned();
                if let Some((who,_)) = ctx.public_events.iter().rev().take_while(|e| e.round_id == state.round)
                    .filter(|e| e.payload["scene_id"].as_str() == Some(state.scene(ctx.character_id).scene_id.as_str()))
                    .find_map(|e| addressable(e)) {
                    lead.push_str(&format!("刚听到{who}说话。他在问你们就先回答。想向他核实，先叫他，用一句话只问他有机会知道的事，别问他刚讲过的。"));
                }
                lead
            }
            Exchange::Open if seats.get(1).copied() == Some(ctx.character_id) && quiet_room(ctx) =>
                "同伴还没开口。眼前真有件事想问清楚，就叫住知道情况的人，告诉他你为什么问。".to_owned(),
            Exchange::Open =>
                format!("你是{me}。没人点名问你。这话牵涉到你，或你看出有人误会了，才值得说一声。"),
        }
    };
    // 见过交班簿上的说明，才知道怎样正式报名字。
    let here = state.scene_by_character.get(ctx.character_id);
    let audible = || ctx.public_events.iter().rev().take_while(|e| e.round_id==state.round)
        .filter(|e| e.event_type=="KeeperBeatPlayed" && e.payload["content_hidden"]!=true &&
            e.payload["scene_id"].as_str()==here.map(String::as_str))
        .filter_map(|e|e.payload["narration"].as_str());
    let cast=crate::drama::local_cast(state);
    if cast && seats.len() > 1 && super::tactics::shared_choice(ctx) {
        // 只依据首位已经说出口的同室原话。即使他说“我来”，也不代表已经动手。
        let heard = !first && ctx.public_events.iter().rev()
            .take_while(|e| e.round_id == state.round)
            .any(|e| e.event_type == "CommunicationSent" && e.visibility == "public"
                && e.actor_id.as_deref() == seats.first().copied()
                && e.payload["kind"] == "public" && e.payload["content_hidden"] != true
                && e.payload["scene_id"].as_str() == here.map(String::as_str)
                && e.payload["body"].as_str().is_some_and(|b| !b.trim().is_empty()));
        if heard {
            let who = dialogue::name(state, seats[0]);
            cue.push_str(&format!("若{who}刚说要接手，别再许诺同时用同一件东西或抢同一次机会。不同意可以说理由，或商量换手。别当他已经做完了。"));
        } else if first {
            cue.push_str("若几个人得用同一件东西，或机会只有一次，愿意动手就说清自己要做什么。");
        }
    }
    // 不把一次性的远期规则变成整晚每句对话的主题。
    if (!cast || audible().any(|text|["遗体","尸体","推床","交班簿","报名字","死者"].iter().any(|w|text.contains(w)))) &&
        crate::night_shift::active(state) && ctx.public_events.iter().any(|e|
        e.event_type == "KeeperBeatPlayed" && ["field_note", "narration"].iter().any(|key|
            e.payload[*key].as_str().is_some_and(|s| s.contains("对讲机") && s.contains("交班簿"))))
    {
        let saw_automatic_entry = ctx.public_events.iter().any(|e|
            e.event_type=="KeeperBeatPlayed" && e.payload["content_hidden"]!=true
            && e.payload["field_note"].as_str().is_some_and(|text|text.contains("交班簿自行写下")));
        if cast {
            cue.push_str("正式登记留给行动。没亲耳听到谁报过名字，就别把这事安在谁身上。");
        } else if saw_automatic_entry {
            cue.push_str("用对讲机正式报名字得等到行动时。说清判断或打算。簿上有名字，未必有人报过。");
        } else {
            cue.push_str("用对讲机正式报名字得等到行动时，商量谁是死者时说清你的判断或打算，别把还没报的说成已经报了。");
        }
    }
    if crate::drama::case_play(state) {
        if cast {
            if audible().any(|text| ["掐住","跪到","抬头去","要看清","往栏杆","别松","救命","掉下","卡在","吊绳","勒进","撑不住","快沉","滑下","倒了下去"].iter().any(|w|text.contains(w))) {
                cue.push_str("事情就在眼前。真着急，先喊人或拦人，一口气说得完。来不及解释就别解释。");
            } else {
                cue.push_str("按你跟这人的交情说话。一两句就够，没必要每句都带结论、道理或反问。刚听见的别换个说法讲回去。");
            }
            if super::tactics::pending_choice(ctx) {
                cue.push_str("你们已经停下来等过了。别再把上一轮的话说一遍，有变化才开口。来不及办的事别再许诺。");
            }
            cue.push_str("要叫人就先叫名字。别替别人做决定。本地人不知道你的来历，主神、轮回者、任务和期限只可私聊同伴。");
        } else {
            cue.push_str("称呼放在句首，少说套话，不宣称办成了还没做的事。通常当面说，确有必要瞒着旁人才私聊。同伴说的是打算，就别当他已经动过手。");
        }
    }
    cue.push_str("没新话就沉默，输出 {\"communication\":null,\"action\":null}。");
    visible.push(cue);
}

/// 只比较说出的内容。保留否定、数字和实词，不能把立场相反的两句并成一句。
fn phrasing(body: &str) -> String {
    let words = dialogue::plain(body);
    let words = words.trim_start_matches("请问").trim_start_matches("我想问")
        .trim_start_matches("我也想问").trim_end_matches(['啊','呀','呢','吧','吗']);
    words.replace("到底", "").replace("究竟", "").replace("还是", "或")
        .replace(['的','了','是'], "")
}

fn question(body: &str) -> Option<String> {
    let tail = body.trim().trim_end_matches(['”','」','。','！','!']);
    if !tail.ends_with(['？','?','吗','呢']) { return None }
    let q = tail.rsplit(['。','！','!']).next()?;
    let words = phrasing(q);
    (words.chars().count() >= 3).then_some(words)
}

fn same_statement(left: &str, right: &str) -> bool {
    let a = dialogue::plain(left);
    let b = dialogue::plain(right);
    a == b || (a.chars().count() >= 6 && b.chars().count() >= 6 && phrasing(&a) == phrasing(&b))
}

fn addressed_to<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let rest = text.trim_start().strip_prefix(name)?;
    let body = rest.trim_start_matches(['，',',','：',':','！','!','、',' ']);
    (body != rest || rest.starts_with('你')).then_some(body)
}

/// 第二波内仍是并发的，最终落地前用刚更新的个人见闻再筛一次，命中即沉默。
pub(crate) fn redundant_public(ctx: &RoleContext<'_>, text: &str) -> bool {
    if ctx.call_type != CallType::Communication || !crate::drama::serial(ctx.state) { return false }
    let round = ctx.state.round;
    let recent = ctx.public_events.iter().rev().copied()
        .take_while(|e| e.round_id.saturating_add(2) >= round)
        .filter(|e| e.visibility == "public" && e.round_id <= round);
    let seats = order(ctx.state, ctx.character_id);
    let npcs = recent.clone().filter_map(addressable);
    let body = |words| npcs.clone().find_map(|(who,_)| addressed_to(words, who)).unwrap_or(words);
    // 其他人仍可反驳在场人物、私下商量或回答队友。第二句话单独点名也算提问。
    if seats.first().copied() != Some(ctx.character_id) {
        // 被点名的人可以向提问者确认自己有没有听明白。旁听者仍不另开一轮盘问。
        let talk = exchange(ctx);
        let may_start = matches!(talk, Exchange::Open) && quiet_room(ctx) && dialogue::open_request(ctx).is_none();
        let asked_by = match talk {
            Exchange::Asked(who) => Some(who),
            _ => None,
        };
        if !may_start && npcs.clone().any(|(who, _)| {
            if Some(who) == asked_by { return false }
            // 也可能先喊人并说明缘由，紧挨着的下一句话才有问号。
            text.split_inclusive(['。','！','!','？','?']).any(|line|
                question(line).is_some() && addressed_to(line, who).is_some())
                || (crate::drama::case_play(ctx.state)
                    && dialogue::directed(ctx, text, who, "").is_some_and(|(_, question)| question))
        })
        {
            return true;
        }
    }
    let statement = body(text);
    let length = dialogue::plain(statement).chars().count();
    if npcs.clone().any(|(_, said)| (length >= 4 && same_statement(statement, said))
        || (length >= 6 && said.split(['。','！','？','!','?']).any(|line| same_statement(statement, line)))) {
        return true;
    }
    let q = question(text);
    for e in recent.filter(|e| e.event_type == "CommunicationSent" && e.payload["kind"] == "public") {
        let Some(prior) = e.payload["body"].as_str() else { continue };
        if e.round_id == round && (same_statement(text, prior)
            || (q.is_none() && question(prior).is_none() && same_statement(statement, body(prior)))) { return true }
        // 连续追问要连同称呼一起比较。改问另一位证人、新证据或否定别人的判断都保留。
        if q.is_some() && question(prior) == q { return true }
    }
    false
}
