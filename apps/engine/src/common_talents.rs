//! 商店的通用天赋沿用 PT_* 目录和两槽余额。这里的阶位是总值，不再叠加商品的 D 阶数值。
use maingodspace_core::model::CharacterCard;
use maingodspace_core::talents::CommonStage;
use serde_json::{json, Value};

use crate::state::EngineState;

pub(crate) fn stage<'a>(state: &'a EngineState, card: &CharacterCard, id: &str) -> Option<&'a CommonStage> {
    state.progression.common.as_ref()?.learned(card, id)
}

/// 只计同场存活出战者，同类支援不相加。
pub(crate) fn assist(state: &EngineState, card: &CharacterCard) -> (i32, i32) {
    if state.world.world_id == crate::arena::FREE { return (0, 0); }
    let Some(scene) = state.scene_by_character.get(&card.id) else { return (0, 0); };
    if !card.alive || card.status.hp <= 0 || !state.in_lineup(&card.id) { return (0, 0); }
    let mut attack = 0;
    let mut armor = 0;
    for ally in state.active_characters().filter(|c| c.alive && c.status.hp > 0 && c.id != card.id
        && state.scene_by_character.get(&c.id) == Some(scene))
    {
        for id in &ally.personal_talents {
            if let Some(s) = stage(state, ally, id) {
                attack = attack.max(s.ally_attack);
                armor = armor.max(s.ally_armor);
            }
        }
    }
    (attack, armor)
}

pub(crate) fn project(state: &EngineState, card: &CharacterCard) -> Vec<Value> {
    let (marks, clears) = card.innate_talent.as_ref().map_or((0, 0), |t| (t.marks, t.clears));
    let Some(catalog) = &state.progression.common else { return Vec::new() };
    card.personal_talents.iter().filter_map(|id| {
        let def = catalog.get(id)?;
        let s = catalog.learned(card, id)?;
        let next = s.rank.next().and_then(|rank| def.stage(rank));
        let mut missing = Vec::new();
        if let Some(n) = next {
            if n.required_clears > clears { missing.push(format!("还需存活通关 {} 次", n.required_clears - clears)); }
            if n.cost > marks { missing.push(format!("还差 {} 枚印记", n.cost - marks)); }
        } else {
            missing.push("已达 S 级".into());
        }
        Some(json!({
            "talent_id": id, "name": s.name, "rank": s.rank, "description": s.description,
            "motto": def.motto, "path": def.path, "next": next, "marks": marks, "clears": clears,
            "can_promote": missing.is_empty(), "blocker": missing.join("，")
        }))
    }).collect()
}
