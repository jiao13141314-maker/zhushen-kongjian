//! D-026 确定性伤害：命中由既有 3D6 检定决定；命中之后的伤害只做减法，不掷骰。

use std::path::Path;

use maingodspace_core::check::{check_3d6, resolve_check, CheckContext};
use maingodspace_core::dice::derive_check_rolls;
use maingodspace_core::damage::apply_damage;
use maingodspace_core::innate::Benefit;
use maingodspace_core::model::{CharacterCard, CheckAttr, Difficulty};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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
    /// 敌方命中基准：命中检定 3D6 + 敌人攻击力 >= enemy_hit_base + 目标防御力。
    #[serde(default = "default_enemy_hit_base")]
    pub enemy_hit_base: i32,
    pub enemies: Vec<EnemyDef>,
}

fn default_enemy_hit_base() -> i32 { 10 }
fn default_attack_mode() -> String { "single".to_string() }
fn default_attacks_per_round() -> i32 { 1 }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnemyDef {
    pub enemy_id: String,
    pub name: String,
    pub description: String,
    pub world_id: String,
    pub scene_id: String,
    pub max_hp: i32,
    pub attack: i32,
    pub defense: i32,
    /// 登场条件（复用 keeper 条件语法，如 beat_fired:B01A 或 fact:S01:xxx=true）。
    /// 留空 = 旧剧本行为：只要血 > 0 即视为在场。配置后，条件成立前敌人“尚未登场”：
    /// 不出现在威胁条、不可被迎击、不触发战斗相关剧情拍、不阻挡转场。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub appears_when: String,
    /// 身份未明时的中立称呼（如「黑斗篷袭击者」）。身份公开前用它代替 name 对外展示
    /// （角色提示与玩家视图一致），避免提前泄露势力名。留空 = 始终用 name。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub neutral_name: String,
    /// 身份公开条件（keeper 条件语法，如 any:beat_fired:B01R|beat_fired:B04）。
    /// 条件成立后换回原名；留空 = 有 neutral_name 时一直用中立称呼。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub revealed_when: String,
    /// 被动察觉：登场时给在场每人掷一次检定（属性默认观察、难度默认 normal），
    /// 任一成功则全队共享该敌人的攻/防数值；失败不重试。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intel_attr: Option<CheckAttr>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intel_difficulty: Option<Difficulty>,
    /// 敌方回合的攻击方式：single（每次攻击一个目标，轮转选人）或 aoe（每次攻击命中场景内全部存活角色）。
    #[serde(default = "default_attack_mode")]
    pub attack_mode: String,
    /// 敌方回合每轮出手次数（aoe 时表示对全场重复几遍）。
    #[serde(default = "default_attacks_per_round")]
    pub attacks_per_round: i32,
}

/// 敌人对外展示名：身份未公开时用中立称呼，公开条件成立后换回原名。
pub fn enemy_display_name<'a>(state: &EngineState, enemy: &'a EnemyDef) -> &'a str {
    if !enemy.neutral_name.is_empty() {
        let revealed = !enemy.revealed_when.is_empty()
            && crate::keeper::condition_holds(state, &enemy.revealed_when);
        if !revealed { return enemy.neutral_name.as_str(); }
    }
    enemy.name.as_str()
}

fn intel_flagged(state: &EngineState, key: &str, enemy_id: &str) -> bool {
    state.scenario_state.get("enemy_intel").and_then(|v| v.get(key))
        .and_then(Value::as_array)
        .is_some_and(|list| list.iter().any(|v| v.as_str() == Some(enemy_id)))
}

fn flag_intel(state: &mut EngineState, key: &str, enemy_id: &str) {
    if intel_flagged(state, key, enemy_id) { return; }
    let slot = &mut state.scenario_state["enemy_intel"][key];
    if !slot.is_array() { *slot = json!([]); }
    if let Some(list) = slot.as_array_mut() { list.push(json!(enemy_id)); }
}

/// 全队是否已看破该敌人的攻防数值（被动察觉成功过）。
pub fn enemy_intel_known(state: &EngineState, enemy_id: &str) -> bool {
    intel_flagged(state, "known", enemy_id)
}

/// 敌人登场时的被动察觉：对每个已登场且尚未察觉过的敌人，给同场景在场每人掷一次检定；
/// 任一成功则全队共享该敌人的攻/防数值。结果只掷一次，写入存档（scenario_state.enemy_intel）。
/// 只在启用信息总线的剧本里生效。
pub fn settle_enemy_intel(state: &mut EngineState, events: &mut EventBuilder, corr: &str) {
    if !crate::drama::serial(state) { return; }
    let world_id = state.world.world_id.clone();
    let pending: Vec<EnemyDef> = state.combat_catalog.enemies.iter()
        .filter(|e| e.world_id == world_id && enemy_engaged(state, &e.enemy_id)
            && !intel_flagged(state, "checked", &e.enemy_id))
        .cloned().collect();
    for enemy in pending {
        let roles: Vec<String> = state.active_characters()
            .filter(|c| c.alive && crate::party::available(c)
                && state.scene(&c.id).scene_id == enemy.scene_id)
            .map(|c| c.id.clone()).collect();
        if roles.is_empty() { continue; }
        let attr = enemy.intel_attr.unwrap_or(CheckAttr::Observation);
        let difficulty = enemy.intel_difficulty.unwrap_or(Difficulty::Normal);
        let check_id = format!("intel-{}-1", enemy.enemy_id);
        let mut results = Vec::new();
        let mut any = false;
        for role in &roles {
            let Some(card) = state.character(role).cloned() else { continue };
            let talent_bonus = crate::progression::talent_check_modifier(state, role);
            let trait_bonus = character_combat_stats(state, &card).check_bonus;
            let others = [talent_bonus, trait_bonus];
            let ctx = CheckContext {
                seed: state.seed,
                round: state.round,
                action_order: 0,
                character_id: role,
                check_id: &check_id,
                attr_value: card.attributes.get(attr),
                skill_level: card.skills.values().copied().max().unwrap_or(0),
                equipment: &card.equipment,
                action_id: "intel",
                other_modifiers: &others,
                difficulty,
                re_roll_index: 0,
            };
            let resolved = resolve_check(&ctx, &state.constants.checks);
            if resolved.outcome.success { any = true; }
            results.push(json!({
                "character_id": role,
                "rolls": resolved.rolls,
                "modifier": resolved.modifier,
                "total": resolved.outcome.total,
                "target": resolved.outcome.target,
                "success": resolved.outcome.success,
            }));
        }
        flag_intel(state, "checked", &enemy.enemy_id);
        if any { flag_intel(state, "known", &enemy.enemy_id); }
        let shown = enemy_display_name(state, &enemy).to_string();
        events.push(
            "EnemyIntelChecked",
            None,
            Some(&enemy.enemy_id),
            json!({
                "enemy_id": enemy.enemy_id,
                "enemy_name": shown,
                "attr": attr,
                "difficulty": difficulty,
                "known": any,
                "results": results,
            }),
            "public", "program", state.round, corr, state.save_seq,
        );
    }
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

/// 敌人是否已登场且仍存活。登场由数据里的 appears_when 控制（特征事实/剧情拍触发的 fact 等）；
/// 未配置 appears_when 的旧剧本保持“进场景即在”的原行为。
pub fn enemy_engaged(state: &EngineState, enemy_id: &str) -> bool {
    let Some(def) = state.combat_catalog.enemies.iter()
        .find(|e| e.enemy_id == enemy_id && e.world_id == state.world.world_id) else {
        return false;
    };
    if enemy_fled(state, enemy_id) { return false; }
    let cond = def.appears_when.trim();
    if !cond.is_empty() && !crate::keeper::condition_holds(state, cond) {
        return false;
    }
    enemy_current_hp(state, enemy_id) > 0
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
    // 身份未公开时对外只用中立称呼，避免事件正文泄露势力名。
    let shown = enemy_display_name(state, &enemy).to_string();
    if enemy.world_id != state.world.world_id {
        return Err(format!("敌人 {} 不属于当前世界", shown));
    }
    let Some(card) = state.character(actor).cloned() else {
        return Err(format!("攻击者 {actor} 不存在"));
    };
    if !card.alive {
        return Err(format!("{} 已经倒下，无法战斗", card.name));
    }
    let hp_before = state.enemy_hp.get(enemy_id).copied().unwrap_or(enemy.max_hp);
    if hp_before <= 0 {
        return Err(format!("{} 已被击败", shown));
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
            "enemy_name": &shown,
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
            json!({"enemy_id": enemy.enemy_id, "enemy_name": &shown}),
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
            "enemy_name": &shown,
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
            json!({"cause": "enemy_retaliation", "enemy_id": enemy.enemy_id, "enemy_name": &shown}),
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

/// 已离场的敌人（被剧情拍或剧本效果劝退），与“被击败”区分：离场不计击败、不再阻挡转场。
pub fn enemy_fled(state: &EngineState, enemy_id: &str) -> bool {
    state.scenario_state.get("enemy_fled").and_then(Value::as_array)
        .is_some_and(|list| list.iter().any(|v| v.as_str() == Some(enemy_id)))
}

/// 令敌人离场（撤退/被喝退）。返回是否实际发生了离场。
pub fn flee_enemy(state: &mut EngineState, events: &mut EventBuilder, enemy_id: &str, corr: &str) -> bool {
    let Some(enemy) = state.combat_catalog.enemies.iter()
        .find(|e| e.enemy_id == enemy_id && e.world_id == state.world.world_id).cloned() else {
        return false;
    };
    if enemy_fled(state, enemy_id) || enemy_current_hp(state, enemy_id) <= 0 { return false; }
    let shown = enemy_display_name(state, &enemy).to_string();
    let slot = &mut state.scenario_state["enemy_fled"];
    if !slot.is_array() { *slot = json!([]); }
    if let Some(arr) = slot.as_array_mut() { arr.push(json!(enemy_id)); }
    events.push(
        "EnemyFled",
        None,
        Some(enemy_id),
        json!({"enemy_id": enemy_id, "enemy_name": &shown}),
        "public", "program", state.round, corr, state.save_seq,
    );
    true
}

/// 敌方回合：在 Resolve 阶段玩家行动全部结算后执行。
/// 每个已登场且存活的敌人按 attack_mode / attacks_per_round 出手：
/// 命中 = 3D6 + 敌人攻击力 >= enemy_hit_base + 目标防御力；命中后伤害 = max(min_damage, 敌人攻击 - 目标防御)。
pub fn enemy_phase(state: &mut EngineState, events: &mut EventBuilder, corr: &str) {
    let hit_base = state.combat_catalog.enemy_hit_base;
    let enemies: Vec<EnemyDef> = state.combat_catalog.enemies.iter()
        .filter(|e| e.world_id == state.world.world_id && enemy_engaged(state, &e.enemy_id))
        .cloned().collect();
    for enemy in enemies {
        if enemy_current_hp(state, &enemy.enemy_id) <= 0 { continue; }
        let attacks = enemy.attacks_per_round.max(1) as u32;
        let mut targets: Vec<String> = state.active_characters()
            .filter(|c| c.alive && state.scene(&c.id).scene_id == enemy.scene_id)
            .map(|c| c.id.clone()).collect();
        targets.sort();
        if targets.is_empty() { continue; }
        let aoe = enemy.attack_mode.eq_ignore_ascii_case("aoe");
        for n in 0..attacks {
            if aoe {
                for t in targets.clone() {
                    if state.character(&t).is_some_and(|c| c.alive) {
                        enemy_strike(state, events, &enemy, &t, hit_base, corr);
                    }
                }
            } else {
                let alive: Vec<String> = targets.iter()
                    .filter(|t| state.character(t).is_some_and(|c| c.alive))
                    .cloned().collect();
                if alive.is_empty() { break; }
                // 按轮次轮转选目标：可预期、与随机数无关，也能让多人分担压力。
                let idx = (state.round.saturating_sub(1).wrapping_add(n)) as usize % alive.len();
                let t = alive[idx].clone();
                enemy_strike(state, events, &enemy, &t, hit_base, corr);
            }
        }
    }
}

fn enemy_strike(
    state: &mut EngineState,
    events: &mut EventBuilder,
    enemy: &EnemyDef,
    target_id: &str,
    hit_base: i32,
    corr: &str,
) {
    let Some(card) = state.character(target_id).cloned() else { return };
    if !card.alive { return; }
    let stats = character_combat_stats(state, &card);
    let target = hit_base + stats.defense;
    let modifier = enemy.attack;
    let check_id = format!("enemy-attack-{}", enemy.enemy_id);
    let rolls = derive_check_rolls(
        state.seed, state.round, 0, &enemy.enemy_id, &check_id, 0, &state.constants.checks,
    );
    let outcome = check_3d6(&rolls, modifier, target);
    let shown = enemy_display_name(state, enemy).to_string();
    let round = state.round;
    if !outcome.success {
        events.push(
            "EnemyAttacked",
            Some(target_id),
            Some(&enemy.enemy_id),
            json!({
                "enemy_id": enemy.enemy_id,
                "enemy_name": &shown,
                "target_id": target_id,
                "rolls": rolls,
                "modifier": modifier,
                "total": outcome.total,
                "target": target,
                "hit": false,
                "damage": 0,
                "attack_mode": enemy.attack_mode,
            }),
            "public", "program", round, corr, state.save_seq,
        );
        return;
    }
    let incoming = (enemy.attack - stats.defense).max(state.combat_catalog.min_damage);
    let hp_before = card.status.hp;
    crate::innate::record_combat(state, events, &card, Benefit::Armor,
        enemy.attack - stats.defense, hp_before, corr);
    let (hp_after, died) = apply_damage(hp_before, incoming);
    if let Some(c) = state.character_mut(target_id) {
        c.status.hp = hp_after;
        if died { c.alive = false; }
    }
    events.push(
        "EnemyAttacked",
        Some(target_id),
        Some(&enemy.enemy_id),
        json!({
            "enemy_id": enemy.enemy_id,
            "enemy_name": &shown,
            "target_id": target_id,
            "rolls": rolls,
            "modifier": modifier,
            "total": outcome.total,
            "target": target,
            "hit": true,
            "damage": incoming,
            "hp_before": hp_before,
            "hp_after": hp_after,
            "attack_mode": enemy.attack_mode,
            "formula": "max(1, attack - defense)",
        }),
        "public", "program", round, corr, state.save_seq,
    );
    if died {
        state.deaths_this_world = state.deaths_this_world.saturating_add(1);
        events.push(
            "CharacterDied",
            Some(target_id),
            None,
            json!({"cause": "enemy_attack", "enemy_id": enemy.enemy_id, "enemy_name": &shown}),
            "public", "program", round, corr, state.save_seq,
        );
    } else if incoming > 0 {
        crate::innate::after_damage(state, events, target_id, "enemy_attack", corr);
    }
}
