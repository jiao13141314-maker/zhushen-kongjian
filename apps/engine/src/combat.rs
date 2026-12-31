//! D-026 确定性伤害：命中由既有 3D6 检定决定；命中之后的伤害只做减法，不掷骰。

use std::path::Path;

use maingodspace_core::damage::apply_damage;
use maingodspace_core::innate::Benefit;
use maingodspace_core::model::CharacterCard;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::events::EventBuilder;
use crate::state::EngineState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatCatalog {
    pub schema_version: u32,
    pub combat_version: String,
    pub base_attack: i32,
    pub attack_skill: String,
    pub base_defense: i32,
    pub defense_body_divisor: i32,
    pub min_damage: i32,
    pub formula: String,
    pub enemies: Vec<EnemyDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnemyDef {
    pub enemy_id: String,
    pub name: String,
    pub description: String,
    pub world_id: String,
    pub scene_id: String,
    pub max_hp: i32,
    pub attack: i32,
    pub defense: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CharacterCombatStats {
    pub attack: i32,
    pub defense: i32,
    pub initiative: i32,
    pub attack_skill_level: i32,
    pub damage_bonus: i32,
    pub armor_bonus: i32,
    pub check_bonus: i32,
}

pub fn default_combat_catalog() -> CombatCatalog {
    serde_json::from_str(include_str!("../../../data/combat.json"))
        .expect("内置 combat.json 解析失败")
}

pub fn load_combat_catalog(data_dir: &Path) -> Result<CombatCatalog, Vec<String>> {
    let raw = std::fs::read_to_string(data_dir.join("combat.json"))
        .map_err(|e| vec![format!("读取 combat.json 失败：{e}")])?;
    let catalog: CombatCatalog = serde_json::from_str(&raw)
        .map_err(|e| vec![format!("解析 combat.json 失败：{e}")])?;
    let mut errs = Vec::new();
    if catalog.schema_version != 1 {
        errs.push("combat: schema_version 必须为 1".into());
    }
    if catalog.defense_body_divisor <= 0 || catalog.min_damage < 0 {
        errs.push("combat: defense_body_divisor 必须 > 0 且 min_damage 不能为负".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for enemy in &catalog.enemies {
        if enemy.enemy_id.trim().is_empty() || !ids.insert(enemy.enemy_id.clone()) {
            errs.push(format!("combat: enemy_id 重复或为空：{}", enemy.enemy_id));
        }
        if enemy.max_hp <= 0 || enemy.attack < 0 || enemy.defense < 0 {
            errs.push(format!("combat: {} 的数值非法", enemy.enemy_id));
        }
    }
    if errs.is_empty() { Ok(catalog) } else { Err(errs) }
}

fn trait_bonuses(state: &EngineState, card: &CharacterCard) -> (i32, i32, i32) {
    let mut damage = 0;
    let mut armor = 0;
    let mut check = 0;
    if let Some(id) = card.bloodline.as_deref() {
        if let Some(item) = state.shop_catalog.items.iter()
            .find(|i| i.kind == "bloodline" && i.item_id == id)
        {
            damage += item.damage_bonus;
            armor += item.armor_bonus;
            check += item.check_bonus;
        }
    }
    for id in &card.personal_talents {
        if let Some(s) = crate::common_talents::stage(state, card, id) {
            damage += s.damage_bonus;
            armor += s.armor_bonus;
            check += s.check_bonus;
        } else if let Some(item) = state.shop_catalog.items.iter()
            .find(|i| i.kind == "talent" && &i.item_id == id)
        {
            damage += item.damage_bonus;
            armor += item.armor_bonus;
            check += item.check_bonus;
        }
    }
    let (support_damage, support_armor) = crate::common_talents::assist(state, card);
    (damage + support_damage, armor + support_armor, check)
}

/// 战斗派生属性。装备、血统、神赐、通用天赋在同一处汇总，UI 与 Engine 共用。
pub fn character_combat_stats(state: &EngineState, card: &CharacterCard) -> CharacterCombatStats {
    let equip_damage: i32 = card.equipment.iter().map(|e| e.damage_bonus).sum();
    let equip_armor: i32 = card.equipment.iter().map(|e| e.armor_bonus).sum();
    let (trait_damage, trait_armor, trait_check) = trait_bonuses(state, card);
    let (innate_damage, innate_armor) = crate::innate::combat_modifiers(state, card);
    let damage_bonus = equip_damage + trait_damage + innate_damage;
    let armor_bonus = equip_armor + trait_armor + innate_armor;
    let skill = card.skills.get(&state.combat_catalog.attack_skill).copied().unwrap_or(0);
    CharacterCombatStats {
        attack: state.combat_catalog.base_attack + card.attributes.body + skill + damage_bonus,
        defense: state.combat_catalog.base_defense
            + card.attributes.body / state.combat_catalog.defense_body_divisor.max(1)
            + armor_bonus,
        initiative: 2 * card.attributes.body + card.attributes.observation,
        attack_skill_level: skill,
        damage_bonus,
        armor_bonus,
        check_bonus: trait_check,
    }
}

pub fn enemy_current_hp(state: &EngineState, enemy_id: &str) -> i32 {
    state.enemy_hp.get(enemy_id).copied()
        .or_else(|| state.combat_catalog.enemies.iter()
            .find(|e| e.enemy_id == enemy_id).map(|e| e.max_hp))
        .unwrap_or(0)
}

/// 一次成功命中：先算攻击方→敌人的固定伤害；敌人存活则按固定公式反扑。
/// 全程没有随机数、没有第二次检定。
pub fn resolve_strike(
    state: &mut EngineState,
    events: &mut EventBuilder,
    actor: &str,
    enemy_id: &str,
    corr: &str,
) -> Result<(), String> {
    let enemy = state.combat_catalog.enemies.iter()
        .find(|e| e.enemy_id == enemy_id).cloned()
        .ok_or_else(|| format!("敌人 {enemy_id} 不存在"))?;
    if enemy.world_id != state.world.world_id {
        return Err(format!("敌人 {} 不属于当前世界", enemy.name));
    }
    let Some(card) = state.character(actor).cloned() else {
        return Err(format!("攻击者 {actor} 不存在"));
    };
    if !card.alive {
        return Err(format!("{} 已经倒下，无法战斗", card.name));
    }
    let hp_before = state.enemy_hp.get(enemy_id).copied().unwrap_or(enemy.max_hp);
    if hp_before <= 0 {
        return Err(format!("{} 已被击败", enemy.name));
    }
    let stats = character_combat_stats(state, &card);
    let damage = (stats.attack - enemy.defense).max(state.combat_catalog.min_damage);
    let hp_after = (hp_before - damage).max(0);
    crate::innate::record_combat(state, events, &card, Benefit::Attack, stats.attack - enemy.defense, hp_before, corr);
    state.enemy_hp.insert(enemy_id.to_string(), hp_after);
    let (round, save_seq) = (state.round, state.save_seq);
    events.push(
        "EnemyDamaged",
        Some(actor),
        Some(enemy_id),
        json!({
            "enemy_id": enemy.enemy_id,
            "enemy_name": enemy.name,
            "damage": damage,
            "attack": stats.attack,
            "defense": enemy.defense,
            "hp_before": hp_before,
            "hp_after": hp_after,
            "formula": "max(1, attack - defense)",
            "rolls": []
        }),
        "public",
        "program",
        round,
        corr,
        save_seq,
    );
    if hp_after == 0 {
        events.push(
            "EnemyDefeated",
            Some(actor),
            Some(enemy_id),
            json!({"enemy_id": enemy.enemy_id, "enemy_name": enemy.name}),
            "public",
            "program",
            round,
            corr,
            save_seq,
        );
        *state.counters.entry("enemies_defeated".into()).or_insert(0) += 1;
        return Ok(());
    }

    // 反击：命中成功后发生的固定后果。没有骰子；护甲是每次受击的固定减伤。
    let incoming = (enemy.attack - stats.defense).max(state.combat_catalog.min_damage);
    let char_hp_before = card.status.hp;
    crate::innate::record_combat(state, events, &card, Benefit::Armor, enemy.attack - stats.defense, char_hp_before, corr);
    let (char_hp_after, died) = apply_damage(char_hp_before, incoming);
    if let Some(c) = state.character_mut(actor) {
        c.status.hp = char_hp_after;
        if died { c.alive = false; }
    }
    events.push(
        "DamageApplied",
        Some(actor),
        Some(enemy_id),
        json!({
            "amount": incoming,
            "damage": incoming,
            "attack": enemy.attack,
            "defense": stats.defense,
            "hp_before": char_hp_before,
            "hp_after": char_hp_after,
            "source": "enemy_retaliation",
            "enemy_id": enemy.enemy_id,
            "enemy_name": enemy.name,
            "formula": "max(1, attack - defense)",
            "rolls": []
        }),
        "public",
        "program",
        round,
        corr,
        save_seq,
    );
    if died {
        state.deaths_this_world = state.deaths_this_world.saturating_add(1);
        events.push(
            "CharacterDied",
            Some(actor),
            None,
            json!({"cause": "enemy_retaliation", "enemy_id": enemy.enemy_id, "enemy_name": enemy.name}),
            "public",
            "program",
            round,
            corr,
            save_seq,
        );
    } else if incoming > 0 {
        crate::innate::after_damage(state, events, actor, "enemy_retaliation", corr);
    }
    Ok(())
}
