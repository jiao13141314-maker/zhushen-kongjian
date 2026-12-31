//! 只将本人的可见信息、已结算的反馈和当前可执行的动作投影给模型。
//! 建议不直接提交意图，也不改变检定、先攻和结算时的第二次校验。

use maingodspace_ai::context::{MemoryItem, PrivateMessage};
use maingodspace_core::model::{ActionDef, Fact, Priority};

use crate::command::{assigned_lead, can_whisper, CallType, RoleContext};
pub(super) use crate::command::can_offer_action as available;

pub(super) fn visible_fact(fact: &Fact, role: &str) -> bool {
    fact.visible_to.iter().any(|id| id == "all" || id == role)
        || fact.discovered_by.iter().any(|id| id == role)
}

/// 存档可在复盘日志缺行时续跑。收件箱只保存本回合的发起消息，回复仍以已落盘的事件为准。
pub(super) fn private_parts(ctx: &RoleContext<'_>) -> (Vec<PrivateMessage>, Vec<PrivateMessage>) {
    let role = ctx.character_id;
    let round = ctx.state.round;
    let mut messages = Vec::new();
    let mut replies = Vec::new();
    for e in &ctx.received_private {
        let (Some(from), Some(to), Some(body)) =
            (&e.actor_id, &e.target_id, e.payload["body"].as_str()) else { continue };
        if e.round_id != round || e.visibility != "private" || e.event_type != "CommunicationSent"
            || (from != role && to != role) || !can_whisper(ctx.state, from, to)
        {
            continue;
        }
        let msg = PrivateMessage { round, from: from.clone(), to: to.clone(), body: body.to_owned() };
        match e.payload["kind"].as_str() {
            Some("private") => messages.push(msg),
            Some("private_reply") => replies.push(msg),
            _ => {}
        }
    }
    for (to, inbox) in &ctx.state.pending_private_inbox {
        for entry in inbox {
            let from = &entry.from_character_id;
            if (to == role || from == role) && can_whisper(ctx.state, from, to)
                && !messages.iter().any(|m| &m.from == from && &m.to == to) {
                messages.push(PrivateMessage {
                    round, from: from.clone(), to: to.clone(), body: entry.body.clone(),
                });
            }
        }
    }
    (messages, replies)
}

pub(super) fn contacts(ctx: &RoleContext<'_>) -> Vec<String> {
    ctx.state.alive_character_ids().into_iter().filter(|id| {
        if id == ctx.character_id || !ctx.state.character(id).is_some_and(crate::party::available)
            || !can_whisper(ctx.state, ctx.character_id, id) { return false }
        if ctx.call_type != CallType::PrivateReply { return true }
        if let Some(inbox) = ctx.state.pending_private_inbox.get(ctx.character_id) {
            return inbox.iter().any(|m| &m.from_character_id == id);
        }
        ctx.received_private.iter().any(|e| {
            e.round_id == ctx.state.round && e.visibility == "private"
                && e.event_type == "CommunicationSent" && e.payload["kind"] == "private"
                && e.actor_id.as_ref() == Some(id) && e.target_id.as_deref() == Some(ctx.character_id)
        })
    }).collect()
}

/// 仅检查已经对本角色公开的结果，不能借提示泄露未获得的线索或隐藏效果。
fn already_done(ctx: &RoleContext<'_>, action: &ActionDef) -> bool {
    let state = ctx.state;
    let role = ctx.character_id;
    let scene = state.scene(role);
    !action.success_effects.is_empty() && action.success_effects.iter().all(|effect| {
        if let Some(clue) = effect.strip_prefix("gain_clue:") {
            // 看到同伴把这件事办成就够了，无须接触同伴由此取得的私人笔记。
            return state.clues.get(role).is_some_and(|known| known.iter().any(|id| id == clue))
                || ctx.public_events.iter().rev().filter(|e| e.visibility == "public"
                    && e.round_id < state.round && e.payload["action_id"] == action.action_id
                    && e.actor_id.as_deref() != Some(role))
                    .find_map(|e| match e.event_type.as_str() {
                        "CheckResolved" => e.payload["success"].as_bool(),
                        "ActionSubmitted" if action.check_type == maingodspace_core::model::CheckType::None => Some(true),
                        _ => None,
                    }).unwrap_or(false);
        }
        if let Some(item) = effect.strip_prefix("item_granted:") {
            return state.inventory.get(role).is_some_and(|items| items.iter().any(|id| id == item));
        }
        if let Some((name, value)) = effect.strip_prefix("fact:").and_then(|s| s.split_once('=')) {
            return scene.facts.iter()
                .filter(|f| f.fact_id == name || f.fact_type == name)
                .any(|f| visible_fact(f, role) && state.fact_value(&scene.scene_id, &f.fact_id)
                    .is_some_and(|v| v == value || (!v.is_string() && v.to_string() == value)));
        }
        false
    })
}

/// 同场队员按相同顺序分配建议。一个人本回合只主办一件事，移动则须每人自行提交。
pub(super) fn suggestions(ctx: &RoleContext<'_>, actions: &mut [&ActionDef]) -> Vec<String> {
    let state = ctx.state;
    if crate::drama::serial(state) { return serial_work(ctx, actions) }
    let scene = state.scene(ctx.character_id);
    let mut hints = Vec::new();
    let mut done = Vec::new();
    let mut assignments = Vec::new();
    let mut personal = None;
    let mut busy = Vec::new();
    let mut moves = Vec::new();
    for &action in actions.iter() {
        let id = action.action_id.as_str();
        if matches!(id, "wait" | "observe") { continue }
        if action.priority == Priority::Move {
            moves.push(id);
            continue;
        }
        if already_done(ctx, action) {
            done.push(id);
            continue;
        }
        if let Some(lead) = assigned_lead(state, &scene.scene_id, action, &busy) {
            if lead == ctx.character_id { personal = Some(id) }
            busy.push(lead);
            assignments.push(format!("{lead} 可负责「{id}」（{}）", super::dialogue::name(state, lead)));
        }
    }
    // 分完全部工作才调整本人菜单的显示顺序。保留同伴任务、已办任务和所有可选分支，
    // 不替角色下决定，也不改引擎的结算顺序。
    actions.sort_by_key(|a| {
        let id = a.action_id.as_str();
        if personal == Some(id) { 0 }
        else if done.contains(&id) { 2 }
        else { 1 }
    });
    if !done.is_empty() {
        hints.push(format!("现场已有相应成果，避免重复：{}", done.join("、")));
    }
    if !assignments.is_empty() {
        hints.push(format!("分工建议（尚未行动）：{}。结合队友发言自行选择，不抢同一件事。",
            assignments.join("；")));
        if moves.is_empty() && !busy.contains(&ctx.character_id) {
            hints.push("若同伴已接手，留意他顾不到的地方或等他消息。说出新发现和上轮有什么不同，没看清就直说，别反复声称在查同一处，也别捏造结果。".into());
        }
    } else if !moves.is_empty() {
        hints.push("现场暂无其他待办。结合公开目标选择去向，同行者须各自提交移动。".into());
    }
    hints
}

#[derive(Default)]
struct Tasks<'a> {
    jobs: Vec<(Option<&'a str>, Vec<&'a ActionDef>)>,
    moves: Vec<&'a ActionDef>,
}

/// 交谈阶段只提醒共用机会。不暴露选项、后续分支或同伴能做什么。
pub(super) fn shared_choice(ctx: &RoleContext<'_>) -> bool {
    let state = ctx.state;
    if !crate::drama::local_cast(state) { return false }
    let me = ctx.character_id;
    let room = state.scene(me);
    crate::ensemble::script(state).is_some_and(|script| script.choices.iter().any(|group| {
        room.legal_actions.iter().filter(|a| a.priority != Priority::Move
            && !matches!(a.action_id.as_str(), "wait" | "observe")
            && group.contains(&a.action_id) && available(state, me, a)).nth(1).is_some()
    }))
}

/// 只对本人这份可执行菜单分组。互斥选项共用一个经手人，分工不预选分支。
/// 不咨询同伴的底线、个人线索、信任与冒险权重，也不取出组里未解锁的名称。
fn serial_plan<'a>(ctx: &RoleContext<'a>, actions: &[&'a ActionDef]) -> Tasks<'a> {
    let state = ctx.state;
    let room = &state.scene(ctx.character_id).scene_id;
    let mut plan = Tasks::default();
    let Some(script) = crate::ensemble::script(state) else { return plan };
    let parallel = script.parallel_rooms.contains(room);
    let mut people = state.active_characters().filter(|c| crate::party::available(c)
        && state.scene_by_character.get(&c.id) == Some(room)).map(|c| c.id.as_str()).collect::<Vec<_>>();
    people.sort_unstable();
    if people.is_empty() { return plan }
    // 轮流经手只依赖轮次和在场名单。队友有私下打算也不会改变建议。
    let first = state.round.saturating_sub(1) as usize % people.len();
    people.rotate_left(first);
    let mut groups: Vec<Vec<&ActionDef>> = Vec::new();
    for &a in actions.iter() {
        if matches!(a.action_id.as_str(), "wait" | "observe") { continue }
        if a.priority == Priority::Move {
            plan.moves.push(a);
            continue
        }
        if let Some(opts) = script.choices.iter().find(|o| o.contains(&a.action_id)) {
            if let Some(group) = groups.iter_mut().find(|g| opts.contains(&g[0].action_id)) {
                group.push(a);
                continue
            }
        }
        groups.push(vec![a]);
    }
    for group in groups {
        let lead = people.iter().position(|id| group.iter().all(|a|
            a.allowed_roles.iter().any(|r| r == "all" || r == *id))).map(|index| people.remove(index));
        if lead.is_some() && !parallel { people.clear() }
        plan.jobs.push((lead, group));
    }
    plan
}

/// 单席缺配置、超时或整队断网时也沿用同一份岗位表，避免本地与模型同时抢做。
/// 只在自己的备选项中用自己的性格取舍。与整局默认离线剧本的偏好算法相同。
pub(super) fn serial_fallback(ctx: &RoleContext<'_>) -> crate::command::ScriptPayload {
    use crate::command::{ActionIntent, ScriptPayload};
    let state = ctx.state;
    let me = ctx.character_id;
    let (Some(c), Some(script)) = (state.character(me), crate::ensemble::script(state))
        else { return ScriptPayload::Skip };
    let actions: Vec<_> = state.scene(me).legal_actions.iter().filter(|a| available(state, me, a)).collect();
    let plan = serial_plan(ctx, &actions);
    let task = if plan.jobs.is_empty() {
        plan.moves.first().copied()
    } else {
        plan.jobs.iter().find(|(lead, _)| *lead == Some(me)).and_then(|(_, group)|
            group.iter().copied().max_by_key(|a| crate::drama::rank_here(state, c, a, script)))
    };
    let Some(task) = task else { return ScriptPayload::Skip };
    ScriptPayload::Action(ActionIntent {
        character_id: me.into(), action_id: task.action_id.clone(), target: None,
        intent_text: task.description.clone(),
    })
}

/// 是否刚刚在同一处等过，仍没有新的见闻。只看本人已接收的公开事件。
/// 分在另一室的人从未参与判断。不能把真正在发生的下一场戏判作空等。
pub(super) fn pending_choice(ctx:&RoleContext<'_>)->bool {
    if !crate::drama::local_cast(ctx.state) || ctx.state.round<=1 {return false}
    let prev=ctx.state.round-1;
    let room=&ctx.state.scene(ctx.character_id).scene_id;
    let mut saw=false;
    for e in ctx.public_events.iter().rev().take_while(|e|e.round_id>=prev) {
        if e.visibility!="public" || e.payload["content_hidden"]==true ||
            e.payload["scene_id"].as_str().is_some_and(|r| r!=room) {continue}
        let mine=e.actor_id.as_deref()==Some(ctx.character_id);
        if e.round_id==prev && mine &&
            (e.event_type=="ActionSubmitted" && matches!(e.payload["action_id"].as_str(),Some("wait"|"observe"))
             || e.event_type=="WorldAdvanced" && e.payload["effect"]=="reveal_visible_information")
        {saw=true}
        if e.event_type=="WorldAdvanced" && (e.payload["story_action"]==true || mine && e.payload["scene_to"].is_string()) ||
            e.event_type=="KeeperBeatPlayed" && (e.round_id==ctx.state.round ||
                e.payload["story_turn"]=="answer" || e.payload["story_turn"]=="incident")
        {return false}
    }
    saw && ctx.state.scene(ctx.character_id).legal_actions.iter()
        .any(|a|!matches!(a.action_id.as_str(),"observe"|"wait") && available(ctx.state,ctx.character_id,a))
}

fn serial_work(ctx: &RoleContext<'_>, actions: &mut [&ActionDef]) -> Vec<String> {
    let plan = serial_plan(ctx, actions);
    let shared = crate::drama::local_cast(ctx.state)
        && plan.jobs.iter().any(|(_, group)| group.len() > 1);
    // 仅在本人的菜单恰好只有一组互斥办法时，直接指向下面的完整菜单。
    // 多组或另有出口时仍逐项列名，免得把独立的事也说成只能做一件。
    let one_group = shared && plan.jobs.len() == 1 && plan.moves.is_empty();
    let mut assignments = Vec::new();
    let mut exclusive = Vec::new();
    let mut personal = Vec::new();
    for (lead, group) in plan.jobs {
        let ids = group.iter().map(|a| a.action_id.as_str()).collect::<Vec<_>>();
        let task = if one_group {
            "这组行动".to_owned()
        } else if group.len() == 1 {
            format!("「{}」", ids[0])
        } else {
            format!("「{}」只选其一", ids.join("」或「"))
        };
        if let Some(id) = lead {
            if id == ctx.character_id { personal = ids }
            assignments.push(format!("{id} 可负责{task}（{}）", super::dialogue::name(ctx.state, id)));
        } else if group.len() > 1 {
            exclusive.push(task);
        }
    }
    let mut hints = Vec::new();
    if !assignments.is_empty() {
        // 此时发言已经结束，且本人看不到同伴将提交什么。只推荐自己能选的动作。
        let observe = personal.is_empty() && actions.iter().any(|a| a.action_id == "observe");
        let advice = if one_group {
            if observe { "本轮建议你选 observe，仍可改选。" } else { "可按现场和约定改选。" }
        } else if observe {
            "本轮建议你选 observe，避免和队友重复动手。仍可自行改选。"
        } else {
            "按现场和交谈自行判断，避免和队友重复动手。"
        };
        hints.push(format!("分工建议（尚未行动）：{}。{advice}", assignments.join("；")));
        if !personal.is_empty() && pending_choice(ctx) {
            hints.push("你已等过，这里没再出现新动静。刚才答应查的东西若已没法查，就按现有证据从此刻能做的事中选一种。若决定放弃，请选明确放弃的那项；原地观察无法再做一遍已经结束的试验。".into());
        }
        actions.sort_by_key(|a| {
            let id = a.action_id.as_str();
            if personal.contains(&id) || (personal.is_empty() && id == "observe") { 0 } else { 1 }
        });
    } else if !plan.moves.is_empty() {
        if crate::drama::local_cast(ctx.state) && plan.moves.len() > 1 {
            let room = &ctx.state.scene(ctx.character_id).scene_id;
            let nearby = ctx.state.lineup.iter().filter(|id| ctx.state.character(id)
                .is_some_and(|c| crate::party::available(c) && &ctx.state.scene(id).scene_id == room))
                .collect::<Vec<_>>();
            let index = nearby.iter().position(|id| id.as_str() == ctx.character_id).unwrap_or(0);
            if nearby.len()>1 {
                let suggested=&plan.moves[index % plan.moves.len()].action_id;
                hints.push(format!("你们可以分开查。若还没约好，建议你走「{suggested}」。有约定就按自己说的走。分开后听不到别处的动静，碰面再交换消息。"));
                actions.sort_by_key(|a| (&a.action_id != suggested, a.priority != Priority::Move));
            } else {
                hints.push("你可以自行选择一路，别处的事要亲眼见到或等见面再问。".into());
                actions.sort_by_key(|a| a.priority != Priority::Move);
            }
        } else {
            hints.push("想去下一处，需要自己选择移动，队友不能带你走。".into());
            actions.sort_by_key(|a| a.priority != Priority::Move);
        }
    }
    if !exclusive.is_empty() {
        hints.push(format!("另有互斥的办法，不能分头都做：{}。", exclusive.join("；")));
    }
    if one_group {
        hints.push("除等待和观察外，下列办法全队共用一次机会，只选其一。约好谁动手就让谁来。".into());
    } else if shared {
        hints.push("标着“只选其一”的每组办法，全队共用一次机会。约好谁动手就让谁来，其他人可观察或做别的事。".into());
    }
    hints
}

/// 从已公开的本人行动中提取反馈，按实际结算（含重掷）更新，不重复发送旧的自由文本。
pub(super) fn recent_actions(ctx: &RoleContext<'_>) -> Vec<MemoryItem> {
    let round = ctx.state.round;
    let mut memories = Vec::<MemoryItem>::new();
    for e in ctx.public_events.iter().rev()
        .take_while(|e| e.round_id.saturating_add(2) >= round)
        .filter(|e| e.round_id < round && e.visibility == "public"
            && e.actor_id.as_deref() == Some(ctx.character_id))
    {
        if memories.last().is_some_and(|m| m.round == e.round_id) { continue }
        let id = e.payload["action_id"].as_str().unwrap_or_default();
        let text = match e.event_type.as_str() {
            "WorldAdvanced" if e.payload["scene_to"].is_string() => {
                format!("你从{}到达{}。", e.payload["scene_from"], e.payload["scene_to"])
            }
            "WorldAdvanced" if e.payload["story_action"] == true => {
                let Some(task) = e.payload["action_name"].as_str() else { continue };
                format!("你动手尝试了「{task}」。")
            }
            "ActionRejected" if e.payload["reason"] == "dynamic_precondition_failed" => {
                format!("「{id}」的现场条件变化，行动未执行。")
            }
            "CheckResolved" if e.payload["success"] == false && !ctx.state.scene(ctx.character_id)
                .legal_actions.iter().any(|a| a.action_id == id && available(ctx.state, ctx.character_id, a)) => {
                format!("「{id}」未通过检定，现在不能重来。按刚刚发生的情况换个办法。")
            }
            "CheckResolved" if e.payload["success"] == false => {
                format!("「{id}」未通过检定。条件允许时可重试或请队友接手。")
            }
            "CheckResolved" if e.payload["success"] == true => format!("「{id}」已通过检定。"),
            "ActionSubmitted" if matches!(id, "wait" | "observe") => {
                if ctx.call_type != CallType::Action && crate::drama::serial(ctx.state) { continue }
                if id == "observe" { "你刚才留意过现场。看看有什么新变化，别重复上次的话。".into() }
                else { "你刚才在等同伴。若有新线索，可以试试其他做法。".into() }
            }
            "ActionSubmitted" if !id.is_empty() => format!("你曾尝试「{id}」。"),
            _ => continue,
        };
        memories.push(MemoryItem { round: e.round_id, text });
    }
    memories.reverse();
    memories
}

/// 只描述同场队友已做的事，不使用原始意图、掷骰数据、心理或未经证实的动作。
pub(super) fn seen_actions(ctx: &RoleContext<'_>) -> Vec<MemoryItem> {
    let mut witnessed = Vec::new();
    let mut done = std::collections::BTreeSet::new();
    for e in ctx.public_events.iter().rev().take_while(|e| e.round_id.saturating_add(1) >= ctx.state.round) {
        if e.round_id >= ctx.state.round || e.visibility != "public" { continue }
        let Some(peer) = e.actor_id.as_deref().filter(|id| *id != ctx.character_id)
            .and_then(|id| ctx.state.character(id)) else { continue };
        let text = match e.event_type.as_str() {
            "CheckResolved" => {
                let (Some(id), Some(ok)) = (e.payload["action_id"].as_str(), e.payload["success"].as_bool())
                    else { continue };
                let Some(action) = ctx.state.world.scenes.iter().flat_map(|s| &s.legal_actions)
                    .find(|a| a.action_id == id) else { continue };
                format!("你看见{}尝试「{}」，{}。", peer.name, action.name, if ok { "办成了" } else { "没办成" })
            }
            "ActionSubmitted" => {
                // 同伴的无检定动作已经过 perception 的同场、同轮、已生效核对。
                let Some(id) = e.payload["action_id"].as_str() else { continue };
                let Some(a) = ctx.state.world.scenes.iter().flat_map(|s| &s.legal_actions)
                    .find(|a| a.action_id == id && a.visibility == "public"
                        && a.check_type == maingodspace_core::model::CheckType::None) else { continue };
                format!("你看见{}已经做了「{}」。", peer.name, a.name)
            }
            "WorldAdvanced" if e.payload["scene_from"].is_string() && e.payload["scene_to"].is_string() => {
                // 在目的地只看见到达，不能推测对方在原地做过的事。
                format!("你看见{}换了地方。", peer.name)
            }
            "WorldAdvanced" if e.payload["story_action"] == true => {
                let Some(task) = e.payload["action_name"].as_str() else { continue };
                format!("你看见{}动手尝试「{task}」。", peer.name)
            }
            _ => continue,
        };
        if done.insert(peer.id.as_str()) { witnessed.push(MemoryItem { round: e.round_id, text }); }
    }
    witnessed.reverse();
    witnessed
}

pub(super) fn correction(ctx: &RoleContext<'_>) -> Option<String> {
    if ctx.call_seq == 0 { return None }
    let code = ctx.public_events.iter().rev()
        .take_while(|e| e.round_id == ctx.state.round)
        .find(|e| e.visibility == "public" && e.event_type == "ActionRejected"
            && e.actor_id.as_deref() == Some(ctx.character_id)
            && e.payload["stage"] == ctx.call_type.as_str())
        .and_then(|e| e.payload["code"].as_str());
    let tip = match code {
        Some("invalid_action_id") => "只按当前列表逐字复制 action_id，不要用名称、旧动作或臆造的动作。",
        Some("invalid_target_or_params") => "行动的 target_id 填 null，params 填空对象。通讯按可用名单选目标。",
        Some("invalid_private_target" | "invalid_public_target" | "invalid_channel") =>
            "公开通讯目标填 null，私聊只能填本阶段可选的对方 ID。",
        Some("result_claim_forbidden") => "只说打算做什么，不得宣告检定、数值或行动结果。",
        Some("dialogue_only") => "只写本人用嘴说出的一两句短话。删掉姓名标签、旁白、括号动作、技能和系统字段。",
        Some("wrong_addressee") => "按名单核对来信人的姓名与 ID。只对真正的收信人说话，别喊自己的名字。",
        Some("unanswered_question") => "直接回答来信所问，指出能做什么、不能做什么或自己不知道什么，不能只复读、说收到或反问。",
        Some("private_echo") => "不能复述私密信息或天赋片语。只谈眼前的事和自己的判断。",
        Some("truncated_response") => "上次输出过长，请省去可选字段，只写一句话和必填 JSON。",
        _ => "上次提交无效。按本阶段要求重新选择，只输出一个完整 JSON 对象。",
    };
    Some(format!("第 {} 次纠正：{tip}", ctx.call_seq))
}
