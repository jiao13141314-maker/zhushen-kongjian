//! 只传递一瞬的游戏情绪，不读取模型推理，也不截取角色档案或私聊文字。
use std::collections::BTreeMap;
use maingodspace_core::model::CharacterCard;
use serde::{Deserialize, Serialize};
use crate::{events::EventBuilder, state::EngineState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Feeling { Pain, Hesitation, Doubt, Worry, Resolve, Relief }

impl Feeling {
    // 封闭词表。即使角色名或档案中保留了某个秘密，片语也不可能从中复制文字。
    fn words(self) -> &'static str {
        match self {
            Self::Pain => "疼……撑住",
            Self::Hesitation => "还得留条退路",
            Self::Doubt => "哪儿不对",
            Self::Worry => "别再受伤了",
            Self::Resolve => "我能扛住",
            Self::Relief => "好险……",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Echo {
    round: u32,
    source: String,
    feeling: Feeling,
}

pub(crate) type Notes = BTreeMap<String, Vec<Echo>>;

fn capacity(c: &CharacterCard) -> usize {
    c.innate_talent.as_ref().map_or(0, |t| t.whisper_limit() as usize)
}

fn impression(c: &CharacterCard, checked: Option<bool>) -> Feeling {
    if c.status.hp * 2 <= c.status.max_hp { Feeling::Pain }
    else if checked == Some(false) { Feeling::Doubt }
    else if c.status.hp < c.status.max_hp { Feeling::Worry }
    else if checked == Some(true) { Feeling::Relief }
    else if c.risk_preference == "高" { Feeling::Resolve }
    else if c.risk_preference == "低" { Feeling::Hesitation }
    else { Feeling::Worry }
}

/// 调用点必须在当事人确实公开发言或完成可见检定之后，不能用尚未执行的意图触发。
pub(crate) fn witness(state: &mut EngineState, events: &mut EventBuilder, source: &str) {
    if crate::arena::active(state) || state.world.world_id == "雾钟公馆" { return; }
    let Some(e) = events.entries.last() else { return; };
    if e.visibility != "public" || e.actor_id.as_deref() != Some(source) || e.round_id != state.round { return; }
    let checked = match e.event_type.as_str() {
        "CommunicationSent" if e.payload["kind"] == "public" &&
            e.payload["body"].as_str().is_some_and(|s| !s.trim().is_empty()) => None,
        "CheckResolved" if e.payload["success"].is_boolean() => e.payload["success"].as_bool(),
        _ => return,
    };
    let Some(subject) = state.character(source) else { return; };
    if !state.in_lineup(source) || !crate::party::available(subject) { return; }
    let Some(place) = state.scene_by_character.get(source) else { return; };
    let feeling = impression(subject, checked);
    let witnesses = state.active_characters().filter(|c| c.id != source && crate::party::available(c)
        && state.scene_by_character.get(&c.id) == Some(place) && capacity(c) > 0)
        .map(|c| (c.id.clone(), capacity(c))).collect::<Vec<_>>();
    let corr = e.correlation_id.clone();
    for (holder, cap) in witnesses {
        let records = state.insights.entry(holder.clone()).or_default();
        if records.len() >= cap || records.iter().any(|old| old.round == state.round ||
            (old.source == source && old.feeling == feeling)) { continue; }
        records.push(Echo { round: state.round, source: source.to_owned(), feeling });
        // 只留次数。日志、复盘和目标本人都没有片语正文或隐藏信息。
        events.push("TalentTriggered", Some(&holder), None, serde_json::json!({
            "kind":"fleeting_impression", "used":records.len(), "limit":cap,
        }), "private", "program", state.round, &corr, state.save_seq);
    }
}

/// 只在本人输入中调用。格式保留听见的时间，避免把当时的感觉当成现在的事实。
pub fn heard(state: &EngineState, actor: &str) -> Vec<String> {
    let Some(c) = state.character(actor) else { return Vec::new(); };
    if !state.in_lineup(actor) || !crate::party::available(c)
        || crate::arena::active(state) || state.world.world_id == "雾钟公馆" { return Vec::new(); }
    state.insights.get(actor).into_iter().flatten().take(capacity(c))
        .filter(|v| v.round <= state.round && v.source != actor)
        .filter_map(|v| state.character(&v.source).map(|who| format!(
            "第{}回合，{}一闪而过的片语「{}」", v.round, who.name, v.feeling.words()
        ))).collect()
}

pub(crate) fn count(state: &EngineState, c: &CharacterCard) -> Option<(usize, usize)> {
    let cap = capacity(c);
    (cap > 0).then(|| (state.insights.get(&c.id).map_or(0, Vec::len), cap))
}
