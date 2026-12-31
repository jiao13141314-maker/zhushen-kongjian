//! 直播里的 public 表示主神可见。普通轮回者另按事件发生时的房间和种类判断。
use super::{BTreeMap, EngineState, EventEntry};
use std::collections::BTreeSet;

// 旧版主持事件没有事发房间。只能用这条已经播出的场记还原，不查未触发的对白和答案。
fn legacy_room(state: &EngineState, e: &EventEntry) -> Option<&'static str> {
    if state.world.world_id != "零点退房" || state.world.world_data_version.starts_with("2.")
        || e.event_type != "KeeperBeatPlayed" { return None }
    match e.payload["beat_id"].as_str()? {
        "旅_围巾" | "旅_早一分钟" | "旅_旧字" | "旅_残字" => Some("长明前台"),
        "旅_铁皮鸭" | "旅_分线" | "旅_回店" | "旅_上街" | "旅_值夜人" => Some("送洗口"),
        "旅_母子" | "旅_签名" | "旅_钥匙" | "旅_卡索" => Some("值夜柜"),
        "旅_铃舌" | "旅_交班" => Some("旋转门"),
        _ => None,
    }
}

pub(super) fn witnessed<'a>(
    state: &'a EngineState, me: &str, cycle: &'a [EventEntry],
) -> Vec<&'a EventEntry> {
    let mut places = state.active_characters().filter_map(|c| {
        state.scene_by_character.get(&c.id).map(|scene| (c.id.as_str(), scene.as_str()))
    }).collect::<BTreeMap<_, _>>();
    if !places.contains_key(me) { return Vec::new() }
    let mut seen = Vec::new();
    let mut completed = BTreeSet::new();
    // 逆向还原移动前的位置，重逢后不能补听隔壁的对话。存档缺少完整的转场时，以当轮广播为准。
    for e in cycle.iter().rev().filter(|e| e.visibility == "public" && e.round_id <= state.round) {
        let p = &e.payload;
        let who = e.actor_id.as_deref().unwrap_or("");
        let old_room = places.get(who).copied();
        if e.event_type == "WorldAdvanced" && old_room.is_some() {
            if let Some(room) = p["scene_from"].as_str().or_else(|| {
                p.get("broadcast").and_then(|_| p["scene_id"].as_str())
            }) {
                places.insert(who, room);
            }
        }
        let here = places[me];
        let nearby = |id: &str| places.get(id).copied() == Some(here);
        // 先还原事发位置。隐藏内容既不能进本轮对话，也不能写入日后的个人记事。
        // 无正文的私聊通知仍由下方的同室与收件人检查处理。
        if p["content_hidden"] == true && e.event_type != "CommunicationSent" { continue }
        if p["scene_id"].as_str().or_else(|| legacy_room(state,e)).is_some_and(|s| s != here) { continue }
        let key = (e.round_id, who, e.correlation_id.as_str());
        let public_action = || p["action_id"].as_str().is_some_and(|id|
            state.world.scenes.iter().find(|s| s.scene_id == here)
                .and_then(|s| s.legal_actions.iter().find(|a| a.action_id == id))
                .is_some_and(|a| a.visibility == "public"));
        let valid = match e.event_type.as_str() {
            "CommunicationSent" if nearby(who) => match p["kind"].as_str() {
                Some("public") => p["content_hidden"] != true && p["body"].is_string(),
                Some("private") => p["content_hidden"] == true && p.get("body").is_none()
                    && e.target_id.as_deref().is_some_and(nearby),
                _ => false,
            },
            "KeeperBeatPlayed" => p["narration"].is_string(),
            "ActionRejected" => who == me,
            // 结算游标枚举全队的动作，连未执行和隔壁房间的也在内。
            "WorldAdvanced" if p["round_completed"].is_number() => false,
            // 连载本以现场重验后实际开始的动作作证。拒绝用先提交的意向代替。
            "WorldAdvanced" if p["story_action"] == true => nearby(who) && public_action()
                && (e.round_id < state.round || state.phase == maingodspace_core::model::Phase::RoundEnd),
            "WorldAdvanced" => nearby(who) || (p["scene_to"].as_str() == Some(here) && old_room.is_some()),
            "WorldFactChanged" if nearby(who) || who == "system" || who == "main_god" => {
                if let Some(fact) = p["fact_id"].as_str() {
                    state.world.scenes.iter().find(|s| s.scene_id == here)
                        .and_then(|s| s.facts.iter().find(|f| f.fact_id == fact))
                        .is_some_and(|f| f.visible_to.iter().any(|id| id == "all" || id == me)
                            || f.discovered_by.iter().any(|id| id == me))
                } else if nearby(who) && p["clue_id"].is_string() {
                    // 同伴看得见已经动手，听不见由此获得的个人线索。关联号只用来核对动作。
                    completed.insert(key);
                    who == me
                } else { false }
            }
            // 只允许已经结束的回合。提示投影仅提取实际动作、成败、移动和公开后果。
            "CheckResolved" => nearby(who) && (who == me || public_action())
                && (e.round_id < state.round || state.phase == maingodspace_core::model::Phase::RoundEnd),
            "ActionSubmitted" if state.world.world_data_version.starts_with("2.") =>
                e.round_id < state.round && who == me && matches!(p["action_id"].as_str(), Some("observe" | "wait")),
            "ActionSubmitted" => e.round_id < state.round && nearby(who)
                && (who == me || (completed.contains(&key) && public_action())),
            "ItemGranted" | "EnemyDamaged" | "EnemyDefeated"
                | "DamageApplied" | "CharacterDied" => e.round_id < state.round && nearby(who),
            _ => false,
        };
        if valid { seen.push(e) }
    }
    seen.reverse();
    seen
}
