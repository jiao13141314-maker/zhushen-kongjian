//! 带队内台词的剧本。只为离线演出选择意图，所有检定、转场和结算仍走同一引擎。
//! 没有独立的“第几幕”游标。当前场景、线索、已播旁白与敌人血量都来自存档。
pub(crate) mod npc;
pub(crate) mod dialogue;

use std::collections::BTreeMap;
use maingodspace_core::model::{ActionDef, Priority};

use crate::command::{
    check_preconditions, ActionIntent, CallType, CommunicationIntent, CommunicationKind, RoleContext,
    ScriptPayload,
};
use crate::keeper::KeeperWorld;
use crate::state::EngineState;

pub(crate) fn script(state: &EngineState) -> Option<&KeeperWorld> {
    state.keeper_catalog.worlds.get(&state.world.world_id).filter(|w| w.ensemble)
}

/// 仅约束本子明示的一次性机关。既有改写白名单、权限和价格由干预台照常校验。
pub(crate) fn rewrite_open(state: &EngineState, scene: &str, fact: &str) -> bool {
    let Some(window) = script(state)
        .and_then(|s| s.close_rewrites.get(&format!("{scene}:{fact}"))) else {
        return true;
    };
    let present = state.active_characters().any(|c| c.alive && state.scene(&c.id).scene_id == scene);
    let open = script(state).and_then(|s| s.open_rewrites.get(&format!("{scene}:{fact}")))
        .is_none_or(|when| when.iter().all(|c| crate::keeper::condition_holds(state, c)));
    present && open && !window.iter().any(|c| crate::keeper::condition_holds(state, c))
}

/// 模型只看到此刻可做的事，尚未触发的选项及其描述不得提前泄底。
pub(crate) fn available(state: &EngineState, actor: &str, a: &ActionDef) -> bool {
    a.allowed_roles.iter().any(|r| r == "all" || r == actor)
        && check_preconditions(state, a, actor).is_ok()
}

/// 保留在场者的原台词。缺席位置交给最擅长相应工作的新人，每人每拍只接一句。
/// 所有人按同一份场上名单分配，换队、读档、减员都不用存另一份角色映射。
fn line_for<'a>(state: &EngineState, id: &str, lines: &'a BTreeMap<String, String>) -> Option<&'a String> {
    if lines.is_empty() || lines.contains_key(id) || matches!(id, "R01" | "R02" | "R03") {
        return lines.get(id);
    }
    let scene = &state.scene(id).scene_id;
    let present: Vec<_> = state.active_characters()
        .filter(|c| c.alive && &state.scene(&c.id).scene_id == scene).collect();
    let mut stand_ins: Vec<_> = present.iter().copied()
        .filter(|c| !matches!(c.id.as_str(), "R01" | "R02" | "R03") && !lines.contains_key(&c.id))
        .collect();
    for (role, line) in lines {
        if present.iter().any(|c| &c.id == role) { continue; }
        let (i, _) = stand_ins.iter().enumerate().max_by_key(|(_, c)| match role.as_str() {
            "R01" => c.attributes.observation,
            "R02" => c.attributes.body,
            "R03" => c.attributes.social,
            _ => c.attributes.will,
        })?;
        if stand_ins.remove(i).id == id { return Some(line); }
    }
    None
}

/// 同一件事只交给一位擅长的人。有人缺席、阵亡或刚被招募时，直接由在场者接棒。
/// 移动按人结算，不能靠一个人的动作替全队传送。
pub(crate) fn perform(ctx: &RoleContext<'_>, script: &KeeperWorld) -> ScriptPayload {
    let state = ctx.state;
    let id = ctx.character_id;
    let scene = state.scene(id);
    let cue = ctx.public_events.iter().rev()
        .take_while(|e| e.round_id == state.round)
        .find(|e| e.event_type == "KeeperBeatPlayed")
        .and_then(|e| e.payload["beat_id"].as_str())
        .and_then(|bid| script.beats.iter().find(|b| b.beat_id == bid));
    match ctx.call_type {
        CallType::Communication => {
            let Some(body) = cue.and_then(|b| dialogue::public_line(ctx, script, b)) else {
                return ScriptPayload::Skip;
            };
            ScriptPayload::Communication(CommunicationIntent {
                character_id: id.into(), kind: CommunicationKind::Public,
                target_id: None, body,
            })
        }
        CallType::Action if crate::drama::serial(state) => crate::drama::local_action(ctx, script),
        CallType::Action => {
            let Some(action) = scene.legal_actions.iter()
                .filter(|a| !matches!(a.action_id.as_str(), "wait" | "observe"))
                .find(|a| available(state, id, a)) else {
                return ScriptPayload::Skip;
            };
            let moving = action.priority == Priority::Move;
            if !moving {
                let lead = state.active_characters()
                    .filter(|c| c.alive && state.scene(&c.id).scene_id == scene.scene_id
                        && available(state, &c.id, action))
                    .max_by_key(|c| (c.attributes.get(action.effective_check_attr()),
                        c.skills.values().max().copied().unwrap_or(0), c.status.hp));
                if lead.is_none_or(|c| c.id != id) {
                    return ScriptPayload::Skip;
                }
            }
            let intent = if moving {
                cue.and_then(|b| line_for(state, id, &b.crossing)).unwrap_or(&action.description)
            } else {
                &action.description
            };
            ScriptPayload::Action(ActionIntent {
                character_id: id.into(), action_id: action.action_id.clone(),
                target: None, intent_text: intent.clone(),
            })
        }
        CallType::PrivateReply => ScriptPayload::Skip,
    }
}
