//! 一拍只有一位队员占用公开频道。旁白和 NPC 先播，队友听见问题后才在下一拍作答。
//! 人名来自在场角色卡。脚本里不存角色真名，也不读取私信、人物动机或未公布的线索。
use std::collections::BTreeMap;

use maingodspace_core::model::CharacterCard;
use serde::{Deserialize, Serialize};

use crate::command::RoleContext;
use crate::keeper::{KeeperBeat, KeeperWorld};
use crate::state::EngineState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exchange {
    pub to: String,
    pub ask: String,
    /// 以实际触发的下一拍为键。检定失败或走岔道时，所见不同，答复也不同。
    pub answers: BTreeMap<String, String>,
}

impl Exchange {
    pub fn valid(&self, beat: &KeeperBeat, world: &KeeperWorld) -> bool {
        beat.dialogue.len() == 1 && beat.dialogue.values().all(|s| !s.trim().is_empty())
            && !self.to.trim().is_empty() && !beat.dialogue.contains_key(&self.to)
            && !self.ask.trim().is_empty() && !self.answers.is_empty()
            && self.answers.iter().all(|(id, text)| {
                !text.trim().is_empty() && *id != beat.beat_id
                    && world.beats.iter().any(|b| b.beat_id == *id)
            })
    }
}

fn fit(card: &CharacterCard, role: &str) -> i32 {
    match role {
        "R01" => card.attributes.observation,
        "R02" => card.attributes.body,
        "R03" => card.attributes.social,
        _ => card.attributes.will,
    }
}

/// 不同批次的新人可同名。沿用出战名单的固定位次，减员后也不把别人的称呼接过来。
fn address(state: &EngineState, card: &CharacterCard) -> String {
    if state.active_characters().any(|other| other.id != card.id && other.name == card.name) {
        if let Some(slot) = state.lineup.iter().position(|id| id == &card.id)
            .or_else(|| state.active_characters().position(|c| c.id == card.id))
        {
            return format!("{}号位的{}", slot + 1, card.name);
        }
    }
    card.name.clone()
}

/// 优先保留原声。岗位空缺时给擅长这件事的队友，先给被问的人留位置。
fn cast<'a>(state: &'a EngineState, beat: &KeeperBeat)
    -> Option<(&'a CharacterCard, Option<&'a CharacterCard>)>
{
    let role = beat.dialogue.keys().next()?;
    let to = beat.exchange.as_ref().map(|e| e.to.as_str());
    let scene = beat.trigger.iter().find_map(|c| c.strip_prefix("at_scene:"));
    let speaker = state.active_characters()
        .filter(|c| c.alive && scene.is_none_or(|s| state.scene(&c.id).scene_id == s))
        .max_by_key(|c| (c.id == *role, Some(c.id.as_str()) != to, fit(c, role)))?;
    let listener = to.and_then(|to| state.active_characters()
        .filter(|c| c.alive && c.id != speaker.id
            && state.scene(&c.id).scene_id == state.scene(&speaker.id).scene_id)
        .max_by_key(|c| (c.id == to, fit(c, to))));
    Some((speaker, listener))
}

fn answer<'a>(ctx: &RoleContext<'a>, script: &KeeperWorld, beat: &KeeperBeat)
    -> Option<(&'a CharacterCard, String)>
{
    let prev = ctx.state.round.checked_sub(1)?;
    let history = || ctx.public_events.iter().rev().copied()
        .take_while(|e| e.round_id >= prev)
        .filter(|e| e.round_id == prev && e.visibility == "public");
    let id = history().find(|e| e.event_type == "KeeperBeatPlayed")?.payload["beat_id"].as_str()?;
    let prior = script.beats.iter().find(|b| b.beat_id == id)?;
    let exchange = prior.exchange.as_ref()?;
    let reply = exchange.answers.get(&beat.beat_id)?;
    // 两拍之间可能已换场、减员或改为自由发言。按实际发言者和称呼寻人，不重排上一拍。
    history().filter(|e| e.event_type == "CommunicationSent" && e.payload["kind"] == "public")
        .find_map(|e| {
            let speaker = ctx.state.character(e.actor_id.as_deref()?)?;
            if !speaker.alive || !ctx.state.in_lineup(&speaker.id) { return None; }
            let name = e.payload["body"].as_str()?.strip_suffix(&exchange.ask)?.strip_suffix('，')?;
            let mut addressed = ctx.state.active_characters().filter(|c| {
                c.alive && c.id != speaker.id && address(ctx.state, c) == name
                    && ctx.state.scene(&c.id).scene_id == ctx.state.scene(&speaker.id).scene_id
            });
            let listener = addressed.next()?;
            addressed.next().is_none().then(|| (listener, format!("{}，{}", address(ctx.state, speaker), reply)))
        })
}

pub(super) fn public_line(ctx: &RoleContext<'_>, script: &KeeperWorld, beat: &KeeperBeat)
    -> Option<String>
{
    // 现场主持可能改写场景。只有剧本依据确实播出时才接预写台词。
    let heard = ctx.public_events.iter().rev().take_while(|e| e.round_id == ctx.state.round)
        .find(|e| e.event_type == "KeeperBeatPlayed" && e.visibility == "public")?;
    if !heard.payload["narration"].as_str()?.contains(&beat.fallback_narration) {
        return None;
    }
    if let Some((listener, text)) = answer(ctx, script, beat) {
        return (ctx.character_id == listener.id).then_some(text);
    }
    let (speaker, listener) = cast(ctx.state, beat)?;
    if speaker.id != ctx.character_id { return None; }
    if let (Some(exchange), Some(other)) = (&beat.exchange, listener) {
        return Some(format!("{}，{}", address(ctx.state, other), exchange.ask));
    }
    crate::night_shift::recall(ctx.state, ctx.character_id, script, &beat.beat_id)
        .or_else(|| beat.dialogue.values().next().cloned())
}
