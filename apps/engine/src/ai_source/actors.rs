//! 模型调用都是无会话请求。长期角色的连续性来自本存档内一对一的席位与个人见闻。
//! 只记已经发生的事，不保存模型原文、私聊正文、特殊身份、天赋片语或推理过程。
use super::{CallType, EngineState, EventEntry, MemoryItem, RoleContext};
use maingodspace_core::model::CharacterCard;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(crate) struct Cast(Vec<Option<Actor>>);

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
struct Actor {
    role: String,
    experiences: Vec<String>,
    contacts: BTreeMap<String, Contact>,
    #[serde(default,skip_serializing_if="super::evidence::Journal::is_empty")]
    evidence: super::evidence::Journal,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
struct Contact {
    exchanged: u32,
    observed: u32,
    followed_through: u32,
    last: String,
}

impl Cast {
    pub(crate) fn open(cards: &[CharacterCard]) -> Self {
        let mut cast = Self::default();
        cast.seat(cards);
        cast
    }

    pub(crate) fn restore(value: Value, cards: &[CharacterCard]) -> Result<Self, String> {
        if value.is_null() { return Ok(Self::open(cards)) }
        let mut cast: Self = serde_json::from_value(value).map_err(|_| "扮演席位格式错误")?;
        let mut ids = BTreeSet::new();
        for actor in cast.0.iter().flatten() {
            if !ids.insert(&actor.role) || !cards.iter().any(|c| c.id == actor.role) {
                return Err("扮演席位与名册不符，未合并任何角色的记忆".into());
            }
        }
        // 恢复到濒死窗口时，旧席位仍属于原角色。不能在这里按暂时为零的体力清空。
        cast.seat(cards);
        Ok(cast)
    }

    pub(crate) fn seat(&mut self, cards: &[CharacterCard]) {
        for card in cards.iter().filter(|c| crate::party::available(c)) {
            if self.0.iter().flatten().any(|a| a.role == card.id) { continue }
            let fresh = Some(Actor { role: card.id.clone(), ..Default::default() });
            if let Some(free) = self.0.iter_mut().find(|s| s.is_none()) {
                *free = fresh;
            } else {
                self.0.push(fresh);
            }
        }
    }

    pub(crate) fn begin_cycle(&mut self, cards: &[CharacterCard]) {
        for actor in self.0.iter_mut().flatten() { actor.evidence = Default::default() }
        self.seat(cards);
    }

    pub(super) fn evidence(&self, ctx: &RoleContext<'_>) -> super::evidence::Journal {
        let mut book = self.0.iter().flatten().find(|a| a.role == ctx.character_id)
            .map(|a| a.evidence.clone()).unwrap_or_default();
        // 兼容旧存档，也让刚播出的情报马上可用。只从本人的见闻补齐，不能翻整本主持台本。
        book.observe(ctx);
        book
    }

    pub(super) fn recall(&self, state: &EngineState, id: &str) -> Vec<MemoryItem> {
        let Some(actor) = self.0.iter().flatten().find(|a| a.role == id) else { return vec![] };
        let mut notes = Vec::new();
        // 上次同行的队友在本轮可能待命，不能据此向他广播新消息。
        for (peer, contact) in &actor.contacts {
            let Some(c) = state.character(peer).filter(|c| state.in_lineup(peer) && c.alive) else { continue };
            if !crate::command::can_whisper(state, id, peer) { continue }
            let mut parts = Vec::new();
            if contact.exchanged != 0 { parts.push(format!("与你说过话{}轮", contact.exchanged)) }
            if contact.observed != 0 && state.world.world_data_version.starts_with("2.") {
                parts.push(format!("当着你的面办过{}件事", contact.observed));
            } else if contact.observed != 0 {
                parts.push(format!("你见过{}次出手，最近{}", contact.observed, contact.last));
            }
            if contact.followed_through != 0 {
                parts.push(format!("{}次说了就动手", contact.followed_through));
            }
            if !parts.is_empty() {
                notes.push(MemoryItem { round: 0, text: format!("你记得{}{}。", c.name, parts.join("，")) });
            }
        }
        // 旧存档可能有同名剧本的末场动作和线索名。新版仅沿用人际经历。
        if !state.world.world_data_version.starts_with("2.") {
            notes.extend(actor.experiences.iter().rev().take(3).rev()
                .map(|s| MemoryItem { round: 0, text: s.clone() }));
        }
        notes
    }
}

/// 稳定编号供验收与状态检查使用，不返回席位持有的私人内容。
pub fn actor_slot(state: &EngineState, id: &str) -> Option<usize> {
    state.actors.0.iter().position(|s| s.as_ref().is_some_and(|a| a.role == id)).map(|i| i + 1)
}

impl Actor {
    fn observe(&mut self, ctx: &RoleContext<'_>, assisted: &BTreeSet<&str>) {
        self.evidence.observe(ctx);
        let state = ctx.state;
        let me = ctx.character_id;
        let mut spoke = BTreeSet::new();
        let mut acts = BTreeMap::new();
        let mut statements = BTreeMap::new();
        for e in &ctx.received_private {
            let (Some(from), Some(to)) = (e.actor_id.as_deref(), e.target_id.as_deref()) else { continue };
            // 只记得与谁有过接触，不记正文，也不把私聊里的提议当成公开承诺。
            spoke.insert(if from == me { to } else { from });
        }
        for e in ctx.public_events.iter().filter(|e| e.round_id == state.round) {
            let Some(who) = e.actor_id.as_deref() else { continue };
            let p = &e.payload;
            if e.event_type == "CommunicationSent" && p["kind"] == "public" {
                if let Some(line) = p["body"].as_str() {
                    statements.insert(who, line);
                    if who != me && state.character(me).is_some_and(|c| line.contains(&c.name)) {
                        spoke.insert(who);
                    }
                }
            }
            // 自己和同场队友实际通过了哪个步骤。没有结算的意图不作数。
            if e.event_type == "WorldFactChanged" && who == me && state.world.world_id != "零点退房"
                && !state.world.world_data_version.starts_with("2.") {
                if let Some(clue) = p["clue_id"].as_str() {
                    self.keep(format!("在《{}》你发现过「{}」。", state.world.name, clue));
                }
            }
        }
        // 当前回合的动作在决策上下文中始终隐藏。只有完成救援后才能读到这份已结算的投影。
        for e in &ctx.public_events {
            let Some(who) = e.actor_id.as_deref() else { continue };
            if e.round_id != state.round { continue }
            // 无检定的经手动作也算一次共事。只留次数，不把做了什么带到下个本。
            // 若随后还有检定，用最终检定覆盖本条，不能重复记功。
            if e.event_type == "WorldAdvanced" && e.payload["story_action"] == true
                && e.payload["walking"] != true && who != me {
                if let Some(task) = e.payload["action_name"].as_str() {
                    acts.insert(who, (task, None));
                }
            }
            if e.event_type != "CheckResolved" { continue }
            let (Some(id), Some(ok)) = (e.payload["action_id"].as_str(), e.payload["success"].as_bool())
                else { continue };
            let Some(action) = state.world.scenes.iter().flat_map(|s| &s.legal_actions)
                .find(|a| a.action_id == id) else { continue };
            acts.insert(who, (action.name.as_str(), Some(ok)));
        }
        for peer in spoke.into_iter().filter(|id| *id != me && state.character(id).is_some()) {
            let r = self.contacts.entry(peer.to_owned()).or_default();
            r.exchanged = r.exchanged.saturating_add(1);
        }
        for (who, (task, ok)) in acts {
            // 本地接管仍在现场留下真实后果，已由 evidence 记录。不能算成角色自己
            // 的承诺兑现、合作次数或个人成败，也不把网关状态透露给其他角色。
            if assisted.contains(who) { continue }
            // 旅馆的实物及分支只存于当次见闻。长期记住共事经历，不把上一局钥匙的去向带回开场。
            let last = match ok {
                None => "动手试过当时的办法".to_owned(),
                Some(result) if state.world.world_id == "零点退房" || state.world.world_data_version.starts_with("2.") =>
                    if result { "办成了当时的事".to_string() } else { "遇到了挫折".to_string() },
                Some(result) => format!("尝试「{task}」{}", if result { "成功" } else { "没成" }),
            };
            if who == me {
                self.keep(format!("在《{}》你{last}。", state.world.name));
            } else if state.character(who).is_some() {
                let c = self.contacts.entry(who.to_owned()).or_default();
                c.observed = c.observed.saturating_add(1);
                c.last = last;
                if statements.get(who).is_some_and(|s| {
                    // 同一轮、本人明确认领、同场确实动了手，才记一次言行相符。
                    // 提问、转述、否定和假设都不当承诺。是否兑现只认已播出的具体后果。
                    if state.world.world_data_version.starts_with("2.") {
                        let spoken = s.trim().trim_end_matches(['。', '！', '!', '.']);
                        let spoken = state.character(me).and_then(|c| spoken.strip_prefix(&c.name))
                            .and_then(|s| s.strip_prefix(['，', ','])).unwrap_or(spoken).trim();
                        return ["我来", "我去", "我负责", "我先"].iter()
                            .any(|prefix| spoken.strip_prefix(prefix) == Some(task));
                    }
                    ["我来", "我去", "我负责", "我先", "我打算"]
                        .iter().any(|prefix| s.contains(&format!("{prefix}{task}")))
                })
                {
                    c.followed_through = c.followed_through.saturating_add(1);
                }
            }
        }
    }

    fn keep(&mut self, line: String) {
        self.experiences.retain(|old| old != &line);
        self.experiences.push(line);
        if self.experiences.len() > 8 { self.experiences.remove(0); }
    }
}

pub(crate) fn remember_round(state: &mut EngineState, cycle: &[EventEntry]) {
    if state.phase != maingodspace_core::model::Phase::RoundEnd { return }
    let mut cast = std::mem::take(&mut state.actors);
    for slot in &mut cast.0 {
        let Some(a) = slot else { continue };
        if !state.character(&a.role).is_some_and(crate::party::available) {
            state.insights.remove(&a.role);
            *slot = None;
        }
    }
    cast.seat(&state.characters);
    let start = cycle.iter().rposition(|e| e.round_id != state.round).map_or(0, |i| i + 1);
    // 只读本轮已落地的最终行动来源。通讯失败、首次格式错误后纠正成功均不影响本人行动。
    let mut assisted = BTreeSet::new();
    if crate::drama::serial(state) {
        for e in &cycle[start..] {
            if e.visibility != "public" || e.payload["stage"] != "action" { continue }
            let Some(who) = e.actor_id.as_deref() else { continue };
            if e.payload["fallback"] == "script" {
                assisted.insert(who);
            } else if e.event_type == "AIRequestDispatched" {
                assisted.remove(who);
            }
        }
    }
    for a in cast.0.iter_mut().flatten().filter(|a| state.in_lineup(&a.role)) {
        let me = a.role.clone();
        a.observe(&RoleContext::from_events(state, &me, CallType::Action, 0, &cycle[start..]), &assisted);
    }
    state.actors = cast;
}
